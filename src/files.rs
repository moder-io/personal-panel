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
    file_count: usize,
    total_bytes: u64,
    duplicate_groups: usize,
    duplicate_bytes: u64,
    duplicate_group_bytes: Vec<u64>,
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

fn digest(path: &Path, device: u64, inode: u64, size: u64) -> io::Result<Vec<u8>> {
    let descriptor = nix::fcntl::open(
        path,
        nix::fcntl::OFlag::O_RDONLY
            | nix::fcntl::OFlag::O_NOFOLLOW
            | nix::fcntl::OFlag::O_NONBLOCK
            | nix::fcntl::OFlag::O_CLOEXEC,
        nix::sys::stat::Mode::empty(),
    )?;
    let file = fs::File::from(descriptor);
    let meta = file.metadata()?;
    if !meta.is_file() || meta.dev() != device || meta.ino() != inode || meta.len() != size {
        return Err(io::Error::other("File changed during scan"));
    }
    let mut sha = Sha256::new();
    let mut reader = file.take(size);
    let bytes = io::copy(&mut reader, &mut sha)?;
    if bytes != size || reader.into_inner().metadata()?.len() != size {
        return Err(io::Error::other("File size changed during scan"));
    }
    Ok(sha.finalize().to_vec())
}

fn scan(root: PathBuf) -> io::Result<Report> {
    let device = fs::metadata(&root)?.dev();
    let mut pending = vec![root.clone()];
    let mut report = Report {
        root: root.clone(),
        scanned: 0,
        file_count: 0,
        total_bytes: 0,
        duplicate_groups: 0,
        duplicate_bytes: 0,
        duplicate_group_bytes: Vec::new(),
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
            // JSON cannot represent non-UTF-8 paths. Keep the rest of the report usable.
            if path.to_str().is_none() {
                report.skipped += 1;
                continue;
            }
            if meta.is_dir() {
                pending.push(path);
            } else if meta.is_file() && seen_inodes.insert(meta.ino()) {
                let bytes = meta.size();
                report.file_count += 1;
                report.total_bytes = report.total_bytes.saturating_add(bytes);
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
    let mut groups = Vec::new();
    let mut sizes: Vec<_> = sizes
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .collect();
    sizes.sort_unstable_by_key(|entry| entry.0);
    for (bytes, mut paths) in sizes {
        if remaining / bytes < 2 {
            report.duplicate_coverage_limited = true;
            break;
        }
        paths.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        let mut hashes: HashMap<Vec<u8>, Vec<PathBuf>> = HashMap::new();
        for (inode, path) in paths {
            if bytes > remaining {
                report.duplicate_coverage_limited = true;
                break;
            }
            remaining -= bytes;
            match digest(&path, device, inode, bytes) {
                Ok(hash) => hashes.entry(hash).or_default().push(path),
                Err(_) => report.skipped += 1,
            }
        }
        for matches in hashes.into_values().filter(|paths| paths.len() > 1) {
            let extra = bytes * (matches.len() as u64 - 1);
            report.duplicate_bytes += extra;
            groups.push((std::cmp::Reverse(extra), matches));
        }
    }
    groups.sort_unstable();
    report.duplicate_groups = groups.len();
    for (std::cmp::Reverse(extra), paths) in groups.into_iter().take(50) {
        report.duplicate_group_bytes.push(extra);
        report.duplicates.push(paths);
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{ffi::OsStrExt, fs::symlink};

    #[test]
    fn counts_distinct_files_and_ranks_extra_copies() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (name, value) in [("a", 1), ("b", 1), ("c", 2), ("d", 2), ("e", 2), ("f", 3)] {
            fs::write(root.join(name), vec![value; MIN_DUPLICATE as usize]).unwrap();
        }
        fs::hard_link(root.join("f"), root.join("alias")).unwrap();
        symlink(root.join("a"), root.join("link")).unwrap();
        fs::write(root.join(std::ffi::OsStr::from_bytes(b"\xff")), b"x").unwrap();
        let report = scan(root.into()).unwrap();
        assert_eq!(report.file_count, 6);
        assert_eq!(report.total_bytes, 6 * MIN_DUPLICATE);
        assert_eq!(report.skipped, 2);
        assert_eq!(report.duplicate_bytes, 3 * MIN_DUPLICATE);
        assert_eq!(
            report.duplicate_group_bytes,
            [2 * MIN_DUPLICATE, MIN_DUPLICATE]
        );
        assert_eq!(
            report.duplicates[0],
            ["c", "d", "e"].map(|name| root.join(name))
        );
        serde_json::to_string(&report).unwrap();
    }

    #[test]
    fn reports_all_groups_even_when_only_fifty_are_shown() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..51 {
            for suffix in ["a", "b"] {
                fs::write(
                    dir.path().join(format!("{i}{suffix}")),
                    vec![i; MIN_DUPLICATE as usize],
                )
                .unwrap();
            }
        }
        let report = scan(dir.path().into()).unwrap();
        assert_eq!(report.duplicate_groups, 51);
        assert_eq!(report.duplicates.len(), 50);
        assert_eq!(report.duplicate_bytes, 51 * MIN_DUPLICATE);
        assert!(!report.duplicate_coverage_limited);
    }

    #[test]
    fn skips_changed_files_and_oversized_pairs() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a", "b"] {
            let path = dir.path().join(name);
            let file = fs::File::create(&path).unwrap();
            let meta = file.metadata().unwrap();
            file.set_len(HASH_LIMIT).unwrap();
            assert!(digest(&path, meta.dev(), meta.ino(), meta.len()).is_err());
        }
        let report = scan(dir.path().into()).unwrap();
        assert!(report.duplicate_coverage_limited);
        assert!(report.duplicates.is_empty());
    }
}
