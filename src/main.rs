mod center;
mod config;
mod controls;
mod files;
mod linux;
mod metrics;
mod terminal;

use config::Config;
use linux::{Action, Module, Process, ProcessSampler, Signal};
use metrics::Metrics;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{
    AppHandle, Manager, State,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const PROFILE_MAX_BYTES: u64 = 2_000_000;

#[derive(Default, Deserialize, Serialize, Clone)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Profile {
    config: Option<Value>,
    notes: String,
    tasks: Vec<Task>,
    hide_tray: bool,
    notifications: bool,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
struct Task {
    text: String,
    done: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    starred: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    due: Option<chrono::NaiveDate>,
}

impl Profile {
    fn validate(&mut self) -> Result<(), String> {
        if self.notes.len() > 262_144
            || self.tasks.len() > 1000
            || self
                .tasks
                .iter()
                .any(|task| task.text.trim().is_empty() || task.text.len() > 800)
        {
            return Err("Notes or tasks exceed the supported limits".into());
        }
        if self
            .tasks
            .iter()
            .filter_map(|task| task.due)
            .any(|date| !(1..=9999).contains(&chrono::Datelike::year(&date)))
        {
            return Err("Task due date outside supported range".into());
        }
        if let Some(config) = &mut self.config {
            *config =
                serde_json::to_value(Config::parse(&config.to_string()).map_err(error_string)?)
                    .map_err(error_string)?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct StartupIssues {
    config: Option<String>,
    profile: Option<String>,
}

struct Desktop {
    profile: Mutex<Profile>,
    source: Config,
    issues: StartupIssues,
    file: PathBuf,
    metrics: Metrics,
    processes: Mutex<ProcessSampler>,
}

fn error_string(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn write_json(
    path: &std::path::Path,
    value: &impl Serialize,
    max_bytes: Option<u64>,
) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid path")?;
    fs::create_dir_all(parent).map_err(error_string)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(error_string)?;
    serde_json::to_writer_pretty(&mut temporary, value).map_err(error_string)?;
    temporary.flush().map_err(error_string)?;
    if let Some(limit) = max_bytes
        && temporary.as_file().metadata().map_err(error_string)?.len() > limit
    {
        return Err("Profile exceeds 2 MB".into());
    }
    temporary.as_file().sync_all().map_err(error_string)?;
    temporary.persist(path).map_err(error_string)?;
    Ok(())
}

#[tauri::command]
fn profile(state: State<'_, Arc<Desktop>>) -> Result<Value, String> {
    let profile = state.profile.lock().map_err(error_string)?;
    Ok(json!({"profile": *profile, "config": state.source, "issues": state.issues}))
}

#[tauri::command]
fn save_profile(
    app: AppHandle,
    state: State<'_, Arc<Desktop>>,
    mut value: Profile,
) -> Result<Profile, String> {
    if let Some(error) = &state.issues.profile {
        return Err(error.clone());
    }
    value.validate()?;
    let mut current = state.profile.lock().map_err(error_string)?;
    write_json(&state.file, &value, Some(PROFILE_MAX_BYTES))?;
    if current.hide_tray != value.hide_tray
        && let Some(tray) = app.tray_by_id("panel")
        && let Err(error) = tray.set_visible(!value.hide_tray)
    {
        eprintln!("System tray: {error}");
    }
    *current = value.clone();
    Ok(value)
}

#[tauri::command]
async fn dashboard(
    window: tauri::WebviewWindow,
    state: State<'_, Arc<Desktop>>,
) -> Result<Value, String> {
    if window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(true) {
        return Ok(Value::Null);
    }
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let custom = state.profile.lock().map_err(error_string)?.config.clone();
        let config = custom
            .map(|config| Config::parse(&config.to_string()).map_err(error_string))
            .transpose()?;
        Ok(state
            .metrics
            .snapshot(config.as_ref().unwrap_or(&state.source)))
    })
    .await
    .map_err(error_string)?
}

#[tauri::command]
async fn hardware(window: tauri::WebviewWindow) -> Result<Value, String> {
    if window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(true) {
        return Ok(Value::Null);
    }
    tauri::async_runtime::spawn_blocking(linux::hardware)
        .await
        .map_err(error_string)
}

#[tauri::command]
async fn processes(
    window: tauri::WebviewWindow,
    state: State<'_, Arc<Desktop>>,
) -> Result<Option<Vec<Process>>, String> {
    if window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(true) {
        return Ok(None);
    }
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        Ok(Some(state.processes.lock().map_err(error_string)?.sample()))
    })
    .await
    .map_err(error_string)?
}

#[tauri::command]
async fn system_module(window: tauri::WebviewWindow, section: Module) -> Result<Value, String> {
    let mut result = tauri::async_runtime::spawn_blocking(move || linux::module(section))
        .await
        .map_err(error_string)?;
    result["kdeSettings"] = json!(controls::kde_available());
    if section == Module::Storage {
        result["smart"] = linux::disk_health().await.unwrap_or(Value::Null);
    }
    if section == Module::Displays {
        let monitors = window.available_monitors().map_err(error_string)?;
        result["desktopMonitors"] = json!(monitors.iter().map(|monitor| {
            json!({"model": monitor.name(), "width": monitor.size().width, "height": monitor.size().height,
                "x": monitor.position().x, "y": monitor.position().y, "scale": monitor.scale_factor()})
        }).collect::<Vec<_>>());
    }
    Ok(result)
}

async fn confirm(
    app: AppHandle,
    es: bool,
    action_es: String,
    action_en: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let message = if es { action_es } else { action_en };
        if app
            .dialog()
            .message(message)
            .title("Personal Panel")
            .buttons(MessageDialogButtons::YesNo)
            .blocking_show()
        {
            Ok(())
        } else {
            Err(if es {
                "Operación cancelada"
            } else {
                "Operation canceled"
            }
            .into())
        }
    })
    .await
    .map_err(error_string)?
}

#[tauri::command]
async fn process_signal(
    app: AppHandle,
    pid: u32,
    start: u64,
    signal: Signal,
    es: bool,
) -> Result<(), String> {
    let (spanish, english) = match signal {
        Signal::Terminate => ("Finalizar", "Terminate"),
        Signal::Pause => ("Pausar", "Pause"),
        Signal::Resume => ("Reanudar", "Resume"),
    };
    confirm(
        app,
        es,
        format!("¿{spanish} el proceso {pid}?"),
        format!("{english} process {pid}?"),
    )
    .await?;
    linux::signal_process(pid, start, signal)
}

#[tauri::command]
async fn power_action(app: AppHandle, action: Action, es: bool) -> Result<(), String> {
    let (spanish, english) = match action {
        Action::PowerOff => ("apagar", "shut down"),
        Action::Restart => ("reiniciar", "restart"),
        Action::Suspend => ("suspender", "suspend"),
        Action::Lock => ("bloquear", "lock"),
    };
    confirm(
        app,
        es,
        format!("¿Quieres {spanish} el equipo?"),
        format!("Do you want to {english} this computer?"),
    )
    .await?;
    linux::power(action).await
}

#[tauri::command]
fn autostart_status(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(error_string)
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(error_string)
}

#[tauri::command]
fn native_notification(
    app: AppHandle,
    state: State<'_, Arc<Desktop>>,
    key: &str,
    es: bool,
) -> Result<(), String> {
    if !state.profile.lock().map_err(error_string)?.notifications {
        return Ok(());
    }
    let body = match (key, es) {
        ("test", true) => "Las notificaciones están activadas.",
        ("test", false) => "Notifications are enabled.",
        ("batteryLow", true) => "La batería está baja.",
        ("batteryLow", false) => "Battery is low.",
        ("memoryHigh", true) => "El uso de memoria supera el 90 %.",
        ("memoryHigh", false) => "Memory usage is above 90%.",
        _ => return Err("Unknown notification".into()),
    };
    app.notification()
        .builder()
        .title("Personal Panel")
        .body(body)
        .show()
        .map_err(error_string)
}

#[tauri::command]
fn open_link(app: AppHandle, state: State<'_, Arc<Desktop>>, index: usize) -> Result<(), String> {
    let profile = state.profile.lock().map_err(error_string)?;
    let config = profile
        .config
        .clone()
        .unwrap_or_else(|| json!(state.source));
    let url = config["links"]
        .get(index)
        .and_then(|link| link["url"].as_str())
        .ok_or("Unknown link")?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(error_string)
}

#[tauri::command]
async fn transfer_profile(
    app: AppHandle,
    state: State<'_, Arc<Desktop>>,
    export: bool,
    es: bool,
) -> Result<Option<Profile>, String> {
    if let Some(error) = &state.issues.profile {
        return Err(error.clone());
    }
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file().add_filter("JSON", &["json"]);
        let selection = if export {
            dialog
                .set_file_name("personal-panel.json")
                .blocking_save_file()
        } else {
            dialog.blocking_pick_file()
        };
        let Some(selection) = selection else {
            return Ok(None);
        };
        let path = selection.into_path().map_err(error_string)?;
        if export {
            let profile = state.profile.lock().map_err(error_string)?;
            let mut export = profile.clone();
            export.config.get_or_insert_with(|| json!(state.source));
            write_json(&path, &export, Some(PROFILE_MAX_BYTES))?;
            Ok(None)
        } else {
            let imported = read_profile(&path)?;
            let notes = imported.notes.chars().count();
            let tasks = imported.tasks.len();
            let prompt = if es {
                format!("¿Reemplazar el perfil local?\n{}\nLa importación contiene {notes} caracteres de notas y {tasks} tareas.", path.display())
            } else {
                format!("Replace the local profile?\n{}\nThe import contains {notes} note characters and {tasks} tasks.", path.display())
            };
            let confirmed = app.dialog().message(prompt).title("Personal Panel")
                .buttons(MessageDialogButtons::YesNo).blocking_show();
            Ok(confirmed.then_some(imported))
        }
    })
    .await
    .map_err(error_string)?
}

fn load_local_profile(path: &std::path::Path) -> (Profile, Option<String>) {
    let result = match fs::symlink_metadata(path) {
        Ok(_) => read_profile(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Profile::default()),
        Err(error) => Err(error.to_string()),
    };
    match result {
        Ok(profile) => (profile, None),
        Err(error) => (
            Profile::default(),
            Some(format!("{}: {error}", path.display())),
        ),
    }
}

fn read_profile(path: &std::path::Path) -> Result<Profile, String> {
    use std::io::Read;
    if !fs::metadata(path).map_err(error_string)?.is_file() {
        return Err("The profile must be a regular file".into());
    }
    let mut data = String::new();
    fs::File::open(path)
        .map_err(error_string)?
        .take(PROFILE_MAX_BYTES + 1)
        .read_to_string(&mut data)
        .map_err(error_string)?;
    if data.len() as u64 > PROFILE_MAX_BYTES {
        return Err("Profile exceeds 2 MB".into());
    }
    let mut profile: Profile = serde_json::from_str(&data).map_err(error_string)?;
    profile.validate()?;
    Ok(profile)
}

#[tauri::command]
async fn control(app: AppHandle, input: controls::Control, es: bool) -> Result<(), String> {
    input.validate()?;
    if let Some(message) = input.confirmation(es) {
        confirm(app, es, message.clone(), message).await?;
    }
    controls::apply(input).await
}

#[tauri::command]
async fn export_diagnostics(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let selection = app
            .dialog()
            .file()
            .add_filter("JSON", &["json"])
            .set_file_name("personal-panel-diagnostics.json")
            .blocking_save_file();
        if let Some(selection) = selection {
            let path = selection.into_path().map_err(error_string)?;
            let report = linux::module(Module::Diagnostics);
            write_json(&path, &report, None)?;
        }
        Ok(())
    })
    .await
    .map_err(error_string)?
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    if nix::unistd::geteuid().is_root() {
        eprintln!("Run Personal Panel as your desktop user.");
        std::process::exit(1);
    }

    // WebKit's accelerated compositor can crash inside NVIDIA EGL on Wayland.
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty())
        || std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland");
    if wayland && std::path::Path::new("/sys/module/nvidia").exists() {
        for key in [
            "WEBKIT_DISABLE_DMABUF_RENDERER",
            "WEBKIT_DISABLE_COMPOSITING_MODE",
        ] {
            if std::env::var_os(key).is_none() {
                // SAFETY: this runs on the main thread before GTK, WebKit or Tauri starts.
                unsafe { std::env::set_var(key, "1") };
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_window(app)
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let (source, config_issue) = match Config::load(None) {
                Ok(config) => (config, None),
                Err(error) => (Config::parse("{}")?, Some(error.to_string())),
            };
            let file = app.path().app_data_dir()?.join("profile.json");
            let (profile, profile_issue) = load_local_profile(&file);
            let hide_tray = profile.hide_tray;
            app.manage(Arc::new(Mutex::new(terminal::Terminals::default())));
            let metrics = Metrics::default();
            metrics.cpu();
            app.manage(Arc::new(Desktop {
                profile: Mutex::new(profile),
                source,
                issues: StartupIssues {
                    config: config_issue,
                    profile: profile_issue,
                },
                file,
                metrics,
                processes: Mutex::default(),
            }));
            let open = MenuItem::with_id(app, "open", "Personal Panel", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit / Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let mut builder = TrayIconBuilder::with_id("panel")
                .menu(&menu)
                .tooltip("Personal Panel")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => show_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }
            match builder.build(app) {
                Ok(tray) if hide_tray => {
                    let _ = tray.set_visible(false);
                }
                Ok(_) => {}
                Err(error) => eprintln!("System tray unavailable: {error}"),
            }
            show_window(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            center::overview,
            center::launch_tool,
            profile,
            save_profile,
            dashboard,
            hardware,
            processes,
            system_module,
            process_signal,
            power_action,
            autostart_status,
            set_autostart,
            native_notification,
            open_link,
            transfer_profile,
            control,
            export_diagnostics,
            terminal::terminal_shells,
            terminal::terminal_open,
            terminal::terminal_input,
            terminal::terminal_resize,
            terminal::terminal_close,
            terminal::terminal_copy,
            terminal::terminal_paste,
            files::scan_folder,
            files::create_backup
        ])
        .run(tauri::generate_context!())
        .expect("Personal Panel failed to start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_profile_keeps_invalid_data_and_uses_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("profile.json");
        assert!(load_local_profile(&file).1.is_none());
        let invalid = b"{broken JSON";
        fs::write(&file, invalid).unwrap();

        let (profile, issue) = load_local_profile(&file);
        assert!(profile.notes.is_empty());
        assert!(issue.unwrap().contains(file.to_str().unwrap()));
        assert_eq!(fs::read(&file).unwrap(), invalid);
    }

    #[test]
    fn tasks_keep_legacy_defaults_and_persist_stars() {
        let legacy = serde_json::json!({"text": "Test", "done": false});
        let mut task: Task = serde_json::from_value(legacy.clone()).unwrap();
        assert!(!task.starred);
        assert_eq!(serde_json::to_value(&task).unwrap(), legacy);
        task.starred = true;
        let saved = serde_json::to_string(&task).unwrap();
        assert!(serde_json::from_str::<Task>(&saved).unwrap().starred);
    }

    #[test]
    fn task_deadlines_require_calendar_dates() {
        let parse = |due: &str| {
            serde_json::from_value::<Profile>(serde_json::json!({
                "tasks": [{"text": "Test", "done": false, "due": due}]
            }))
        };
        let mut profile = parse("2028-02-29").unwrap();
        profile.validate().unwrap();
        assert_eq!(
            serde_json::to_value(profile).unwrap()["tasks"][0]["due"],
            "2028-02-29"
        );
        assert!(parse("2027-02-29").is_err());
        assert!(parse("0000-01-01").unwrap().validate().is_err());
    }

    #[test]
    fn oversized_profile_preserves_the_previous_file() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("profile.json");
        let mut profile = Profile {
            notes: "Previous notes".into(),
            ..Profile::default()
        };
        write_json(&file, &profile, Some(PROFILE_MAX_BYTES)).unwrap();
        profile.tasks = vec![
            Task {
                text: "\0".repeat(800),
                done: false,
                starred: false,
                due: None,
            };
            500
        ];
        profile.validate().unwrap();
        assert!(write_json(&file, &profile, Some(PROFILE_MAX_BYTES)).is_err());
        assert_eq!(read_profile(&file).unwrap().notes, "Previous notes");
    }
}
