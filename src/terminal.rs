use base64::{Engine as _, engine::general_purpose::STANDARD};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    thread,
};
use tauri::{State, ipc::Channel};

const LIMIT: usize = 12;

struct Session {
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    input: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(group) = self
            .master
            .process_group_leader()
            .filter(|group| *group > 1)
        {
            // The foreground job can belong to a different process group than the shell.
            unsafe {
                nix::libc::killpg(group, nix::libc::SIGHUP);
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub struct Terminals {
    next: u32,
    sessions: HashMap<u32, Session>,
}

fn error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn size(cols: u16, rows: u16) -> Result<PtySize, String> {
    if !(2..=500).contains(&cols) || !(2..=300).contains(&rows) {
        return Err("Invalid terminal dimensions".into());
    }
    Ok(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    })
}

#[tauri::command]
pub fn terminal_shells() -> Vec<String> {
    ["bash", "zsh", "fish"]
        .into_iter()
        .filter(|name| shell_path(name).is_some())
        .map(str::to_owned)
        .collect()
}

fn shell_path(shell: &str) -> Option<String> {
    if !matches!(shell, "bash" | "zsh" | "fish") {
        return None;
    }
    ["/usr/bin", "/bin"]
        .into_iter()
        .map(|directory| format!("{directory}/{shell}"))
        .find(|path| Path::new(path).is_file())
}

#[tauri::command]
pub async fn terminal_open(
    sessions: State<'_, Arc<Mutex<Terminals>>>,
    shell: String,
    cols: u16,
    rows: u16,
    channel: Channel<Option<String>>,
) -> Result<u32, String> {
    let sessions = Arc::clone(&sessions);
    tauri::async_runtime::spawn_blocking(move || {
        let path = shell_path(&shell).ok_or("Shell unavailable")?;
        let mut state = sessions.lock().map_err(error)?;
        if state.sessions.len() >= LIMIT {
            return Err("Terminal tab limit reached".into());
        }
        let pair = native_pty_system()
            .openpty(size(cols, rows)?)
            .map_err(error)?;
        let mut command = CommandBuilder::new(path);
        command.arg("-i");
        command.env("TERM", "xterm-256color");
        if let Some(home) = std::env::var_os("HOME") {
            command.cwd(home);
        }
        let mut reader = pair.master.try_clone_reader().map_err(error)?;
        let input = Arc::new(Mutex::new(pair.master.take_writer().map_err(error)?));
        let child = pair.slave.spawn_command(command).map_err(error)?;
        drop(pair.slave);
        state.next = state
            .next
            .checked_add(1)
            .ok_or("Terminal ID limit reached")?;
        let id = state.next;
        state.sessions.insert(
            id,
            Session {
                child,
                master: pair.master,
                input,
            },
        );
        drop(state);
        let reference = Arc::downgrade(&sessions);
        thread::spawn(move || {
            let mut buffer = [0; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(length) => {
                        if channel
                            .send(Some(STANDARD.encode(&buffer[..length])))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            if let Some(sessions) = reference.upgrade() {
                let ended = sessions
                    .lock()
                    .ok()
                    .and_then(|mut sessions| sessions.sessions.remove(&id));
                drop(ended);
            }
            let _ = channel.send(None);
        });
        Ok(id)
    })
    .await
    .map_err(error)?
}

#[tauri::command]
pub async fn terminal_input(
    sessions: State<'_, Arc<Mutex<Terminals>>>,
    id: u32,
    data: String,
) -> Result<(), String> {
    if data.len() > 262_144 {
        return Err("Terminal paste exceeds 256 KiB".into());
    }
    let input = sessions
        .lock()
        .map_err(error)?
        .sessions
        .get(&id)
        .map(|terminal| Arc::clone(&terminal.input))
        .ok_or("Terminal has closed")?;
    tauri::async_runtime::spawn_blocking(move || {
        input
            .lock()
            .map_err(error)?
            .write_all(data.as_bytes())
            .map_err(error)
    })
    .await
    .map_err(error)?
}

#[tauri::command]
pub fn terminal_resize(
    sessions: State<'_, Arc<Mutex<Terminals>>>,
    id: u32,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    let state = sessions.lock().map_err(error)?;
    let terminal = state.sessions.get(&id).ok_or("Terminal has closed")?;
    terminal.master.resize(size(cols, rows)?).map_err(error)
}

#[tauri::command]
pub async fn terminal_close(
    sessions: State<'_, Arc<Mutex<Terminals>>>,
    id: u32,
) -> Result<(), String> {
    let removed = sessions.lock().map_err(error)?.sessions.remove(&id);
    tauri::async_runtime::spawn_blocking(move || drop(removed))
        .await
        .map_err(error)?;
    Ok(())
}

#[tauri::command]
pub fn terminal_copy(app: tauri::AppHandle, text: String) -> Result<(), String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    if text.len() > 262_144 {
        return Err("Selection exceeds 256 KiB".into());
    }
    app.clipboard().write_text(text).map_err(error)
}

#[tauri::command]
pub fn terminal_paste(app: tauri::AppHandle) -> Result<String, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let text = app.clipboard().read_text().map_err(error)?;
    if text.len() > 262_144 {
        return Err("Clipboard exceeds 256 KiB".into());
    }
    Ok(text)
}
