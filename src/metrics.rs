use crate::config::{Config, Widget};
use nix::sys::statvfs::statvfs;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Mutex};

#[derive(Default)]
pub struct Metrics {
    cpu: Mutex<Cpu>,
}

#[derive(Default)]
struct Cpu {
    previous: Option<(u64, u64)>,
    percent: Option<f64>,
}

fn read(path: impl AsRef<Path>) -> Option<String> {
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
        if let Some((old_total, old_idle)) = state.previous.replace((total, idle)) {
            if total > old_total && idle >= old_idle {
                let elapsed = total - old_total;
                let busy = elapsed.saturating_sub(idle - old_idle);
                state.percent = Some(100.0 * busy as f64 / elapsed as f64);
            }
        }
        state.percent
    }

    pub fn snapshot(&self, config: &Config) -> Value {
        let mut values = serde_json::Map::new();
        for widget in &config.widgets {
            let (key, value) = match widget {
                Widget::Cpu => ("cpu", json!(self.cpu())),
                Widget::Memory => ("memory", memory().unwrap_or(Value::Null)),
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
                Widget::Links | Widget::Notes | Widget::Tasks => continue,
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

fn memory() -> Option<Value> {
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
    usage(field("MemTotal:")?, field("MemAvailable:")?)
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
        "kernel": text("/proc/sys/kernel/osrelease"), "uptime": uptime})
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
