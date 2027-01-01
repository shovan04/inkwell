use super::*;

impl InkwellShell {
    pub(super) fn visible_notes(&self) -> Vec<&Note> {
        let parsed = search::parse_query(&self.search);
        let has_query = !parsed.empty;
        let ctx = search::QueryContext {
            notebooks: &self.data.notebooks,
            tags: &self.data.tags,
        };
        let tree_ids: Option<HashSet<String>> = match &self.view {
            View::Notebook(id) => Some(search::notebook_tree_ids(&self.data.notebooks, id)),
            _ => None,
        };
        let mut notes: Vec<&Note> = if matches!(self.view, View::Templates) {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && n.isTemplate)
                .collect()
        } else if matches!(self.view, View::Trash) {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                .collect()
        } else if self.search_global && has_query {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
                .collect()
        } else {
            self.data
                .notes
                .iter()
                .filter(|n| {
                    if n.deletedAt.is_some() || n.isTemplate {
                        return false;
                    }
                    match &self.view {
                        View::All => true,
                        View::Pinned => n.pinned,
                        View::Notebook(_) => tree_ids
                            .as_ref()
                            .map(|s| s.contains(&n.bookId))
                            .unwrap_or(false),
                        View::Status(status) => &n.status == status,
                        View::Tag(id) => n.tags.contains(id),
                        View::Note(id) => &n.id == id,
                        _ => false,
                    }
                })
                .collect()
        };
        if has_query {
            notes.retain(|n| search::matches_query(n, &parsed, &ctx));
        }
        let scored: HashMap<String, i64> = if has_query {
            notes
                .iter()
                .map(|n| (n.id.clone(), search::score_note(n, &parsed)))
                .collect()
        } else {
            HashMap::new()
        };
        notes.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| {
                    if has_query {
                        scored
                            .get(&b.id)
                            .copied()
                            .unwrap_or(0)
                            .cmp(&scored.get(&a.id).copied().unwrap_or(0))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| match self.data.settings.sortOrder.as_str() {
                    "title" => {
                        let at = a.title.trim();
                        let bt = b.title.trim();
                        let at = if at.is_empty() { "Untitled" } else { at };
                        let bt = if bt.is_empty() { "Untitled" } else { bt };
                        at.to_lowercase().cmp(&bt.to_lowercase())
                    }
                    "created" => b.createdAt.cmp(&a.createdAt),
                    _ => b.updatedAt.cmp(&a.updatedAt),
                })
                .then_with(|| b.createdAt.cmp(&a.createdAt))
        });
        notes
    }

    pub(super) fn current_highlight_terms(&self) -> Vec<String> {
        let parsed = search::parse_query(&self.search);
        if parsed.empty {
            Vec::new()
        } else {
            search::highlight_terms(&parsed)
        }
    }

    pub(super) fn can_search_globally(&self) -> bool {
        !matches!(
            self.view,
            View::All | View::Templates | View::Trash
        )
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search.clear();
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    pub(super) fn set_search(&mut self, value: String, cx: &mut Context<Self>) {
        self.search = value;
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    pub(super) fn search_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if apply_field_deletion(&mut self.search, ks) {
            eprintln!("INK_SEARCH key={:?} alt={} cmd={} -> {:?}", ks.key, ks.modifiers.alt, ks.modifiers.platform, self.search);
            self.selected_ids = self.selected_note_id.iter().cloned().collect();
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match ks.key.as_str() {
            "escape" => {
                if !self.search.is_empty() {
                    self.clear_search(cx);
                } else {
                    let focus = self.body_editor.read(cx).focus_handle_ref().clone();
                    window.focus(&focus, cx);
                }
            }
            "enter" | "return" | "\r" | "down" => {
                if let Some(id) = self.visible_notes().first().map(|n| n.id.clone()) {
                    self.select_note(Some(id), window, cx);
                }
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command && ks.key == "v" {
                    if let Some(text) =
                        cx.read_from_clipboard().and_then(|item| item.text())
                    {
                        let clean = text.replace(['\n', '\r'], " ");
                        self.search.push_str(&clean);
                        self.selected_ids = self.selected_note_id.iter().cloned().collect();
                        cx.notify();
                    }
                    return;
                }
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.search.push_str(text);
                    self.selected_ids = self.selected_note_id.iter().cloned().collect();
                    cx.notify();
                }
            }
        }
    }

    pub(super) fn search_cut(&mut self, cx: &mut Context<Self>) {
        let text = self.search.clone();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.search.clear();
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    pub(super) fn search_copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.search.clone()));
    }

    pub(super) fn search_paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let clean = text.replace(['\n', '\r'], " ");
            self.search.push_str(&clean);
            self.selected_ids = self.selected_note_id.iter().cloned().collect();
            cx.notify();
        }
    }

    pub(super) fn search_select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.search_focus, cx);
        cx.notify();
    }

    pub(super) fn toggle_palette(&mut self, _: &TogglePalette, window: &mut Window, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        self.settings_open = false;
        if self.palette_open {
            self.close_palette(window, cx);
        } else {
            self.capture_overlay_focus(window, cx);
            self.palette_open = true;
            self.palette_query.clear();
            self.palette_selected = 0;
            self.palette_scroll.scroll_to_item(0);
            let focus = self.palette_focus.clone();
            self.focus_after_open(focus, window, cx);
            cx.notify();
        }
    }

    pub(super) fn dismiss_palette(&mut self, _: &DismissPalette, window: &mut Window, cx: &mut Context<Self>) {
        let mut changed = false;
        if self.palette_open {
            self.close_palette(window, cx);
            changed = true;
        }
        if self.dialog.is_some() {
            self.close_dialog(cx);
            changed = true;
        }
        if self.menu.is_some() {
            self.close_menu(cx);
            changed = true;
        }
        let _ = changed;
    }

    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.palette_query.clear();
        self.palette_selected = 0;
        self.overlay_focus_pending = true;
        cx.notify();
        let _ = window;
    }

    pub(super) fn activate_item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let items = filtered_items(&self.data, &self.palette_query);
        if let Some(item) = items.get(index) {
            let view = item.view.clone();
            self.close_palette(window, cx);
            match view {
                View::Note(id) => {
                    self.view = View::All;
                    self.select_note(Some(id), window, cx);
                }
                other => {
                    self.view = other;
                    self.persist();
                    cx.notify();
                }
            }
        }
    }

    pub(super) fn set_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(workspace) = self.data.settings.workspaceId.clone() {
            let in_tree = matches!(&view, View::Notebook(id) if self.notebook_in_tree(&workspace, id));
            if !in_tree {
                self.data.settings.workspaceId = None;
                self.persist();
            }
        }
        self.view = view;
        self.search.clear();
        self.search_global = matches!(self.view, View::All);
        if matches!(self.view, View::Templates) {
            if self.template_selected_key.is_none() {
                self.template_selected_key = self.template_entries().first().map(|entry| entry.key.clone());
            }
            self.selected_note_id = None;
            self.selected_ids.clear();
            self.load_note(None, window, cx);
            cx.notify();
            return;
        }
        let list = self.visible_notes();
        let keep = self
            .selected_note_id
            .as_ref()
            .filter(|id| list.iter().any(|n| &n.id == *id))
            .cloned();
        let next = keep.or_else(|| list.first().map(|n| n.id.clone()));
        self.select_note(next, window, cx);
    }

    pub(super) fn palette_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if apply_field_deletion(&mut self.palette_query, ks) {
            self.palette_selected = 0;
            self.palette_scroll.scroll_to_item(0);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match ks.key.as_str() {
            "escape" => {
                self.close_palette(window, cx);
            }
            "enter" | "return" | "\r" => {
                self.activate_item(self.palette_selected, window, cx);
            }
            "up" => {
                if self.palette_selected > 0 {
                    self.palette_selected -= 1;
                }
                self.palette_scroll.scroll_to_item(self.palette_selected);
                cx.notify();
            }
            "down" => {
                let n = filtered_items(&self.data, &self.palette_query).len();
                if self.palette_selected + 1 < n {
                    self.palette_selected += 1;
                }
                self.palette_scroll.scroll_to_item(self.palette_selected);
                cx.notify();
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.palette_query.push_str(text);
                    self.palette_selected = 0;
                    self.palette_scroll.scroll_to_item(0);
                    cx.notify();
                }
            }
        }
    }

    // ---- sidebar / list ----

    pub(super) fn notebook_in_tree(&self, workspace_id: &str, notebook_id: &str) -> bool {
        if workspace_id == notebook_id {
            return true;
        }
        let mut current = Some(notebook_id.to_string());
        while let Some(id) = current {
            if id == workspace_id {
                return true;
            }
            current = self
                .data
                .notebooks
                .iter()
                .find(|b| b.id == id)
                .and_then(|b| b.parentId.clone());
        }
        false
    }

    pub(super) fn open_workspace(&mut self, notebook_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.data.notebooks.iter().any(|b| b.id == notebook_id) {
            return;
        }
        self.data.settings.workspaceId = Some(notebook_id.clone());
        self.view = View::Notebook(notebook_id.clone());
        self.search.clear();
        self.search_global = false;
        let list = self.visible_notes();
        let first = list.first().map(|n| n.id.clone());
        self.selected_ids = first.iter().cloned().collect();
        self.selected_note_id = first.clone();
        self.load_note(first, window, cx);
        self.persist();
        let name = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == notebook_id)
            .map(|b| b.name.clone())
            .unwrap_or(notebook_id);
        self.push_toast(format!("Workspace: {name}"), ToastKind::Success, cx);
    }

    pub(super) fn exit_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.workspaceId = None;
        self.set_view(View::All, window, cx);
        self.persist();
    }

    pub(super) fn note_title_for(&self, id: &str) -> String {
        self.data
            .notes
            .iter()
            .find(|n| &n.id == id)
            .map(|n| {
                if n.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    n.title.clone()
                }
            })
            .unwrap_or_else(|| "Deleted note".into())
    }
}
