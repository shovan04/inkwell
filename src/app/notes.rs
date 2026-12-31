use super::*;

impl InkwellShell {
    pub(super) fn selected_note(&self) -> Option<&Note> {
        let id = self.selected_note_id.as_ref()?;
        self.data.notes.iter().find(|n| n.id == *id)
    }

    pub(super) fn selected_note_mut(&mut self) -> Option<&mut Note> {
        let id = self.selected_note_id.clone()?;
        self.data.notes.iter_mut().find(|n| n.id == id)
    }

    // ---- editor sync ----

    pub(super) fn on_title_changed(&mut self, editor: Entity<TextEditor>, cx: &mut Context<Self>) {
        let content = editor.read(cx).content().to_string();
        let mut changed = false;
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
            && note.title != content
        {
            note.title = content;
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
        }
        cx.notify();
    }

    pub(super) fn on_body_changed(&mut self, editor: Entity<TextEditor>, cx: &mut Context<Self>) {
        let content = editor.read(cx).content().to_string();
        let (line, col, selected) = editor.read(cx).cursor_info();
        let caret_key = (line, col, selected, content.len());
        if caret_key != self.last_caret_key {
            self.last_caret_key = caret_key;
            self.caret_scroll_pending = true;
        }
        let mut changed = false;
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
            && note.body != content
        {
            note.body = content;
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.preview_cache = None;
            self.persist();
        }
        cx.notify();
    }

    pub(super) fn refresh_editor_configs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = self.current_theme();
        let read_only = self
            .selected_note()
            .map(|n| n.deletedAt.is_some())
            .unwrap_or(false);
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let mut body_config = EditorConfig::body(theme.clone(), &self.data.settings);
        body_config.read_only = read_only;
        self.body_editor.update(cx, |ed, cx| {
            ed.set_config(body_config, cx);
        });
        let mut title_config = EditorConfig::title(theme, Some(body_focus));
        title_config.read_only = read_only;
        self.title_editor.update(cx, |ed, cx| {
            ed.set_config(title_config, cx);
        });
        let _ = window;
    }

    pub(super) fn select_note(
        &mut self,
        id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.selected_note_id.clone();
        if let (Some(old_id), Some(new_id)) = (old.clone(), id.clone())
            && old_id != new_id
            && self.data.notes.iter().any(|n| n.id == old_id)
            && self.data.notes.iter().any(|n| n.id == new_id)
        {
            self.history_past.push(old_id);
            if self.history_past.len() > 50 {
                self.history_past.remove(0);
            }
            self.history_future.clear();
        }
        self.selected_ids = id.iter().cloned().collect();
        self.load_note(id, window, cx);
    }

    pub(super) fn select_all_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.visible_notes().iter().map(|n| n.id.clone()).collect();
        if ids.is_empty() {
            return;
        }
        let keep = self
            .selected_note_id
            .clone()
            .filter(|id| ids.iter().any(|x| x == id))
            .unwrap_or_else(|| ids[0].clone());
        let already = self.selected_note_id.as_deref() == Some(keep.as_str());
        self.selected_ids = ids;
        self.selected_note_id = Some(keep.clone());
        if already {
            self.persist();
            cx.notify();
        } else {
            self.load_note(Some(keep), window, cx);
        }
    }

    pub(super) fn navigate_history(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let id = if forward {
            self.history_future.pop()
        } else {
            self.history_past.pop()
        };
        let Some(id) = id else {
            return;
        };
        if let Some(current) = self.selected_note_id.clone() {
            if forward {
                self.history_past.push(current);
            } else {
                self.history_future.push(current);
            }
        }
        let Some(note) = self.data.notes.iter().find(|n| n.id == id).cloned() else {
            return;
        };
        self.view = if note.isTemplate {
            View::Templates
        } else if note.deletedAt.is_some() {
            View::Trash
        } else {
            View::Notebook(note.bookId.clone())
        };
        self.search.clear();
        self.search_global = matches!(self.view, View::All);
        self.load_note(Some(id), window, cx);
    }

    /// Load a note into the editor without changing the multi-selection.
    pub(super) fn load_note(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_note_id = id.clone();
        let theme = self.current_theme();
        let (title, body, read_only) = match id
            .as_ref()
            .and_then(|nid| self.data.notes.iter().find(|n| &n.id == nid))
        {
            Some(note) => (
                note.title.clone(),
                note.body.clone(),
                note.deletedAt.is_some(),
            ),
            None => (String::new(), String::new(), true),
        };
        if let Some(nid) = &id
            && self
                .data
                .notes
                .iter()
                .any(|n| &n.id == nid && !n.isTemplate)
        {
            self.data.settings.lastNoteId = nid.clone();
        }
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let mut body_config = EditorConfig::body(theme.clone(), &self.data.settings);
        body_config.read_only = read_only;
        self.body_editor.update(cx, |ed, cx| {
            ed.set_config(body_config, cx);
            ed.set_content(&body, window, cx);
        });
        let mut title_config = EditorConfig::title(theme, Some(body_focus.clone()));
        title_config.read_only = read_only;
        self.title_editor.update(cx, |ed, cx| {
            ed.set_config(title_config, cx);
            ed.set_content(&title, window, cx);
        });
        self.preview_cache = None;
        self.persist();
        if id.is_some() && !read_only && self.editor_mode != EditorMode::Preview {
            window.focus(&body_focus, cx);
        } else {
            window.focus(&self.root_focus, cx);
        }
        cx.notify();
    }

    pub(super) fn select_note_click(
        &mut self,
        id: &str,
        additive: bool,
        range: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if additive {
            let id_owned = id.to_string();
            let has = self.selected_ids.contains(&id_owned);
            let mut ids: Vec<String> = if has {
                self.selected_ids
                    .iter()
                    .filter(|x| x.as_str() != id)
                    .cloned()
                    .collect()
            } else {
                let mut v = self.selected_ids.clone();
                v.push(id_owned.clone());
                v
            };
            if ids.is_empty() {
                ids = vec![id_owned.clone()];
            }
            let focus_id = if has {
                if self.selected_note_id.as_deref() == Some(id) {
                    ids.last().cloned()
                } else {
                    self.selected_note_id.clone()
                }
            } else {
                Some(id_owned)
            };
            self.selected_ids = ids;
            if let Some(fid) = focus_id {
                if self.selected_note_id.as_deref() != Some(fid.as_str()) {
                    self.load_note(Some(fid), window, cx);
                } else {
                    self.persist();
                    cx.notify();
                }
            } else {
                cx.notify();
            }
            return;
        }
        if range {
            let list: Vec<String> = self
                .visible_notes()
                .iter()
                .map(|n| n.id.clone())
                .collect();
            let anchor = self.selected_note_id.clone().unwrap_or_else(|| id.to_string());
            let a = list.iter().position(|x| x == &anchor);
            let b = list.iter().position(|x| x == id);
            if let (Some(a), Some(b)) = (a, b) {
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                self.selected_ids = list[lo..=hi].to_vec();
                if self.selected_note_id.as_deref() != Some(id) {
                    self.load_note(Some(id.to_string()), window, cx);
                } else {
                    self.persist();
                    cx.notify();
                }
            } else {
                self.select_note(Some(id.to_string()), window, cx);
            }
            return;
        }
        self.select_note(Some(id.to_string()), window, cx);
    }

    pub(super) fn clear_multi_selection(&mut self, cx: &mut Context<Self>) {
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    pub(super) fn open_note(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.data.notes.iter().find(|n| n.id == id).cloned() else {
            return;
        };
        if note.isTemplate {
            self.view = View::Templates;
        } else if note.deletedAt.is_some() {
            if !matches!(self.view, View::Trash) {
                self.view = View::Trash;
            }
        } else if matches!(self.view, View::Templates | View::Trash) {
            self.view = View::Notebook(note.bookId.clone());
        }
        self.select_note(Some(id.to_string()), window, cx);
    }

    pub(super) fn open_note_link(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_note(id, window, cx);
    }

    pub(super) fn reconcile_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.visible_notes();
        let still_visible = self
            .selected_note_id
            .as_ref()
            .map(|id| list.iter().any(|n| &n.id == id))
            .unwrap_or(false);
        if still_visible {
            let valid: HashSet<&str> = list.iter().map(|n| n.id.as_str()).collect();
            let pruned: Vec<String> = self
                .selected_ids
                .iter()
                .filter(|id| valid.contains(id.as_str()))
                .cloned()
                .collect();
            if pruned.len() != self.selected_ids.len() {
                self.selected_ids = if pruned.is_empty() {
                    self.selected_note_id.iter().cloned().collect()
                } else {
                    pruned
                };
                cx.notify();
            }
            return;
        }
        let next = list.first().map(|n| n.id.clone());
        self.selected_ids = next.iter().cloned().collect();
        self.load_note(next, window, cx);
    }

    // ---- note actions ----

    pub(super) fn create_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let last_book = self.data.settings.lastBookId.clone();
        let valid_book = |book: &str| -> Option<String> {
            self.data.notebooks.iter().any(|b| &b.id == book).then(|| book.to_string())
        };
        let selected_book = self
            .selected_note()
            .filter(|note| note.deletedAt.is_none() && !note.isTemplate)
            .map(|note| note.bookId.clone());
        let book_id = match self.view.clone() {
            View::Notebook(id) if valid_book(&id).is_some() => id,
            _ => {
                let candidate = selected_book
                    .filter(|book| valid_book(book).is_some())
                    .or_else(|| valid_book(&last_book))
                    .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()));
                candidate.unwrap_or_default()
            }
        };
        let note = Note {
            id: id.clone(),
            title: String::new(),
            body: String::new(),
            bookId: book_id.clone(),
            tags: Vec::new(),
            status: self.data.settings.defaultStatus.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.data.settings.lastBookId = book_id.clone();
        let next_view = if matches!(self.view, View::Templates | View::Trash) {
            View::All
        } else if matches!(self.view, View::Tag(_) | View::Status(_) | View::Pinned)
            || !self.search.is_empty()
        {
            View::Notebook(book_id.clone())
        } else {
            self.view.clone()
        };
        self.view = next_view;
        self.search.clear();
        self.search_global = true;
        self.select_note(Some(id), window, cx);
        let title_focus = self.title_editor.read(cx).focus_handle_ref().clone();
        window.focus(&title_focus, cx);
        cx.notify();
    }

    pub(super) fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        let new_pinned = if let Some(note) = self.selected_note_mut() {
            if note.deletedAt.is_none() {
                note.pinned = !note.pinned;
                note.updatedAt = now_ms();
                Some(note.pinned)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(pinned) = new_pinned {
            self.persist();
            cx.notify();
            self.push_toast(
                if pinned { "Pinned to top" } else { "Unpinned note" }.to_string(),
                ToastKind::Info,
                cx,
            );
        }
    }

    pub(super) fn duplicate_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self.selected_note().cloned() else {
            return;
        };
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let title = if src.title.trim().is_empty() {
            String::new()
        } else {
            format!("{} copy", src.title.trim())
        };
        let copy = Note {
            id: id.clone(),
            title,
            body: src.body.clone(),
            bookId: src.bookId.clone(),
            tags: src.tags.clone(),
            status: src.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        let pos = self
            .data
            .notes
            .iter()
            .position(|n| n.id == src.id)
            .map(|i| i + 1)
            .unwrap_or(0);
        self.data.notes.insert(pos.min(self.data.notes.len()), copy);
        self.persist();
        self.select_note(Some(id), window, cx);
        self.push_toast("Note duplicated", ToastKind::Success, cx);
    }

    pub(super) fn trash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = if self.selected_ids.is_empty() {
            self.selected_note_id.iter().cloned().collect()
        } else {
            self.selected_ids.clone()
        };
        self.trash_notes(ids, window, cx);
    }

    pub(super) fn trash_notes(&mut self, ids: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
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
        let visible_before: Vec<String> = self
            .visible_notes()
            .iter()
            .map(|n| n.id.clone())
            .collect();
        let ts = now_ms();
        for note in &mut self.data.notes {
            if id_set.contains(&note.id) {
                note.deletedAt = Some(ts);
                note.trashedFromBookId = Some(note.bookId.clone());
                note.pinned = false;
                note.updatedAt = ts;
            }
        }
        let mut next_selected = self.selected_note_id.clone();
        let mut next_ids: Vec<String> = self
            .selected_ids
            .iter()
            .filter(|id| !id_set.contains(*id))
            .cloned()
            .collect();
        let mut selection_changed = false;
        if let Some(sel) = &self.selected_note_id
            && id_set.contains(sel)
        {
            selection_changed = true;
            let idx = visible_before.iter().position(|x| x == sel).unwrap_or(0);
            let candidates: Vec<String> = visible_before
                .into_iter()
                .filter(|x| !id_set.contains(x))
                .collect();
            let pick = if candidates.is_empty() {
                None
            } else {
                Some(candidates[idx.min(candidates.len() - 1)].clone())
            };
            next_selected = pick;
            next_ids = next_selected.iter().cloned().collect();
        }
        self.persist();
        if selection_changed {
            self.select_note(next_selected, window, cx);
        } else {
            if next_ids.is_empty() {
                next_ids = self.selected_note_id.iter().cloned().collect();
            }
            self.selected_ids = next_ids;
                cx.notify();
        }
        let count = id_set.len();
        let undo_ids: Vec<String> = id_set.iter().cloned().collect();
        self.push_toast_action(
            if count == 1 {
                "Moved note to Trash".to_string()
            } else {
                format!("Moved {count} notes to Trash")
            },
            ToastKind::Success,
            "Undo",
            ToastAction::UndoTrash { ids: undo_ids, ts },
            cx,
        );
    }

    pub(super) fn restore_note(
        &mut self,
        id: &str,
        book_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore_notes(vec![id.to_string()], book_id, window, cx);
    }

    pub(super) fn restore_notes(
        &mut self,
        ids: Vec<String>,
        book_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids
            .into_iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| &n.id == id && n.deletedAt.is_some())
            })
            .collect();
        if id_set.is_empty() {
            return;
        }
        let valid_books: HashSet<String> =
            self.data.notebooks.iter().map(|b| b.id.clone()).collect();
        let ts = now_ms();
        let mut restored_current = false;
        let current_id = self.selected_note_id.clone();
        for note in &mut self.data.notes {
            if !id_set.contains(&note.id) || note.deletedAt.is_none() {
                continue;
            }
            let fallback = note
                .trashedFromBookId
                .clone()
                .filter(|b| valid_books.contains(b))
                .or_else(|| valid_books.contains(&note.bookId).then(|| note.bookId.clone()))
                .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()));
            note.deletedAt = None;
            note.trashedFromBookId = None;
            if let Some(book) = book_id
                .clone()
                .filter(|b| valid_books.contains(b))
                .or(fallback)
            {
                note.bookId = book;
            }
            note.updatedAt = ts;
            if current_id.as_deref() == Some(note.id.as_str()) {
                restored_current = true;
            }
        }
        self.persist();
        if restored_current {
            let id = self.selected_note_id.clone();
            self.select_note(id, window, cx);
        } else {
            self.selected_ids = self
                .selected_ids
                .iter()
                .filter(|id| !id_set.contains(*id))
                .cloned()
                .collect();
            if self.selected_ids.is_empty() {
                self.selected_ids = self.selected_note_id.iter().cloned().collect();
            }
            cx.notify();
        }
        self.push_toast(
            if id_set.len() == 1 {
                "Note restored".to_string()
            } else {
                format!("{} notes restored", id_set.len())
            },
            ToastKind::Success,
            cx,
        );
    }

    pub(super) fn delete_forever(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_notes_forever(vec![id.to_string()], window, cx);
    }

    pub(super) fn delete_notes_forever(
        &mut self,
        ids: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Permanent deletion only applies to notes already in Trash.
        let requested: HashSet<String> = ids.into_iter().collect();
        let id_set: HashSet<String> = self.data.notes.iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate && requested.contains(&n.id))
            .map(|n| n.id.clone()).collect();
        let count = data::delete_trashed_notes(&mut self.data, &id_set);
        if count == 0 { return; }
        self.persist();
        let selected_removed = self
            .selected_note_id
            .as_ref()
            .map(|id| id_set.contains(id))
            .unwrap_or(false);
        if selected_removed {
            self.selected_note_id = None;
            self.selected_ids.clear();
            let next = self.visible_notes().first().map(|n| n.id.clone());
            self.select_note(next, window, cx);
        } else {
            self.selected_ids = self
                .selected_ids
                .iter()
                .filter(|id| !id_set.contains(*id))
                .cloned()
                .collect();
            if self.selected_ids.is_empty() {
                self.selected_ids = self.selected_note_id.iter().cloned().collect();
            }
            cx.notify();
        }
        self.push_toast(
            if count == 1 {
                "Note deleted permanently".to_string()
            } else {
                format!("{count} notes deleted permanently")
            },
            ToastKind::Info,
            cx,
        );
    }

    pub(super) fn empty_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .map(|n| n.id.clone())
            .collect();
        if ids.is_empty() { return; }
        self.delete_notes_forever(ids, window, cx);
    }

    pub(super) fn toggle_task(&mut self, task_index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.selected_note() else {
            return;
        };
        if note.deletedAt.is_some() {
            return;
        }
        let Some(new_body) = preview::toggle_task_at(&note.body, task_index) else {
            return;
        };
        let id = note.id.clone();
        if let Some(n) = self.data.notes.iter_mut().find(|n| n.id == id) {
            n.body = new_body.clone();
            n.updatedAt = now_ms();
        }
        self.body_editor.update(cx, |ed, cx| {
            ed.set_content(&new_body, window, cx);
        });
        self.preview_cache = None;
        self.persist();
        cx.notify();
    }

    pub(super) fn set_status(&mut self, status: &str, cx: &mut Context<Self>) {
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
        {
            note.status = status.to_string();
            note.updatedAt = now_ms();
            self.persist();
            cx.notify();
        }
    }

    pub(super) fn cycle_status(&mut self, cx: &mut Context<Self>) {
        let current = self
            .selected_note()
            .map(|n| n.status.clone())
            .unwrap_or_else(|| "none".into());
        let next = match current.as_str() {
            "active" => "onHold",
            "onHold" => "completed",
            "completed" => "dropped",
            "dropped" => "none",
            _ => "active",
        };
        self.set_status(next, cx);
    }

    pub(super) fn set_editor_mode(&mut self, mode: EditorMode, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_mode = mode;
        self.data.settings.editorMode = mode.as_str().to_string();
        self.persist();
        if mode != EditorMode::Preview
            && self.selected_note().is_some_and(|note| note.deletedAt.is_none())
        {
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        } else {
            window.focus(&self.root_focus, cx);
        }
        cx.notify();
    }

    pub(super) fn toggle_editor_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if self.editor_mode == EditorMode::Preview {
            EditorMode::Edit
        } else {
            EditorMode::Preview
        };
        self.set_editor_mode(next, window, cx);
    }

    pub(super) fn toggle_split_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if self.editor_mode == EditorMode::Split {
            EditorMode::Edit
        } else {
            EditorMode::Split
        };
        self.set_editor_mode(next, window, cx);
    }
}
