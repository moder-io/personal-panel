use crate::metrics::read;
use nix::libc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::MetadataExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

fn paths(path: impl AsRef<Path>) -> Vec<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    entries
}

fn text(path: impl AsRef<Path>) -> Option<String> {
    read(path)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn number(path: impl AsRef<Path>) -> Option<f64> {
    text(path)?
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub fn sensors() -> Value {
    let mut readings = Vec::new();
    for device in paths("/sys/class/hwmon") {
        let label = text(device.join("name")).unwrap_or_else(|| name(&device));
        for file in paths(&device) {
            let filename = name(&file);
            let Some(sensor) = filename.strip_suffix("_input") else {
                continue;
            };
            let (unit, divisor) = if sensor.starts_with("temp") {
                ("°C", 1000.)
            } else if sensor.starts_with("fan") {
                ("RPM", 1.)
            } else if sensor.starts_with("in") {
                ("V", 1000.)
            } else if sensor.starts_with("power") {
                ("W", 1_000_000.)
            } else {
                continue;
            };
            if let Some(value) = number(&file) {
                let sensor = text(device.join(format!("{sensor}_label")))
                    .unwrap_or_else(|| sensor.to_owned());
                readings.push(json!({"device": label, "sensor": sensor, "value": value / divisor, "unit": unit}));
            }
        }
    }
    json!(readings)
}

pub fn gpus() -> Value {
    json!(paths("/sys/class/drm").iter().filter_map(|path| {
        let card = name(path);
        if !card.strip_prefix("card").is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let device = path.join("device");
        Some(json!({"card": card, "vendor": text(device.join("vendor")), "device": text(device.join("device")),
            "driver": fs::read_link(device.join("driver")).ok().map(|driver| name(&driver)),
            "percent": number(device.join("gpu_busy_percent")),
            "memoryUsed": number(device.join("mem_info_vram_used")),
            "memoryTotal": number(device.join("mem_info_vram_total"))}))
    }).collect::<Vec<_>>())
}

fn core_counters() -> HashMap<u32, (u64, u64)> {
    read("/proc/stat")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let core = fields.next()?.strip_prefix("cpu")?.parse().ok()?;
            let counters = fields
                .take(8)
                .map(str::parse::<u64>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let idle = counters
                .get(3)?
                .checked_add(*counters.get(4).unwrap_or(&0))?;
            Some((core, (counters.iter().sum(), idle)))
        })
        .collect()
}

fn core_activity() -> HashMap<u32, f64> {
    let first = core_counters();
    std::thread::sleep(std::time::Duration::from_millis(200));
    core_counters()
        .into_iter()
        .filter_map(|(core, (total, idle))| {
            let (last_total, last_idle) = first.get(&core)?;
            let elapsed = total.checked_sub(*last_total)?;
            if elapsed == 0 {
                return None;
            }
            let busy = elapsed.saturating_sub(idle.checked_sub(*last_idle)?);
            Some((core, 100. * busy as f64 / elapsed as f64))
        })
        .collect()
}

pub fn is_kde() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .any(|value| value.eq_ignore_ascii_case("KDE"))
}

pub fn hardware() -> Value {
    let dmi = Path::new("/sys/class/dmi/id");
    let board: Vec<_> = [
        "sys_vendor",
        "product_name",
        "board_vendor",
        "board_name",
        "board_version",
        "bios_vendor",
        "bios_version",
        "bios_date",
    ]
    .into_iter()
    .filter_map(|key| Some(json!({"field": key, "value": text(dmi.join(key))?})))
    .collect();
    let activity = core_activity();
    let mut cpu: Vec<_> = paths("/sys/devices/system/cpu").iter().filter_map(|path| {
        let cpu = name(path).strip_prefix("cpu")?.parse::<u32>().ok()?;
        Some(json!({"cpu": cpu, "percent": activity.get(&cpu), "frequencyMHz": number(path.join("cpufreq/scaling_cur_freq")).map(|khz| khz / 1000.),
            "governor": text(path.join("cpufreq/scaling_governor"))}))
    }).collect();
    cpu.sort_by_key(|row| row["cpu"].as_u64());
    let pci: Vec<_> = paths("/sys/bus/pci/devices").iter().map(|path| json!({"address": name(path),
        "vendor": text(path.join("vendor")), "device": text(path.join("device")), "class": text(path.join("class")),
        "driver": fs::read_link(path.join("driver")).ok().map(|driver| name(&driver))})).collect();
    let usb: Vec<_> = paths("/sys/bus/usb/devices").iter().filter_map(|path| Some(json!({
        "address": name(path), "vendor": text(path.join("idVendor"))?, "device": text(path.join("idProduct"))?,
        "manufacturer": text(path.join("manufacturer")), "product": text(path.join("product"))}))).collect();
    let model = read("/proc/cpuinfo").and_then(|info| {
        info.lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| matches!(key.trim(), "model name" | "Hardware"))
            .map(|(_, value)| value.trim().to_owned())
    });
    json!({"model": model, "board": board, "cpu": cpu, "gpu": gpus(), "pci": pci, "usb": usb, "sensors": sensors()})
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Process {
    pid: u32,
    parent: u32,
    name: String,
    state: String,
    start: u64,
    uid: u32,
    cpu: Option<f64>,
    ram: Option<u64>,
    read_rate: Option<f64>,
    write_rate: Option<f64>,
    nice: i32,
    affinity: Option<String>,
    actionable: bool,
}

struct ProcessStat<'a> {
    name: &'a str,
    state: &'a str,
    parent: u32,
    ticks: u64,
    start: u64,
    nice: i32,
}

fn stat(value: &str) -> Option<ProcessStat<'_>> {
    let (_, value) = value.split_once(" (")?;
    let (name, tail) = value.rsplit_once(") ")?;
    let fields: Vec<_> = tail.split_whitespace().collect();
    Some(ProcessStat {
        name,
        state: fields.first()?,
        parent: fields.get(1)?.parse().ok()?,
        ticks: fields
            .get(11)?
            .parse::<u64>()
            .ok()?
            .checked_add(fields.get(12)?.parse().ok()?)?,
        nice: fields.get(16)?.parse().ok()?,
        start: fields.get(19)?.parse().ok()?,
    })
}

#[derive(Default)]
pub struct ProcessSampler {
    previous: HashMap<u32, (u64, u64, Option<u64>, Option<u64>)>,
    last: Option<Instant>,
}

fn field<'a>(source: &'a str, key: &str) -> Option<&'a str> {
    source
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(str::trim)
}

fn rate(current: Option<u64>, prior: Option<u64>, elapsed: f64) -> Option<f64> {
    Some(current?.checked_sub(prior?)? as f64 / elapsed)
}

impl ProcessSampler {
    pub fn sample(&mut self) -> Vec<Process> {
        let now = Instant::now();
        let elapsed = self
            .last
            .replace(now)
            .map(|last| (now - last).as_secs_f64());
        let ticks_per_sec = nix::unistd::sysconf(nix::unistd::SysconfVar::CLK_TCK)
            .ok()
            .flatten()
            .unwrap_or(0) as f64;
        let mut next = HashMap::new();
        let mut output = Vec::new();
        let user = nix::unistd::Uid::current().as_raw();
        for path in paths("/proc") {
            let Ok(pid) = name(&path).parse::<u32>() else {
                continue;
            };
            let Some(raw) = read(path.join("stat")) else {
                continue;
            };
            let Some(stat) = stat(&raw) else { continue };
            let Some(status) = read(path.join("status")) else {
                continue;
            };
            let Some(uid) =
                field(&status, "Uid:").and_then(|v| v.split_whitespace().next()?.parse().ok())
            else {
                continue;
            };
            let ram = field(&status, "VmRSS:").and_then(|v| {
                v.split_whitespace()
                    .next()?
                    .parse::<u64>()
                    .ok()?
                    .checked_mul(1024)
            });
            let io = read(path.join("io")).unwrap_or_default();
            let read = field(&io, "read_bytes:").and_then(|v| v.parse().ok());
            let write = field(&io, "write_bytes:").and_then(|v| v.parse().ok());
            next.insert(pid, (stat.start, stat.ticks, read, write));
            let previous = self.previous.get(&pid).filter(|old| old.0 == stat.start);
            let previous = previous.zip(elapsed.filter(|seconds| *seconds > 0.));
            output.push(Process {
                pid,
                parent: stat.parent,
                uid,
                name: stat.name.into(),
                state: stat.state.into(),
                start: stat.start,
                ram,
                nice: stat.nice,
                affinity: field(&status, "Cpus_allowed_list:").map(str::to_owned),
                cpu: previous
                    .filter(|_| ticks_per_sec > 0.)
                    .and_then(|(old, seconds)| {
                        Some(100. * stat.ticks.checked_sub(old.1)? as f64 / ticks_per_sec / seconds)
                    }),
                read_rate: previous.and_then(|(old, seconds)| rate(read, old.2, seconds)),
                write_rate: previous.and_then(|(old, seconds)| rate(write, old.3, seconds)),
                actionable: uid == user && pid > 1 && pid != std::process::id(),
            });
        }
        self.previous = next;
        output
    }
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    Terminate,
    Pause,
    Resume,
}

pub fn signal_process(pid: u32, start: u64, signal: Signal) -> Result<(), String> {
    if pid <= 1 || pid > i32::MAX as u32 || pid == std::process::id() {
        return Err("Process is protected".into());
    }
    // A pidfd pins the process identity while we validate the displayed start time.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
    let path = PathBuf::from(format!("/proc/{pid}"));
    let owner = fs::metadata(&path)
        .map_err(|error| error.to_string())?
        .uid();
    if owner != nix::unistd::Uid::current().as_raw()
        || read(path.join("stat"))
            .as_deref()
            .and_then(stat)
            .map(|stat| stat.start)
            != Some(start)
    {
        return Err("The process exited or belongs to another user".into());
    }
    let signal = match signal {
        Signal::Terminate => libc::SIGTERM,
        Signal::Pause => libc::SIGSTOP,
        Signal::Resume => libc::SIGCONT,
    };
    if unsafe {
        libc::syscall(
            libc::SYS_pidfd_send_signal,
            fd.as_raw_fd(),
            signal,
            std::ptr::null::<libc::siginfo_t>(),
            0,
        )
    } < 0
    {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    PowerOff,
    Restart,
    Suspend,
    Lock,
}

pub async fn power(action: Action) -> Result<(), String> {
    async fn call(action: Action) -> zbus::Result<()> {
        let connection = zbus::Connection::system().await?;
        let manager = zbus::Proxy::new(
            &connection,
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
        )
        .await?;
        match action {
            Action::Lock => {
                let path: zbus::zvariant::OwnedObjectPath = manager
                    .call("GetSessionByPID", &(std::process::id(),))
                    .await?;
                let session = zbus::Proxy::new(
                    &connection,
                    "org.freedesktop.login1",
                    path,
                    "org.freedesktop.login1.Session",
                )
                .await?;
                session.call("Lock", &()).await
            }
            action => {
                manager
                    .call(
                        match action {
                            Action::PowerOff => "PowerOff",
                            Action::Restart => "Reboot",
                            _ => "Suspend",
                        },
                        &(true,),
                    )
                    .await
            }
        }
    }
    call(action).await.map_err(|error| error.to_string())
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Module {
    Storage,
    Network,
    Displays,
    Sound,
    Applications,
    Services,
    Desktop,
    Energy,
    Security,
    Peripherals,
    Diagnostics,
}

pub(crate) fn command(executable: &str, args: &[&str]) -> Value {
    let path = ["/usr/bin", "/bin"]
        .into_iter()
        .map(|base| Path::new(base).join(executable))
        .find(|path| path.is_file());
    let Some(path) = path else {
        return json!({"status": "unavailable", "detail": executable});
    };
    let launched = Command::new("/usr/bin/timeout")
        .arg("6s")
        .arg(path)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    match launched.and_then(|child| child.wait_with_output()) {
        Ok(result) if result.status.success() => {
            json!({"status": "available", "detail": String::from_utf8_lossy(&result.stdout).trim()})
        }
        Ok(result) => {
            json!({"status": "error", "detail": String::from_utf8_lossy(&result.stderr).trim(), "code": result.status.code()})
        }
        Err(error) => json!({"status": "error", "detail": error.to_string()}),
    }
}

fn disk_counters() -> HashMap<String, (u64, u64)> {
    read("/proc/diskstats")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            let device = fields.get(2)?;
            let read = fields.get(5)?.parse().ok()?;
            let written = fields.get(9)?.parse().ok()?;
            Some(((*device).to_owned(), (read, written)))
        })
        .collect()
}

fn disk_rates() -> Value {
    let first = disk_counters();
    let start = Instant::now();
    std::thread::sleep(std::time::Duration::from_millis(250));
    let seconds = start.elapsed().as_secs_f64();
    let mut latest: Vec<_> = disk_counters().into_iter().collect();
    latest.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
    json!(latest.into_iter().filter_map(|(name, (read, written))| {
        if name.starts_with("loop") || name.starts_with("ram") { return None; }
        let (old_read, old_written) = first.get(&name)?;
        // Linux reports these counters in 512-byte sectors, irrespective of physical block size.
        Some(json!({"device": name, "readBytesPerSecond": read.checked_sub(*old_read)? as f64 * 512. / seconds,
            "writeBytesPerSecond": written.checked_sub(*old_written)? as f64 * 512. / seconds}))
    }).collect::<Vec<_>>())
}

pub async fn disk_health() -> Option<Value> {
    async fn read() -> zbus::Result<Value> {
        use zbus::fdo::ObjectManagerProxy;
        const DESTINATION: &str = "org.freedesktop.UDisks2";
        const ATA: &str = "org.freedesktop.UDisks2.Drive.Ata";
        let connection = zbus::connection::Builder::system()?
            .method_timeout(std::time::Duration::from_secs(3))
            .build()
            .await?;
        let manager = ObjectManagerProxy::builder(&connection)
            .destination(DESTINATION)?
            .path("/org/freedesktop/UDisks2")?
            .build()
            .await?;
        let objects = manager.get_managed_objects().await?;
        let mut results = Vec::new();
        for interfaces in objects.values() {
            let Some((_, properties)) = interfaces.iter().find(|(name, _)| name.as_str() == ATA)
            else {
                continue;
            };
            let supported = properties
                .get("SmartSupported")
                .and_then(|value| bool::try_from(value).ok());
            let enabled = properties
                .get("SmartEnabled")
                .and_then(|value| bool::try_from(value).ok());
            let fresh = properties
                .get("SmartUpdated")
                .and_then(|value| u64::try_from(value).ok())
                .filter(|value| *value > 0);
            let failing = fresh.and_then(|_| {
                properties
                    .get("SmartFailing")
                    .and_then(|value| bool::try_from(value).ok())
            });
            let temperature = fresh
                .and_then(|_| {
                    properties
                        .get("SmartTemperature")
                        .and_then(|value| f64::try_from(value).ok())
                })
                .filter(|value| *value > 0. && value.is_finite())
                .map(|value| value - 273.15);
            let drive = interfaces
                .iter()
                .find(|(name, _)| name.as_str() == "org.freedesktop.UDisks2.Drive");
            let model = drive
                .and_then(|(_, props)| props.get("Model"))
                .and_then(|value| <&str>::try_from(value).ok());
            results.push(json!({"model": model, "supported": supported, "enabled": enabled, "failing": failing, "temperatureC": temperature}));
        }
        Ok(json!(results))
    }
    read().await.ok()
}

pub fn module(section: Module) -> Value {
    match section {
        Module::Storage => {
            json!({"block": command("lsblk", &["--json", "-o", "NAME,TYPE,SIZE,FSTYPE,MOUNTPOINTS,MODEL,TRAN,ROTA"]), "diskRates": disk_rates()})
        }
        Module::Network => json!({"interfaces": command("ip", &["-brief", "address"]),
            "networkManager": command("nmcli", &["device", "status"]), "connections": command("ss", &["-H", "-tun"]),
            "profiles": command("nmcli", &["--terse", "--fields", "UUID,TYPE,NAME", "connection", "show"]),
            "routes": command("ip", &["route", "show"]), "dns": text("/etc/resolv.conf"),
            "bluetooth": command("bluetoothctl", &["list"])}),
        Module::Displays => {
            if is_kde() {
                json!({"monitors": command("kscreen-doctor", &["--outputs"])})
            } else {
                json!({"monitors": command("xrandr", &["--current"])})
            }
        }
        Module::Sound => {
            json!({"pipewire": command("wpctl", &["status"]), "pulse": command("pactl", &["info"]),
                "outputVolume": command("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]), "inputVolume": command("wpctl", &["get-volume", "@DEFAULT_AUDIO_SOURCE@"])})
        }
        Module::Applications => {
            json!({"desktopEntries": applications(), "flatpak": command("flatpak", &["list", "--app"]), "snap": command("snap", &["list"])})
        }
        Module::Services => json!({
            "system": command("systemctl", &["list-units", "--type=service", "--all", "--no-pager", "--no-legend"]),
            "user": command("systemctl", &["--user", "list-units", "--type=service", "--all", "--no-pager", "--no-legend"]),
            "timers": command("systemctl", &["list-timers", "--all", "--no-pager"]),
            "boot": command("systemd-analyze", &["time"])
        }),
        Module::Desktop => {
            json!({"desktop": std::env::var("XDG_CURRENT_DESKTOP").ok(), "session": std::env::var("XDG_SESSION_TYPE").ok()})
        }
        Module::Energy => json!({"profiles": command("powerprofilesctl", &["list"]),
            "battery": command("upower", &["--dump"])}),
        Module::Security => json!({"firewall": command("firewall-cmd", &["--state"]),
            "sessions": command("loginctl", &["list-sessions", "--no-pager"]),
            "secureBoot": command("mokutil", &["--sb-state"]), "selinux": command("getenforce", &[]),
            "apparmor": command("aa-status", &["--enabled"])}),
        Module::Peripherals => {
            json!({"printers": command("lpstat", &["-p"]), "scanners": command("scanimage", &["-L"]),
            "usb": command("lsusb", &[]), "bluetooth": command("bluetoothctl", &["devices"]), "media": command("wpctl", &["status"])})
        }
        Module::Diagnostics => {
            json!({"errors": command("journalctl", &["-b", "-p", "err", "-n", "80", "--no-pager"]),
            "kernel": command("journalctl", &["-k", "-b", "-n", "80", "--no-pager"]),
            "failedServices": command("systemctl", &["--failed", "--no-pager"])})
        }
    }
}

pub fn has_application(id: &str) -> bool {
    application_entries().contains_key(id)
}

fn applications() -> Value {
    json!(application_entries())
}

fn application_entries() -> std::collections::BTreeMap<String, String> {
    let mut roots = vec![
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        roots.insert(0, home.join(".local/share/applications"));
        roots.insert(
            1,
            home.join(".local/share/flatpak/exports/share/applications"),
        );
    }
    let mut entries = std::collections::BTreeMap::new();
    for path in roots.into_iter().flat_map(paths).filter(|path| {
        path.extension()
            .is_some_and(|extension| extension == "desktop")
    }) {
        let Ok(file) = fs::File::open(&path) else {
            continue;
        };
        let group: String = BufReader::new(file)
            .lines()
            .map_while(Result::ok)
            .skip_while(|line| line != "[Desktop Entry]")
            .skip(1)
            .take_while(|line| !line.starts_with('['))
            .collect::<Vec<_>>()
            .join("\n");
        if field(&group, "Type=") != Some("Application")
            || field(&group, "NoDisplay=") == Some("true")
            || field(&group, "Hidden=") == Some("true")
        {
            continue;
        }
        if let Some(label) = field(&group, "Name=") {
            entries
                .entry(name(&path))
                .or_insert_with(|| label.to_owned());
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proc_stat_accepts_names_with_nested_parentheses() {
        let raw = "42 (worker ) with spaces) S 1 0 0 0 0 0 0 0 0 0 15 20 0 0 20 -3 4 0 999";
        let info = stat(raw).unwrap();
        assert_eq!(
            (info.name, info.parent, info.ticks, info.nice, info.start),
            ("worker ) with spaces", 1, 35, -3, 999)
        );
    }
}
