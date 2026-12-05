use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{self, Read},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

const ENTRY_LIMIT: usize = 100_000;
const MIN_DUPLICATE: u64 = 65_536;
const HASH_LIMIT: u64 = 512 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    root: PathBuf,
    scanned: usize,
    skipped: usize,
    truncated: bool,
    duplicate_coverage_limited: bool,
    folders: Vec<Size>,
    largest: Vec<Size>,
    duplicates: Vec<Vec<PathBuf>>,
}

#[derive(Serialize)]
struct Size {
    path: PathBuf,
    bytes: u64,
}

fn digest(path: &Path) -> io::Result<Vec<u8>> {
    let descriptor = nix::fcntl::open(
        path,
        nix::fcntl::OFlag::O_RDONLY
            | nix::fcntl::OFlag::O_NOFOLLOW
            | nix::fcntl::OFlag::O_NONBLOCK
            | nix::fcntl::OFlag::O_CLOEXEC,
        nix::sys::stat::Mode::empty(),
    )?;
    let file = fs::File::from(descriptor);
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("File changed during scan"));
    }
    let mut sha = Sha256::new();
    let mut reader = file.take(HASH_LIMIT + 1);
    let bytes = io::copy(&mut reader, &mut sha)?;
    if bytes > HASH_LIMIT {
        return Err(io::Error::other("File exceeded scan limit"));
    }
    Ok(sha.finalize().to_vec())
}

fn scan(root: PathBuf) -> io::Result<Report> {
    let device = fs::metadata(&root)?.dev();
    let mut pending = vec![root.clone()];
    let mut report = Report {
        root: root.clone(),
        scanned: 0,
        skipped: 0,
        truncated: false,
        duplicate_coverage_limited: false,
        folders: Vec::new(),
        largest: Vec::new(),
        duplicates: Vec::new(),
    };
    let mut folders = BTreeMap::<PathBuf, u64>::new();
    let mut sizes: HashMap<u64, Vec<(u64, PathBuf)>> = HashMap::new();
    let mut seen_inodes = std::collections::HashSet::new();
    'scan: while let Some(directory) = pending.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if directory == root => return Err(error),
            Err(_) => {
                report.skipped += 1;
                continue;
            }
        };
        for entry in entries {
            if report.scanned >= ENTRY_LIMIT {
                report.truncated = true;
                break 'scan;
            }
            report.scanned += 1;
            let Ok(entry) = entry else {
                report.skipped += 1;
                continue;
            };
            let Ok(meta) = entry.metadata() else {
                report.skipped += 1;
                continue;
            };
            if meta.dev() != device || meta.is_symlink() {
                report.skipped += 1;
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                pending.push(path);
            } else if meta.is_file() && seen_inodes.insert(meta.ino()) {
                let bytes = meta.size();
                if let Ok(relative) = path.strip_prefix(&root)
                    && relative.components().count() > 1
                    && let Some(top) = relative.components().next()
                {
                    let total = folders.entry(PathBuf::from(top.as_os_str())).or_default();
                    *total = total.saturating_add(bytes);
                }
                report.largest.push(Size {
                    path: path.clone(),
                    bytes,
                });
                if bytes >= MIN_DUPLICATE {
                    sizes.entry(bytes).or_default().push((meta.ino(), path));
                }
            }
        }
    }
    report
        .largest
        .sort_unstable_by_key(|file| std::cmp::Reverse(file.bytes));
    report.largest.truncate(25);
    report.folders = folders
        .into_iter()
        .map(|(path, bytes)| Size { path, bytes })
        .collect();
    report
        .folders
        .sort_unstable_by_key(|folder| std::cmp::Reverse(folder.bytes));
    report.folders.truncate(40);
    let mut remaining = HASH_LIMIT;
    let mut hashes: HashMap<Vec<u8>, Vec<PathBuf>> = HashMap::new();
    let mut sizes: Vec<_> = sizes
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .collect();
    sizes.sort_unstable_by_key(|entry| entry.0);
    for (bytes, paths) in sizes {
        for (_, path) in paths {
            if bytes > remaining {
                report.duplicate_coverage_limited = true;
                continue;
            }
            remaining -= bytes;
            match digest(&path) {
                Ok(hash) => hashes.entry(hash).or_default().push(path),
                Err(_) => report.skipped += 1,
            }
        }
    }
    report.duplicates = hashes
        .into_values()
        .filter(|paths| paths.len() > 1)
        .collect();
    report.duplicates.sort_unstable();
    report.duplicates.truncate(50);
    Ok(report)
}

fn error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[tauri::command]
pub async fn scan_folder(app: AppHandle) -> Result<Option<Report>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().blocking_pick_folder() else {
            return Ok(None);
        };
        let path = folder
            .into_path()
            .map_err(error)?
            .canonicalize()
            .map_err(error)?;
        scan(path).map(Some).map_err(error)
    })
    .await
    .map_err(error)?
}

#[tauri::command]
pub async fn create_backup(
    app: AppHandle,
    folder: bool,
    es: bool,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file();
        let selection = if folder {
            dialog.blocking_pick_folder()
        } else {
            dialog.blocking_pick_file()
        };
        let Some(selection) = selection else {
            return Ok(None);
        };
        let source = selection
            .into_path()
            .map_err(error)?
            .canonicalize()
            .map_err(error)?;
        let parent = source.parent().ok_or("Select a file or subdirectory")?;
        let filename = source.file_name().ok_or("Select a file or subdirectory")?;
        let selection = app
            .dialog()
            .file()
            .set_file_name("personal-panel-backup.tar.gz")
            .blocking_save_file();
        let Some(selection) = selection else {
            return Ok(None);
        };
        let requested = selection.into_path().map_err(error)?;
        let parent_destination = requested
            .parent()
            .ok_or("Invalid destination")?
            .canonicalize()
            .map_err(error)?;
        if parent_destination.starts_with(&source) {
            return Err("Destination is inside the source folder".into());
        }
        let destination =
            parent_destination.join(requested.file_name().ok_or("Invalid destination")?);
        if destination.symlink_metadata().is_ok() {
            return Err("Destination already exists. Choose a new filename".into());
        }
        let prompt = if es {
            format!(
                "¿Crear copia comprimida?\nOrigen: {}\nDestino: {}",
                source.display(),
                destination.display()
            )
        } else {
            format!(
                "Create compressed backup?\nSource: {}\nDestination: {}",
                source.display(),
                destination.display()
            )
        };
        if !app
            .dialog()
            .message(prompt)
            .title("Personal Panel")
            .buttons(MessageDialogButtons::YesNo)
            .blocking_show()
        {
            return Ok(None);
        }
        let temporary = tempfile::NamedTempFile::new_in(&parent_destination).map_err(error)?;
        let result = Command::new("/usr/bin/tar")
            .args(["--create", "--gzip", "--one-file-system", "--file"])
            .arg(temporary.path())
            .arg("--directory")
            .arg(parent)
            .arg("--")
            .arg(filename)
            .env_remove("TAR_OPTIONS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .output()
            .map_err(error)?;
        if !result.status.success() {
            return Err(String::from_utf8_lossy(&result.stderr).trim().to_owned());
        }
        temporary.as_file().sync_all().map_err(error)?;
        temporary.persist_noclobber(&destination).map_err(error)?;
        Ok(Some(destination.to_string_lossy().into_owned()))
    })
    .await
    .map_err(error)?
}
