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

/// Load the persisted workspace, falling back to the seed data.
pub fn load() -> PersistedData {
    let path = data_path();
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
    let path = data_path();
    let backup = backup_path();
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
    fn save_and_load_roundtrip() {
        let data = seed_data();
        save(&data);
        let loaded = load();
        assert_eq!(loaded.notebooks.len(), data.notebooks.len());
        assert_eq!(loaded.notes.len(), data.notes.len());
        assert_eq!(loaded.tags.len(), data.tags.len());
        // Clean up the files created in the working directory.
        let _ = fs::remove_file(data_path());
        let _ = fs::remove_file(backup_path());
    }
}
