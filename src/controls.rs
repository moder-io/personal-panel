use serde::Deserialize;
use std::{
    collections::HashMap,
    fs,
    path::Path,
    process::{Command, Stdio},
};
use zbus::zvariant::Value;

#[derive(Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "camelCase")]
pub enum Control {
    DesktopSettings {
        page: DesktopPage,
    },
    Mount {
        device: String,
    },
    Unmount {
        device: String,
    },
    BrowseMount {
        path: String,
    },
    Volume {
        percent: u8,
        microphone: bool,
    },
    Mute {
        muted: bool,
        microphone: bool,
    },
    AudioDefault {
        id: u32,
    },
    Wifi {
        enabled: bool,
    },
    NetworkProfile {
        uuid: String,
        active: bool,
    },
    PowerProfile {
        profile: PowerProfile,
    },
    Service {
        unit: String,
        scope: ServiceScope,
        action: ServiceAction,
    },
    LaunchApplication {
        id: String,
    },
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DesktopPage {
    Display,
    NightLight,
    Sound,
    Network,
    Bluetooth,
    Wallpaper,
    Theme,
    Icons,
    Fonts,
    Cursor,
    Shortcuts,
    Windows,
    Effects,
    Energy,
    Autostart,
    Printers,
    Keyboard,
    Mouse,
    DefaultApps,
    Users,
}

fn kde_page(page: DesktopPage) -> &'static str {
    match page {
        DesktopPage::Display => "kcm_kscreen",
        DesktopPage::NightLight => "kcm_nightlight",
        DesktopPage::Sound => "kcm_pulseaudio",
        DesktopPage::Network => "kcm_networkmanagement",
        DesktopPage::Bluetooth => "kcm_bluetooth",
        DesktopPage::Wallpaper => "kcm_wallpaper",
        DesktopPage::Theme => "kcm_lookandfeel",
        DesktopPage::Icons => "kcm_icons",
        DesktopPage::Fonts => "kcm_fonts",
        DesktopPage::Cursor => "kcm_cursortheme",
        DesktopPage::Shortcuts => "kcm_keys",
        DesktopPage::Windows => "kcm_kwinoptions",
        DesktopPage::Effects => "kcm_kwin_effects",
        DesktopPage::Energy => "kcm_powerdevilprofilesconfig",
        DesktopPage::Autostart => "kcm_autostart",
        DesktopPage::Printers => "kcm_printer_manager",
        DesktopPage::Keyboard => "kcm_keyboard",
        DesktopPage::Mouse => "kcm_mouse",
        DesktopPage::DefaultApps => "kcm_componentchooser",
        DesktopPage::Users => "kcm_users",
    }
}

pub fn kde_available() -> bool {
    crate::linux::is_kde() && Path::new("/usr/bin/kcmshell6").is_file()
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PowerProfile {
    PowerSaver,
    Balanced,
    Performance,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceScope {
    User,
    System,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceAction {
    Start,
    Stop,
    Restart,
    Enable,
    Disable,
}

impl Control {
    pub fn confirmation(&self, es: bool) -> Option<String> {
        let prompt = match self {
            Self::Mount { device } => {
                if es {
                    format!("¿Montar /dev/{device}?")
                } else {
                    format!("Mount /dev/{device}?")
                }
            }
            Self::Unmount { device } => {
                if es {
                    format!("¿Desmontar /dev/{device}? Guarda los archivos abiertos primero.")
                } else {
                    format!("Unmount /dev/{device}? Save open files first.")
                }
            }
            Self::Wifi { enabled } => {
                if es {
                    format!(
                        "¿{} Wi-Fi?",
                        if *enabled { "Activar" } else { "Desactivar" }
                    )
                } else {
                    format!("{} Wi-Fi?", if *enabled { "Enable" } else { "Disable" })
                }
            }
            Self::NetworkProfile { uuid, active } => {
                if es {
                    format!(
                        "¿{} la conexión {uuid}?",
                        if *active { "Activar" } else { "Desactivar" }
                    )
                } else {
                    format!(
                        "{} connection {uuid}?",
                        if *active { "Activate" } else { "Deactivate" }
                    )
                }
            }
            Self::Service {
                unit,
                scope,
                action,
            } => {
                let operation = match (action, es) {
                    (ServiceAction::Start, true) => "Iniciar",
                    (ServiceAction::Start, false) => "Start",
                    (ServiceAction::Stop, true) => "Detener",
                    (ServiceAction::Stop, false) => "Stop",
                    (ServiceAction::Restart, true) => "Reiniciar",
                    (ServiceAction::Restart, false) => "Restart",
                    (ServiceAction::Enable, true) => "Habilitar",
                    (ServiceAction::Enable, false) => "Enable",
                    (ServiceAction::Disable, true) => "Deshabilitar",
                    (ServiceAction::Disable, false) => "Disable",
                };
                let group = match (scope, es) {
                    (ServiceScope::User, true) => "usuario",
                    (ServiceScope::System, true) => "sistema",
                    (ServiceScope::User, false) => "user",
                    (ServiceScope::System, false) => "system",
                };
                if es {
                    format!("¿{operation} {unit} ({group})?")
                } else {
                    format!("{operation} {unit} ({group})?")
                }
            }
            _ => return None,
        };
        Some(prompt)
    }

    pub fn validate(&self) -> Result<(), String> {
        let valid = match self {
            Self::DesktopSettings { .. } => kde_available(),
            Self::Mount { device } | Self::Unmount { device } => {
                identifier(device, 64, b"_") && Path::new("/sys/class/block").join(device).exists()
            }
            Self::BrowseMount { path } => Path::new(path).is_absolute() && path.len() <= 4096,
            Self::Volume { percent, .. } => *percent <= 100,
            Self::AudioDefault { id } => *id > 0,
            Self::NetworkProfile { uuid, .. } => {
                uuid.len() == 36
                    && uuid.bytes().enumerate().all(|(index, byte)| {
                        if matches!(index, 8 | 13 | 18 | 23) {
                            byte == b'-'
                        } else {
                            byte.is_ascii_hexdigit()
                        }
                    })
            }
            Self::Service { unit, .. } => {
                identifier(unit, 255, b"_.@:-") && unit.ends_with(".service") && unit != ".service"
            }
            Self::LaunchApplication { id } => {
                identifier(id, 255, b"_.-") && id.ends_with(".desktop")
            }
            _ => true,
        };
        if valid {
            Ok(())
        } else {
            Err("Invalid or unavailable target".into())
        }
    }
}

fn identifier(value: &str, max: usize, extra: &[u8]) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && value.len() <= max
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || extra.contains(&byte))
}

async fn block(device: &str, mount: bool) -> Result<(), String> {
    async fn call(device: &str, mount: bool) -> zbus::Result<()> {
        let connection = zbus::Connection::system().await?;
        let path = format!("/org/freedesktop/UDisks2/block_devices/{device}");
        let filesystem = zbus::Proxy::new(
            &connection,
            "org.freedesktop.UDisks2",
            path,
            "org.freedesktop.UDisks2.Filesystem",
        )
        .await?;
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        if mount {
            let _: String = filesystem.call("Mount", &(options,)).await?;
            Ok(())
        } else {
            filesystem.call("Unmount", &(options,)).await
        }
    }
    call(device, mount).await.map_err(|error| error.to_string())
}

fn output(executable: &str, args: &[&str]) -> Result<(), String> {
    let path = Path::new("/usr/bin").join(executable);
    if !path.is_file() {
        return Err(format!("Dependency unavailable: {executable}"));
    }
    let output = Command::new("/usr/bin/timeout")
        .arg("35s")
        .arg(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    let description = String::from_utf8_lossy(&output.stderr);
    Err(if description.trim().is_empty() {
        format!("{executable}: {}", output.status)
    } else {
        description.trim().to_owned()
    })
}

fn reject_critical_mount(device: &str) -> Result<(), String> {
    let identity = fs::read_to_string(Path::new("/sys/class/block").join(device).join("dev"))
        .map_err(|error| error.to_string())?;
    let mounts = fs::read_to_string("/proc/self/mountinfo").map_err(|error| error.to_string())?;
    let protected = mounts.lines().any(|line| {
        let fields: Vec<_> = line.split_whitespace().take(5).collect();
        fields.get(2) == Some(&identity.trim())
            && fields.get(4).is_some_and(|path| {
                matches!(
                    *path,
                    "/" | "/home" | "/usr" | "/var" | "/boot" | "/boot/efi" | "/etc"
                )
            })
    });
    if protected {
        Err("System mount is protected".into())
    } else {
        Ok(())
    }
}

fn is_mount(path: &str) -> bool {
    // mountinfo escapes whitespace and literal backslashes with octal codes.
    let escaped = path
        .replace('\\', "\\134")
        .replace(' ', "\\040")
        .replace('\t', "\\011")
        .replace('\n', "\\012");
    fs::read_to_string("/proc/self/mountinfo").is_ok_and(|data| {
        data.lines()
            .any(|line| line.split_whitespace().nth(4) == Some(&escaped))
    })
}

pub async fn apply(control: Control) -> Result<(), String> {
    control.validate()?;
    match control {
        Control::Mount { device } => return block(&device, true).await,
        Control::Unmount { device } => {
            reject_critical_mount(&device)?;
            return block(&device, false).await;
        }
        _ => {}
    }
    tauri::async_runtime::spawn_blocking(move || match control {
        Control::DesktopSettings { page } => {
            let mut child = Command::new("/usr/bin/kcmshell6")
                .arg(kde_page(page))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|error| error.to_string())?;
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            Ok(())
        }
        Control::BrowseMount { path } if is_mount(&path) => output("xdg-open", &[&path]),
        Control::Volume {
            percent,
            microphone,
        } => output(
            "wpctl",
            &[
                "set-volume",
                audio_target(microphone),
                &format!("{percent}%"),
            ],
        ),
        Control::Mute { muted, microphone } => output(
            "wpctl",
            &[
                "set-mute",
                audio_target(microphone),
                if muted { "1" } else { "0" },
            ],
        ),
        Control::AudioDefault { id } => output("wpctl", &["set-default", &id.to_string()]),
        Control::Wifi { enabled } => output(
            "nmcli",
            &["radio", "wifi", if enabled { "on" } else { "off" }],
        ),
        Control::NetworkProfile { uuid, active } => output(
            "nmcli",
            &[
                "connection",
                if active { "up" } else { "down" },
                "uuid",
                &uuid,
            ],
        ),
        Control::PowerProfile { profile } => output(
            "powerprofilesctl",
            &[
                "set",
                match profile {
                    PowerProfile::PowerSaver => "power-saver",
                    PowerProfile::Balanced => "balanced",
                    PowerProfile::Performance => "performance",
                },
            ],
        ),
        Control::Service {
            unit,
            scope,
            action,
        } => {
            let verb = match action {
                ServiceAction::Start => "start",
                ServiceAction::Stop => "stop",
                ServiceAction::Restart => "restart",
                ServiceAction::Enable => "enable",
                ServiceAction::Disable => "disable",
            };
            let scope = match scope {
                ServiceScope::User => "--user",
                ServiceScope::System => "--system",
            };
            output("systemctl", &[scope, verb, "--", &unit])
        }
        Control::LaunchApplication { id } if crate::linux::has_application(&id) => {
            output("gtk-launch", &[&id])
        }
        _ => Err("Invalid or unavailable target".into()),
    })
    .await
    .map_err(|error| error.to_string())?
}

fn audio_target(microphone: bool) -> &'static str {
    if microphone {
        "@DEFAULT_AUDIO_SOURCE@"
    } else {
        "@DEFAULT_AUDIO_SINK@"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_options_and_path_traversal() {
        for unit in [
            "--help.service",
            "../../sshd.service",
            "ssh.service;id",
            "ssh.target",
        ] {
            let control = Control::Service {
                unit: unit.into(),
                scope: ServiceScope::System,
                action: ServiceAction::Stop,
            };
            assert!(control.validate().is_err(), "{unit}");
        }
        assert!(
            Control::Volume {
                percent: 101,
                microphone: false
            }
            .validate()
            .is_err()
        );
    }
}
