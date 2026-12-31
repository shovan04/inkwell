#![allow(dead_code)]

//! Persistence: a single JSON workspace file (atomic write, backup on first save).

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::data::{self, PersistedData};

/// The data file path: `$INKWELL_USER_DATA` if set, otherwise a stable
/// location under the user's home (`~/Library/Application Support/Inkwell/data.json`).
pub fn data_path() -> PathBuf {
    if let Some(path) = env::var_os("INKWELL_USER_DATA") {
        return PathBuf::from(path);
    }
    default_data_path()
}

/// Default data path used when `INKWELL_USER_DATA` is not set.
fn default_data_path() -> PathBuf {
    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home).join("Library/Application Support/Inkwell/data.json");
    }
    PathBuf::from("data.json")
}

/// Ensure the parent directory of `path` exists (best effort).
fn ensure_parent_dir(path: &PathBuf) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
}

/// Backup path (next to the data file).
pub fn backup_path() -> PathBuf {
    let mut path = data_path();
    if path.file_name().is_some() {
        path.set_file_name("data.backup.json");
    }
    path
}

/// Versioned snapshots are kept separately from the live workspace.
pub fn backup_directory() -> PathBuf {
    data_path().parent().unwrap_or_else(|| std::path::Path::new(".")).join("Backups")
}

fn snapshot_time(path: &std::path::Path) -> Option<i64> {
    let name = path.file_name()?.to_str()?;
    name.strip_prefix("snapshot-")?.strip_suffix(".json")?.parse().ok()
}

pub fn latest_snapshot() -> Option<i64> {
    fs::read_dir(backup_directory()).ok()?.filter_map(|entry| {
        snapshot_time(&entry.ok()?.path())
    }).max()
}

/// Write a complete snapshot atomically, retaining recent and daily copies.
pub fn create_snapshot(data: &PersistedData, timestamp: i64) -> Result<(), String> {
    create_snapshot_in(data, timestamp, &backup_directory())
}

fn create_snapshot_in(data: &PersistedData, timestamp: i64, dir: &std::path::Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
    let write = |path: PathBuf| -> Result<(), String> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, &text).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    };
    write(dir.join(format!("snapshot-{timestamp}.json")))?;
    let day = timestamp.div_euclid(86_400_000);
    let daily = dir.join(format!("daily-{day}.json"));
    if !daily.exists() { write(daily)?; }
    let mut snapshots = Vec::new();
    let mut days = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        if let Some(time) = snapshot_time(&path) { snapshots.push((time, path)); }
        else if let Some(day) = path.file_name().and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("daily-")).and_then(|n| n.strip_suffix(".json"))
            .and_then(|n| n.parse::<i64>().ok()) { days.push((day, path)); }
    }
    snapshots.sort_by_key(|v| std::cmp::Reverse(v.0));
    days.sort_by_key(|v| std::cmp::Reverse(v.0));
    for (_, path) in snapshots.into_iter().skip(24).chain(days.into_iter().skip(7)) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

/// Load the persisted workspace, falling back to the seed data.
pub fn load() -> PersistedData {
    load_from(data_path())
}

fn load_from(path: PathBuf) -> PersistedData {
    if !path.exists() {
        return data::seed_data();
    }
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<PersistedData>(&text) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Inkwell: failed to parse {}: {}", path.display(), e);
                data::seed_data()
            }
        },
        Err(e) => {
            eprintln!("Inkwell: failed to read {}: {}", path.display(), e);
            data::seed_data()
        }
    }
}

/// Atomically write `data` to the data path.
pub fn save(data: &PersistedData) {
    save_to(data, data_path());
}

fn save_to(data: &PersistedData, path: PathBuf) {
    let mut backup = path.clone();
    backup.set_file_name("data.backup.json");
    // Keep a backup of the current data on the first save only.
    if !backup.exists() {
        if let Ok(text) = serde_json::to_string_pretty(data) {
            ensure_parent_dir(&backup);
            let _ = fs::write(&backup, text);
        }
    }
    ensure_parent_dir(&path);
    let text = match serde_json::to_string_pretty(data) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Inkwell: failed to serialize workspace: {}", e);
            return;
        }
    };
    let tmp = path.with_extension("json.tmp");
    if let Err(e) = fs::write(&tmp, &text) {
        eprintln!("Inkwell: failed to write {}: {}", tmp.display(), e);
        return;
    }
    if let Err(e) = fs::rename(&tmp, &path) {
        eprintln!("Inkwell: failed to rename {} to {}: {}", tmp.display(), path.display(), e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::seed_data;

    #[test]
    fn snapshots_keep_recent_and_daily_copies() {
        let dir = env::temp_dir().join(format!("inkwell-snapshot-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let data = seed_data();
        for day in 0..9 {
            for minute in 0..4 {
                create_snapshot_in(&data, day * 86_400_000 + minute * 60_000, &dir).unwrap();
            }
        }
        let files: Vec<_> = fs::read_dir(&dir).unwrap().flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(files.iter().filter(|n| n.starts_with("snapshot-")).count(), 24);
        assert_eq!(files.iter().filter(|n| n.starts_with("daily-")).count(), 7);
        let snapshot = fs::read_to_string(dir.join("snapshot-691380000.json")).unwrap();
        let restored: PersistedData = serde_json::from_str(&snapshot).unwrap();
        assert_eq!(restored.notes.len(), data.notes.len());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let data = seed_data();
        let dir = env::temp_dir().join(format!("inkwell-persistence-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");
        save_to(&data, path.clone());
        let loaded = load_from(path);
        assert_eq!(loaded.notebooks.len(), data.notebooks.len());
        assert_eq!(loaded.notes.len(), data.notes.len());
        assert_eq!(loaded.tags.len(), data.tags.len());
        let _ = fs::remove_dir_all(dir);
    }
}
