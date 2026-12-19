use crate::linux::command;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    Dev,
    Verify,
    Snapshots,
    Restore,
    Audit,
    Update,
    Containers,
    System,
}

const TOOLS: [Tool; 8] = [
    Tool::Dev,
    Tool::Verify,
    Tool::Snapshots,
    Tool::Restore,
    Tool::Audit,
    Tool::Update,
    Tool::Containers,
    Tool::System,
];

impl Tool {
    fn spec(self, home: &Path) -> (PathBuf, &'static [&'static str]) {
        let bin = home.join(".local/bin");
        match self {
            Self::Dev => (bin.join("agente"), &["panel"]),
            Self::Verify => (bin.join("copias"), &["verificar"]),
            Self::Snapshots => (bin.join("copia-externa"), &["estado"]),
            Self::Restore => (bin.join("copia-externa"), &["restaurar"]),
            Self::Audit => (bin.join("copia-externa"), &["verificar"]),
            Self::Update => (bin.join("actualizar"), &[]),
            Self::Containers => ("/usr/bin/podman".into(), &["system", "df"]),
            Self::System => (bin.join("diagnostico"), &[]),
        }
    }
    fn available(self, home: &Path) -> bool {
        self.spec(home).0.is_file()
            && (matches!(self, Self::Dev) || Path::new("/usr/bin/kitty").is_file())
    }
}

fn read(program: &str, args: &[&str]) -> Option<String> {
    let data = command(program, args);
    (data["status"] == "available").then(|| data["detail"].as_str().unwrap_or_default().to_owned())
}

fn last_snapshot(log: &str) -> Option<&str> {
    log.lines().rev().find_map(|line| {
        let (prefix, record) = line.rsplit_once("snapshot ")?;
        let id = record.strip_suffix(" saved")?;
        (id.len() >= 8 && id.bytes().all(|c| c.is_ascii_hexdigit()))
            .then(|| prefix.split_whitespace().next())
            .flatten()
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    tools: Vec<Tool>,
    system: Option<String>,
    user: Option<String>,
    timer: Option<String>,
    snapshot: Option<String>,
    history: Option<String>,
    packages: Option<String>,
    storage: Option<String>,
    copies: Vec<String>,
}

#[tauri::command]
pub async fn overview() -> Result<Overview, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let home = std::env::home_dir()?;
        let mut copies: Vec<_> = std::fs::read_dir(home.join(".local/state/entorno/copias"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|s| s.starts_with("entorno-") && s.ends_with(".tar.gz"))
            .collect();
        copies.sort_unstable_by(|a, b| b.cmp(a));
        copies.truncate(30);
        let journal = read(
            "journalctl",
            &[
                "--user",
                "-u",
                "entorno.service",
                "-n",
                "300",
                "--no-pager",
                "-o",
                "short-iso",
            ],
        );
        Some(Overview {
            tools: TOOLS.into_iter().filter(|t| t.available(&home)).collect(),
            system: read(
                "systemctl",
                &["--failed", "--no-legend", "--plain", "--no-pager"],
            ),
            user: read(
                "systemctl",
                &["--user", "--failed", "--no-legend", "--plain", "--no-pager"],
            ),
            timer: read(
                "systemctl",
                &[
                    "--user",
                    "list-timers",
                    "entorno.timer",
                    "--no-legend",
                    "--no-pager",
                ],
            ),
            snapshot: journal.as_deref().and_then(last_snapshot).map(String::from),
            history: journal.map(|log| {
                log.lines()
                    .rev()
                    .filter(|line| line.contains("systemd[") && line.contains("entorno.service"))
                    .take(10)
                    .collect::<Vec<_>>()
                    .join("\n")
            }),
            packages: read("rpm", &["-qa", "--last"])
                .map(|s| s.lines().take(12).collect::<Vec<_>>().join("\n")),
            storage: read(
                "df",
                &["-h", "--output=size,used,avail,pcent,target", "/", "/home"],
            ),
            copies,
        })
    })
    .await
    .map_err(crate::error_string)?
    .ok_or_else(|| "HOME".into())
}

#[tauri::command]
pub async fn launch_tool(app: tauri::AppHandle, tool: Tool, es: bool) -> Result<(), String> {
    let home = std::env::home_dir().ok_or("HOME")?;
    let (path, args) = tool.spec(&home);
    let preview = format!("{} {}", path.display(), args.join(" "));
    crate::confirm(
        app,
        es,
        format!("¿Ejecutar esta herramienta local?\n{preview}"),
        format!("Run this local tool?\n{preview}"),
    )
    .await?;
    let mut cmd = if matches!(tool, Tool::Dev) {
        Command::new(path)
    } else {
        let mut terminal = Command::new("/usr/bin/kitty");
        terminal.arg("--hold").arg(path);
        terminal
    };
    let mut child = cmd
        .args(args)
        .current_dir(home)
        .spawn()
        .map_err(crate::error_string)?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_saved_snapshots_count() {
        assert_eq!(last_snapshot("today snapshot deadbeef failed"), None);
        assert_eq!(
            last_snapshot("old snapshot abcdef12 saved\nnew snapshot 01234567 saved\nnext failed"),
            Some("new")
        );
    }
    #[test]
    fn tools_have_fixed_arguments() {
        assert!(serde_json::from_str::<Tool>("\"shell\"").is_err());
        assert_eq!(Tool::Restore.spec(Path::new("/tmp")).1, ["restaurar"]);
    }
}
