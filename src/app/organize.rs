use super::*;

impl InkwellShell {
    pub(super) fn books_flat(&self) -> Vec<(usize, &data::Notebook)> {
        let depths = notebook_depths(&self.data);
        self.data
            .notebooks
            .iter()
            .map(|nb| (depths.get(&nb.id).copied().unwrap_or(0), nb))
            .collect()
    }

    pub(super) fn new_book_id(&self) -> String {
        let base = format!("book-{}", now_ms());
        let mut id = base.clone();
        let mut n = 1;
        while self.data.notebooks.iter().any(|b| b.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    pub(super) fn new_tag_id(&self) -> String {
        let base = format!("tag-{}", now_ms());
        let mut id = base.clone();
        let mut n = 1;
        while self.data.tags.iter().any(|t| t.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    pub(super) fn create_notebook(
        &mut self,
        name: &str,
        parent_id: Option<String>,
        icon: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let clean = name.trim();
        if clean.is_empty() {
            return None;
        }
        let valid_parent = parent_id.filter(|p| self.data.notebooks.iter().any(|b| &b.id == p));
        let id = self.new_book_id();
        let ts = now_ms();
        self.data.notebooks.push(data::Notebook {
            id: id.clone(),
            name: clean.to_string(),
            parentId: valid_parent.clone(),
            icon: if icon.is_empty() { "notebook".into() } else { icon.to_string() },
            createdAt: ts,
        });
        self.data.settings.lastBookId = id.clone();
        if let Some(parent) = &valid_parent {
            self.data.settings.collapsedBooks.insert(parent.clone(), false);
        }
        self.view = View::Notebook(id.clone());
        self.search.clear();
        self.search_global = true;
        self.select_note(None, window, cx);
        self.persist();
        Some(id)
    }

    pub(super) fn rename_notebook(&mut self, id: &str, name: &str, icon: &str) -> bool {
        let Some(nb) = self.data.notebooks.iter_mut().find(|b| &b.id == id) else {
            return false;
        };
        let clean = name.trim();
        if !clean.is_empty() {
            nb.name = clean.to_string();
        }
        if !icon.is_empty() {
            nb.icon = icon.to_string();
        }
        self.persist();
        true
    }

    pub(super) fn delete_notebook(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == id).cloned() else {
            return false;
        };
        let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
        let remaining: Vec<&data::Notebook> = self
            .data
            .notebooks
            .iter()
            .filter(|b| !ids.contains(&b.id))
            .collect();
        let fallback: Option<String> = nb
            .parentId
            .as_deref()
            .filter(|p| remaining.iter().any(|b| b.id == *p))
            .map(|p| p.to_string())
            .or_else(|| remaining.iter().find(|b| b.parentId.is_none()).map(|b| b.id.clone()))
            .or_else(|| remaining.first().map(|b| b.id.clone()));
        let Some(fallback) = fallback else {
            self.push_toast("At least one notebook is required", ToastKind::Error, cx);
            return false;
        };
        let fallback_name = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == fallback)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "notebook".into());
        let moved_notes = self
            .data
            .notes
            .iter()
            .filter(|n| !n.isTemplate && ids.contains(&n.bookId))
            .count();
        let mut collapsed = self.data.settings.collapsedBooks.clone();
        for del in &ids {
            collapsed.remove(del);
        }
        for note in &mut self.data.notes {
            if ids.contains(&note.bookId) && !note.isTemplate {
                note.bookId = fallback.clone();
            }
            if let Some(previous) = &note.trashedFromBookId
                && ids.contains(previous)
            {
                note.trashedFromBookId = Some(fallback.clone());
            }
        }
        self.data.notebooks.retain(|b| !ids.contains(&b.id));
        self.data.settings.collapsedBooks = collapsed;
        self.data.settings.lastBookId = fallback.clone();
        if matches!(&self.view, View::Notebook(v) if ids.contains(v)) {
            self.view = View::Notebook(fallback.clone());
        }
        self.search.clear();
        self.persist();
        self.reconcile_selection(window, cx);
        self.push_toast(
            format!(
                "Deleted notebook “{}” · {} moved to {fallback_name}",
                nb.name,
                if moved_notes == 1 {
                    "1 note".to_string()
                } else {
                    format!("{moved_notes} notes")
                },
            ),
            ToastKind::Info,
            cx,
        );
        true
    }

    pub(super) fn create_tag(&mut self, name: &str, color: &str) -> Option<String> {
        let clean = clean_tag_name(name);
        if clean.is_empty() {
            return None;
        }
        if self
            .data
            .tags
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&clean))
        {
            return None;
        }
        let id = self.new_tag_id();
        let color = if color.is_empty() {
            TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string()
        } else {
            color.to_string()
        };
        self.data.tags.push(data::Tag {
            id: id.clone(),
            name: clean,
            color,
        });
        self.persist();
        Some(id)
    }

    pub(super) fn add_tag_to_note(&mut self, note_id: &str, name_or_id: &str) -> Option<String> {
        let cleaned = name_or_id.trim().trim_start_matches('#');
        if cleaned.is_empty() {
            return None;
        }
        let existing = self
            .data
            .tags
            .iter()
            .find(|t| t.id == cleaned || t.name.eq_ignore_ascii_case(cleaned))
            .map(|t| t.id.clone());
        let tag_id = match existing {
            Some(id) => id,
            None => {
                let id = self.new_tag_id();
                let color = TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string();
                self.data.tags.push(data::Tag {
                    id: id.clone(),
                    name: cleaned.to_string(),
                    color,
                });
                id
            }
        };
        let mut changed = false;
        if let Some(note) = self
            .data
            .notes
            .iter_mut()
            .find(|n| n.id == note_id && n.deletedAt.is_none())
            && !note.tags.contains(&tag_id)
        {
            note.tags.push(tag_id.clone());
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
        }
        Some(tag_id)
    }

    pub(super) fn remove_tag_from_note(
        &mut self,
        note_id: &str,
        tag_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut changed = false;
        if let Some(note) = self
            .data
            .notes
            .iter_mut()
            .find(|n| &n.id == note_id && n.tags.iter().any(|t| t == tag_id))
        {
            note.tags.retain(|t| t != tag_id);
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
            self.reconcile_selection(window, cx);
        }
    }

    pub(super) fn rename_tag(&mut self, id: &str, name: &str) -> bool {
        let clean = clean_tag_name(name);
        if clean.is_empty() {
            return false;
        }
        if self
            .data
            .tags
            .iter()
            .any(|t| t.id != id && t.name.eq_ignore_ascii_case(&clean))
        {
            return false;
        }
        if let Some(tag) = self.data.tags.iter_mut().find(|t| &t.id == id) {
            tag.name = clean;
            self.persist();
            true
        } else {
            false
        }
    }

    pub(super) fn set_tag_color(&mut self, id: &str, color: &str, cx: &mut Context<Self>) {
        eprintln!("INK_TAG set-color id={id} color={color}");
        if let Some(tag) = self.data.tags.iter_mut().find(|t| &t.id == id) {
            tag.color = color.to_string();
            self.persist();
            cx.notify();
        }
    }

    pub(super) fn delete_tag(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tag) = self.data.tags.iter().find(|t| &t.id == id).cloned() else {
            return;
        };
        self.data.tags.retain(|t| &t.id != id);
        for note in &mut self.data.notes {
            if note.tags.iter().any(|t| t == id) {
                note.tags.retain(|t| t != id);
            }
        }
        if matches!(&self.view, View::Tag(v) if v == id) {
            self.view = View::All;
            self.search.clear();
            self.search_global = true;
        }
        self.persist();
        self.reconcile_selection(window, cx);
        self.push_toast(format!("Tag “{}” deleted", tag.name), ToastKind::Info, cx);
    }

    pub(super) fn move_notes_to_book(
        &mut self,
        ids: Vec<String>,
        book_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids
            .into_iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| &n.id == id && n.deletedAt.is_none() && !n.isTemplate)
            })
            .collect();
        if id_set.is_empty() {
            return;
        }
        let ts = now_ms();
        for note in &mut self.data.notes {
            if id_set.contains(&note.id) {
                note.bookId = book_id.to_string();
                note.updatedAt = ts;
            }
        }
        self.data.settings.lastBookId = book_id.to_string();
        self.persist();
        self.reconcile_selection(window, cx);
        let name = self
            .data
            .notebooks
            .iter()
            .find(|b| &b.id == book_id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "notebook".into());
        self.push_toast(
            if id_set.len() == 1 {
                format!("Moved to {name}")
            } else {
                format!("Moved {} notes to {name}", id_set.len())
            },
            ToastKind::Success,
            cx,
        );
    }
}
