#![allow(dead_code)]

//! Seed data (ported from the Electron seed) plus the data model.
//!
//! Field names follow the JSON shape (`camelCase`), matching the
//! persistence format.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct Notebook {
    pub id: String,
    pub name: String,
    pub parentId: Option<String>,
    pub icon: String,
    pub createdAt: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub bookId: String,
    pub tags: Vec<String>,
    pub status: String,
    pub pinned: bool,
    pub createdAt: i64,
    pub updatedAt: i64,
    pub deletedAt: Option<i64>,
    #[serde(default)]
    pub isTemplate: bool,
    #[serde(default)]
    pub trashedFromBookId: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct ThemeAppearance {
    pub dark: String,
    pub light: String,
}

fn backup_enabled_default() -> bool { true }
fn backup_interval_default() -> u64 { 10 }
fn note_list_visible_default() -> bool { true }

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct Settings {
    pub themeId: String,
    pub lastThemeByAppearance: ThemeAppearance,
    pub editorMode: String,
    pub editorFont: String,
    pub editorFontSize: i64,
    pub editorLineHeight: f64,
    pub showLineNumbers: bool,
    pub lineWrapping: bool,
    pub showToolbar: bool,
    pub spellcheck: bool,
    pub defaultStatus: String,
    pub recentTemplates: Vec<String>,
    pub lastBookId: String,
    pub lastNoteId: String,
    pub collapsedBooks: std::collections::HashMap<String, bool>,
    pub sortOrder: String,
    pub sidebarVisible: bool,
    #[serde(default = "note_list_visible_default")]
    pub noteListVisible: bool,
    #[serde(default = "backup_enabled_default")]
    pub automaticBackups: bool,
    #[serde(default = "backup_interval_default")]
    pub backupIntervalMinutes: u64,
    #[serde(default)]
    pub workspaceId: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct PersistedData {
    pub notebooks: Vec<Notebook>,
    pub tags: Vec<Tag>,
    pub notes: Vec<Note>,
    #[serde(default, skip_serializing_if = "crate::attachments::Attachments::is_empty")]
    pub attachments: crate::attachments::Attachments,
    pub settings: Settings,
}

/// Update a workspace tag without changing the IDs stored on notes.
pub(crate) fn edit_tag(
    tags: &mut [Tag],
    id: &str,
    name: &str,
    color: &str,
) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("Tag name can’t be empty.");
    }
    if tags.iter().any(|tag| tag.id != id && tag.name.eq_ignore_ascii_case(name)) {
        return Err("A tag with that name already exists.");
    }
    let tag = tags.iter_mut()
        .find(|tag| tag.id == id)
        .ok_or("This tag no longer exists.")?;
    tag.name = name.to_string();
    if !color.is_empty() {
        tag.color = color.to_string();
    }
    Ok(())
}

/// Soft-delete live notes and return the IDs that changed.
pub fn move_notes_to_trash(
    data: &mut PersistedData,
    ids: impl IntoIterator<Item = String>,
    timestamp: i64,
) -> std::collections::HashSet<String> {
    let requested: std::collections::HashSet<_> = ids.into_iter().collect();
    let mut moved = std::collections::HashSet::new();
    for note in &mut data.notes {
        if note.deletedAt.is_none() && !note.isTemplate && requested.contains(&note.id) {
            note.deletedAt = Some(timestamp);
            note.trashedFromBookId = Some(note.bookId.clone());
            note.pinned = false;
            note.updatedAt = timestamp;
            moved.insert(note.id.clone());
        }
    }
    moved
}

/// Remove only requested notes that are already in Trash.
pub fn delete_trashed_notes(data: &mut PersistedData, requested: &std::collections::HashSet<String>) -> usize {
    let before = data.notes.len();
    data.notes.retain(|note| !(note.deletedAt.is_some() && !note.isTemplate && requested.contains(&note.id)));
    before - data.notes.len()
}

#[cfg(test)]
mod deletion_tests {
    use super::*;

    #[test]
    fn moving_a_note_to_trash_preserves_its_contents_and_restore_location() {
        let mut data = seed_data();
        let original = data.notes.iter_mut().find(|note| {
            note.deletedAt.is_none() && !note.isTemplate
        }).unwrap();
        original.pinned = true;
        let original = original.clone();
        assert_eq!(move_notes_to_trash(&mut data, [original.id.clone()], 42).len(), 1);
        let note = data.notes.iter().find(|note| note.id == original.id).unwrap();
        assert_eq!(note.deletedAt, Some(42));
        assert_eq!(note.trashedFromBookId.as_deref(), Some(original.bookId.as_str()));
        assert_eq!(note.body, original.body);
        assert!(!note.pinned);
        assert!(move_notes_to_trash(&mut data, [original.id], 43).is_empty());
    }

    #[test]
    fn permanent_deletion_only_removes_requested_trashed_notes() {
        let mut data = seed_data();
        let live = data.notes.iter().find(|n| !n.isTemplate && n.deletedAt.is_none()).unwrap().id.clone();
        let trashed = data.notes.iter().find(|n| n.deletedAt.is_some() && !n.isTemplate).unwrap().id.clone();
        let requested = [live.clone(), trashed.clone(), "missing".to_string()].into_iter().collect();
        assert_eq!(delete_trashed_notes(&mut data, &requested), 1);
        assert!(data.notes.iter().any(|n| n.id == live));
        assert!(!data.notes.iter().any(|n| n.id == trashed));
        assert_eq!(delete_trashed_notes(&mut data, &requested), 0);
    }
}

/// The first-run workspace, loaded from the embedded seed JSON.
pub fn seed_data() -> PersistedData {
    serde_json::from_str(include_str!("seed.json")).expect("seed.json should parse")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_a_tag_updates_name_and_color_without_detaching_it() {
        let mut data = seed_data();
        let tag = data.tags[0].clone();
        let note_tags = data.notes.iter().map(|note| note.tags.clone()).collect::<Vec<_>>();
        let duplicate = data.tags[1].name.to_ascii_uppercase();
        assert!(edit_tag(&mut data.tags, &tag.id, &duplicate, "#123456").is_err());
        assert_eq!(data.tags[0].color, tag.color);

        edit_tag(&mut data.tags, &tag.id, "Updated tag", "#123456").unwrap();
        assert_eq!(data.tags[0].id, tag.id);
        assert_eq!(data.tags[0].name, "Updated tag");
        assert_eq!(data.tags[0].color, "#123456");
        assert_eq!(
            data.notes.iter().map(|note| note.tags.clone()).collect::<Vec<_>>(),
            note_tags
        );
    }

    #[test]
    fn seed_data_parses() {
        let data = seed_data();
        assert_eq!(data.notebooks.len(), 7);
        assert_eq!(data.tags.len(), 7);
        assert_eq!(data.notes.len(), 8);
        assert!(data.notes.iter().any(|n| n.isTemplate));
        assert!(data
            .notes
            .iter()
            .any(|n| n.deletedAt.is_some() && n.trashedFromBookId.is_some()));
        assert!(data.settings.noteListVisible);
    }
}

pub(crate) fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
