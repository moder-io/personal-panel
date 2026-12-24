use crate::config::{Config, Widget};
use nix::sys::statvfs::statvfs;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Mutex};

#[derive(Default)]
pub struct Metrics {
    cpu: Mutex<Cpu>,
    network: Mutex<Option<(std::time::Instant, u64, u64)>>,
}

#[derive(Default)]
struct Cpu {
    previous: Option<(u64, u64)>,
    percent: Option<f64>,
}

impl Cpu {
    fn update(&mut self, total: u64, idle: u64) -> Option<f64> {
        let (old_total, old_idle) = self.previous.replace((total, idle))?;
        if total == old_total && idle == old_idle {
            return self.percent;
        }
        // A counter reset invalidates this interval. Keep the new baseline.
        self.percent = None;
        let elapsed = total.checked_sub(old_total)?;
        let busy = elapsed.checked_sub(idle.checked_sub(old_idle)?)?;
        self.percent = Some(100.0 * busy as f64 / elapsed as f64);
        self.percent
    }
}

pub(crate) fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok()
}

impl Metrics {
    pub fn cpu(&self) -> Option<f64> {
        let mut state = self.cpu.lock().ok()?;
        let data = read("/proc/stat")?;
        let mut fields = data.lines().next()?.split_whitespace();
        if fields.next()? != "cpu" {
            return None;
        }
        let mut total = 0;
        let mut idle = 0;
        for (index, field) in fields.take(8).enumerate() {
            let counter = field.parse::<u64>().ok()?;
            total += counter;
            if matches!(index, 3 | 4) {
                idle += counter;
            }
        }
        state.update(total, idle)
    }

    fn network(&self) -> Value {
        let Some(source) = read("/proc/net/dev") else {
            return Value::Null;
        };
        let (mut download, mut upload) = (0u64, 0u64);
        for line in source.lines() {
            if let Some((name, counters)) = line.split_once(':') {
                if name.trim() == "lo" {
                    continue;
                }
                let fields: Vec<_> = counters.split_whitespace().collect();
                if let (Some(rx), Some(tx)) = (fields.first(), fields.get(8)) {
                    download = download.saturating_add(rx.parse().unwrap_or_default());
                    upload = upload.saturating_add(tx.parse().unwrap_or_default());
                }
            }
        }
        let mut state = self
            .network
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let now = std::time::Instant::now();
        let speeds = state
            .replace((now, download, upload))
            .and_then(|(old, rx, tx)| {
                let seconds = (now - old).as_secs_f64();
                Some((
                    download.checked_sub(rx)? as f64 / seconds,
                    upload.checked_sub(tx)? as f64 / seconds,
                ))
            });
        json!({"download": speeds.map(|speed| speed.0), "upload": speeds.map(|speed| speed.1)})
    }

    pub fn snapshot(&self, config: &Config) -> Value {
        let mut values = serde_json::Map::new();
        for widget in &config.widgets {
            let (key, value) = match widget {
                Widget::Cpu => ("cpu", json!(self.cpu())),
                Widget::Memory => ("memory", memory(false).unwrap_or(Value::Null)),
                Widget::Swap => ("swap", memory(true).unwrap_or(Value::Null)),
                Widget::Gpu => ("gpu", crate::linux::gpus()),
                Widget::Sensors => ("sensors", crate::linux::sensors()),
                Widget::Network => ("network", self.network()),
                Widget::Alerts => ("alerts", json!(alert_messages())),
                Widget::Disk => (
                    "disk",
                    json!(
                        config
                            .disks
                            .iter()
                            .map(|path| {
                                let stats = statvfs(path).ok().and_then(|stats| {
                                    usage(
                                        stats.blocks() * stats.fragment_size(),
                                        stats.blocks_free() * stats.fragment_size(),
                                    )
                                });
                                json!({"path": path, "usage": stats})
                            })
                            .collect::<Vec<_>>()
                    ),
                ),
                Widget::System => ("system", system()),
                Widget::Battery => ("battery", batteries()),
                Widget::Links | Widget::Notes | Widget::Tasks | Widget::Actions => continue,
            };
            values.insert(key.into(), value);
        }
        Value::Object(values)
    }
}

fn usage(total: u64, free: u64) -> Option<Value> {
    if total == 0 {
        return None;
    }
    let used = total.checked_sub(free)?;
    Some(json!({"total": total, "used": used, "percent": 100.0 * used as f64 / total as f64}))
}

fn memory(swap: bool) -> Option<Value> {
    let source = read("/proc/meminfo")?;
    let field = |key| -> Option<u64> {
        source
            .lines()
            .find_map(|line| line.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()?
            .checked_mul(1024)
    };
    if swap {
        let total = field("SwapTotal:")?;
        if total == 0 {
            return Some(json!({"total": 0, "used": 0, "percent": 0}));
        }
        usage(total, field("SwapFree:")?)
    } else {
        usage(field("MemTotal:")?, field("MemAvailable:")?)
    }
}

fn system() -> Value {
    let release = read("/etc/os-release")
        .or_else(|| read("/usr/lib/os-release"))
        .unwrap_or_default();
    let distro = release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .unwrap_or("Linux")
        .trim_matches(['"', '\'']);
    let uptime = read("/proc/uptime").and_then(|value| {
        value
            .split_whitespace()
            .next()?
            .split('.')
            .next()?
            .parse::<u64>()
            .ok()
    });
    let text = |path| read(path).map(|value| value.trim().to_owned());
    json!({"hostname": text("/proc/sys/kernel/hostname"), "distro": distro,
        "kernel": text("/proc/sys/kernel/osrelease"), "uptime": uptime, "desktop": std::env::var("XDG_CURRENT_DESKTOP").ok(), "session": std::env::var("XDG_SESSION_TYPE").ok()})
}

fn batteries() -> Value {
    let mut devices: Vec<_> = fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .collect();
    devices.sort_by_key(|device| device.file_name());
    json!(devices.iter().filter_map(|device| {
        let path = device.path();
        if read(path.join("type"))?.trim() != "Battery" { return None; }
        let percent = read(path.join("capacity"))
            .and_then(|value| value.trim().parse::<u8>().ok()).filter(|value| *value <= 100);
        let status = read(path.join("status")).map(|value| value.trim().to_owned());
        Some(json!({"name": device.file_name().to_string_lossy(), "percent": percent, "status": status}))
    }).collect::<Vec<_>>())
}

fn alert_messages() -> Vec<&'static str> {
    let mut alerts = Vec::new();
    if memory(false)
        .and_then(|value| value["percent"].as_f64())
        .is_some_and(|percent| percent >= 90.0)
    {
        alerts.push("memoryHigh");
    }
    if batteries().as_array().is_some_and(|batteries| {
        batteries.iter().any(|battery| {
            battery["status"].as_str() == Some("Discharging")
                && battery["percent"]
                    .as_u64()
                    .is_some_and(|percent| percent <= 15)
        })
    }) {
        alerts.push("batteryLow");
    }
    alerts
}

#[cfg(test)]
mod tests {
    use super::Cpu;

    #[test]
    fn cpu_recovers_after_counter_discontinuities() {
        let mut cpu = Cpu::default();
        assert_eq!(cpu.update(100, 40), None);
        assert_eq!(cpu.update(200, 90), Some(50.0));
        assert_eq!(cpu.update(200, 90), Some(50.0));
        assert_eq!(cpu.update(10, 5), None);
        assert_eq!(cpu.update(110, 30), Some(75.0));
        assert_eq!(cpu.update(120, 29), None);
        assert_eq!(cpu.update(125, 40), None);
        assert_eq!(cpu.update(225, 120), Some(20.0));
    }
}
