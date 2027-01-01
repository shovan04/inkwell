use super::*;

impl InkwellShell {
    pub(super) fn template_entries(&self) -> Vec<templates::TemplateEntry> {
        templates::list_all_templates(&self.data.notes, &self.data.tags)
    }

    pub(super) fn ensure_tag(&mut self, name: &str) -> String {
        let clean = clean_tag_name(name);
        if let Some(tag) = self
            .data
            .tags
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&clean))
        {
            return tag.id.clone();
        }
        let id = self.new_tag_id();
        let color = TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string();
        self.data.tags.push(data::Tag {
            id: id.clone(),
            name: clean,
            color,
        });
        id
    }

    pub(super) fn create_note_from_template_key(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries = self.template_entries();
        let Some(entry) = entries.iter().find(|e| e.key == key).cloned() else {
            return;
        };
        let ts = now_ms();
        let title_source = if entry.new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            entry.new_title.clone()
        };
        let title = templates::render_template_text(&title_source, ts);
        let body = templates::process_template_text(&entry.body, Some(&title), ts);
        let candidate = match &self.view {
            View::Notebook(id) => id.clone(),
            _ => self.data.settings.lastBookId.clone(),
        };
        let book_id = if self
            .data
            .notebooks
            .iter()
            .any(|b| b.id.as_str() == candidate.as_str())
        {
            candidate
        } else {
            self.data
                .notebooks
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_default()
        };
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let note = Note {
            id: id.clone(),
            title: title.trim().to_string(),
            body,
            bookId: book_id.clone(),
            tags: tag_ids,
            status: entry.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        let created_title = note.title.clone();
        self.data.notes.push(note);
        self.data.settings.lastBookId = book_id.clone();
        self.view = View::Notebook(book_id);
        self.search.clear();
        self.search_global = true;
        self.select_note(Some(id), window, cx);
        self.persist();
        self.push_toast(
            format!("Created “{created_title}”"),
            ToastKind::Success,
            cx,
        );
    }

    pub(super) fn open_template_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.capture_overlay_focus(window, cx);
        self.template_picker_open = true;
        self.template_picker_active = 0;
        self.template_picker_query.clear();
        self.template_picker_target = None;
        self.menu = None;
        self.template_picker_scroll.scroll_to_item(0);
        let focus = self.template_picker_focus.clone();
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }

    pub(super) fn close_template_picker(&mut self, cx: &mut Context<Self>) {
        self.template_picker_open = false;
        self.overlay_focus_pending = true;
        cx.notify();
    }

    /// The picker list interleaves category headers with entries, so map an
    /// entry index to the direct child index used by the scroll handle.
    pub(super) fn picker_row_index(&self, target: usize) -> usize {
        let mut row = 0usize;
        let mut last_group = String::new();
        for (index, (group, _)) in self.picker_entries().iter().enumerate() {
            if *group != last_group {
                row += 1;
                last_group = group.clone();
            }
            if index == target {
                return row;
            }
            row += 1;
        }
        0
    }

    pub(super) fn picker_entries(&self) -> Vec<(String, templates::TemplateEntry)> {
        let query = self.template_picker_query.trim().to_lowercase();
        let entries = self.template_entries();
        if query.is_empty() {
            let mut rows: Vec<(String, templates::TemplateEntry)> = Vec::new();
            let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
            for key in &self.data.settings.recentTemplates {
                if let Some(entry) = entries.iter().find(|entry| &entry.key == key)
                    && seen.insert(entry.key.clone())
                {
                    rows.push(("Recent".to_string(), entry.clone()));
                }
            }
            for entry in entries {
                if seen.contains(&entry.key) {
                    continue;
                }
                rows.push((entry.category.clone(), entry));
            }
            rows
        } else {
            entries
                .into_iter()
                .filter(|entry| {
                    entry.name.to_lowercase().contains(&query)
                        || entry.description.to_lowercase().contains(&query)
                        || entry.category.to_lowercase().contains(&query)
                        || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
                })
                .map(|entry| (entry.category.clone(), entry))
                .collect()
        }
    }

    pub(super) fn push_recent_template(&mut self, key: &str) {
        let list = &mut self.data.settings.recentTemplates;
        list.retain(|existing| existing != key);
        list.insert(0, key.to_string());
        list.truncate(6);
    }

    pub(super) fn new_note_id(&self) -> String {
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        id
    }

    pub(super) fn default_book_id(&self) -> String {
        let candidate = match &self.view {
            View::Notebook(id) => id.clone(),
            _ => self.data.settings.lastBookId.clone(),
        };
        if self
            .data
            .notebooks
            .iter()
            .any(|b| b.id.as_str() == candidate.as_str())
        {
            candidate
        } else {
            self.data
                .notebooks
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_default()
        }
    }

    pub(super) fn create_empty_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ts = now_ms();
        let id = self.new_note_id();
        let note = Note {
            id: id.clone(),
            title: "Untitled template".to_string(),
            body: String::new(),
            bookId: self.default_book_id(),
            tags: Vec::new(),
            status: "none".to_string(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: true,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.view = View::Templates;
        self.selected_ids = vec![id.clone()];
        self.selected_note_id = Some(id.clone());
        self.load_note(Some(id), window, cx);
        self.persist();
        self.push_toast("Custom template created", ToastKind::Success, cx);
        cx.notify();
    }

    pub(super) fn fork_template(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        if entry.kind == "custom" {
            return;
        }
        let ts = now_ms();
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let id = self.new_note_id();
        let note = Note {
            id: id.clone(),
            title: entry.name.clone(),
            body: entry.body.clone(),
            bookId: self.default_book_id(),
            tags: tag_ids,
            status: entry.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: true,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.view = View::Templates;
        self.selected_ids = vec![id.clone()];
        self.selected_note_id = Some(id.clone());
        self.load_note(Some(id), window, cx);
        self.persist();
        self.push_toast(
            format!("Forked “{}” as a custom template", entry.name),
            ToastKind::Success,
            cx,
        );
        let _ = window;
    }

    pub(super) fn duplicate_template(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self
            .data
            .notes
            .iter()
            .find(|note| note.id == note_id && note.isTemplate)
            .cloned()
        else {
            return;
        };
        let ts = now_ms();
        let id = self.new_note_id();
        let title = if src.title.trim().is_empty() {
            "Untitled template copy".to_string()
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
            isTemplate: true,
            trashedFromBookId: None,
        };
        let pos = self
            .data
            .notes
            .iter()
            .position(|note| note.id == note_id)
            .map(|i| i + 1)
            .unwrap_or(0);
        self.data.notes.insert(pos.min(self.data.notes.len()), copy);
        self.persist();
        self.push_toast("Template duplicated", ToastKind::Success, cx);
        let _ = window;
    }

    pub(super) fn delete_template(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self
            .data
            .notes
            .iter()
            .find(|note| note.id == note_id && note.isTemplate)
            .cloned()
        else {
            return;
        };
        self.data.notes.retain(|note| note.id != note_id);
        if self.selected_note_id.as_deref() == Some(note_id) {
            self.selected_note_id = None;
            self.selected_ids.clear();
            self.load_note(None, window, cx);
        }
        self.persist();
        self.push_toast(
            format!("Deleted template “{}”", src.title.trim()),
            ToastKind::Success,
            cx,
        );
    }

    pub(super) fn open_template_context_menu(
        &mut self,
        key: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        let mut items: Vec<MenuEntry> = vec![
            menu_entry(
                "Create Note from Template",
                Some(LucideIcon::FilePlus),
                MenuAction::CreateFromTemplate(entry.key.clone()),
                false,
            ),
            menu_entry(
                "Apply to This Note",
                Some(LucideIcon::SquarePen),
                MenuAction::ApplyTemplateToCurrent(entry.key.clone()),
                false,
            ),
            menu_separator(),
        ];
        if entry.kind == "builtin" {
            items.push(menu_entry(
                "Customize (Save as Custom Template)…",
                Some(LucideIcon::Pencil),
                MenuAction::ForkTemplate(entry.key.clone()),
                false,
            ));
        } else if let Some(note_id) = entry.note_id.clone() {
            items.push(menu_entry(
                "Duplicate Template",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateTemplate(note_id.clone()),
                false,
            ));
            items.push(menu_entry(
                "Delete Template…",
                Some(LucideIcon::Trash2),
                MenuAction::DeleteTemplate(note_id),
                true,
            ));
        }
        self.open_menu(items, position, window, cx);
    }

    pub(super) fn apply_template_to_note(
        &mut self,
        note_id: &str,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        if note.deletedAt.is_some() || note.isTemplate {
            return;
        }
        let ts = now_ms();
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let mut merged_tags = note.tags.clone();
        for id in tag_ids {
            if !merged_tags.contains(&id) {
                merged_tags.push(id);
            }
        }
        let title_source = if entry.new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            entry.new_title.clone()
        };
        let new_title = if note.title.trim().is_empty() {
            templates::render_template_text(&title_source, ts)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            note.title.clone()
        };
        let body_title = if new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            new_title.clone()
        };
        let body = templates::process_template_text(&entry.body, Some(&body_title), ts);
        let merged_status = if note.status != "none" {
            note.status.clone()
        } else if entry.status != "none" && STATUS_ORDER.contains(&entry.status.as_str()) {
            entry.status.clone()
        } else {
            "none".to_string()
        };
        if let Some(note) = self.data.notes.iter_mut().find(|note| note.id == note_id) {
            note.title = new_title;
            note.body = body;
            note.tags = merged_tags;
            note.status = merged_status;
            note.updatedAt = ts;
        }
        self.push_recent_template(key);
        self.persist();
        self.select_note(Some(note_id.to_string()), window, cx);
        self.push_toast(
            format!("Applied template “{}”", entry.name),
            ToastKind::Success,
            cx,
        );
    }

    pub(super) fn template_picker_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries: Vec<templates::TemplateEntry> = self
            .picker_entries()
            .into_iter()
            .map(|(_, entry)| entry)
            .collect();
        let ks = &event.keystroke;
        if apply_field_deletion(&mut self.template_picker_query, ks) {
            self.template_picker_active = 0;
            self.template_picker_scroll.scroll_to_item(0);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match ks.key.as_str() {
            "escape" => self.close_template_picker(cx),
            "enter" | "return" | "\r" => {
                let create_new = ks.modifiers.platform || ks.modifiers.control;
                let Some(entry) = entries
                    .get(self.template_picker_active.min(entries.len().saturating_sub(1)))
                else {
                    return;
                };
                let key = entry.key.clone();
                let target = if create_new {
                    None
                } else {
                    self.template_picker_target.clone()
                };
                self.close_template_picker(cx);
                match target {
                    Some(note_id)
                        if self
                            .note_by_id(&note_id)
                            .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                            .unwrap_or(false) =>
                    {
                        self.apply_template_to_note(&note_id, &key, window, cx);
                    }
                    _ => self.create_note_from_template_key(&key, window, cx),
                }
            }
            "arrow_down" | "down" => {
                if !entries.is_empty() {
                    self.template_picker_active =
                        (self.template_picker_active + 1) % entries.len();
                    self.template_picker_scroll
                        .scroll_to_item(self.picker_row_index(self.template_picker_active));
                    cx.notify();
                }
            }
            "arrow_up" | "up" => {
                if !entries.is_empty() {
                    self.template_picker_active =
                        (self.template_picker_active + entries.len() - 1) % entries.len();
                    self.template_picker_scroll
                        .scroll_to_item(self.picker_row_index(self.template_picker_active));
                    cx.notify();
                }
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.template_picker_query.push_str(text);
                    self.template_picker_active = 0;
                    self.template_picker_scroll.scroll_to_item(0);
                    cx.notify();
                }
            }
        }
    }
}
