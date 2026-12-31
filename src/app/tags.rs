use super::*;

impl InkwellShell {
    pub(super) fn open_tag_popover_at(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tag_popover_pos = pos;
        self.tag_popover_query.clear();
        self.tag_popover_active = 0;
        self.tag_popover_open = true;
        self.tag_editor.update(cx, |editor, cx| editor.set_content("", window, cx));
        let focus = self.tag_editor.read(cx).focus_handle_ref().clone();
        window.focus(&focus, cx);
        cx.notify();
    }

    pub(super) fn close_tag_popover(&mut self, cx: &mut Context<Self>) {
        self.tag_popover_open = false;
        self.tag_popover_query.clear();
        self.tag_popover_active = 0;
        cx.notify();
    }

    pub(super) fn tag_popover_tags(&self) -> Vec<data::Tag> {
        let Some(note_id) = self.selected_note_id.clone() else {
            return Vec::new();
        };
        let Some(note) = self
            .data
            .notes
            .iter()
            .find(|n| n.id == note_id && n.deletedAt.is_none())
        else {
            return Vec::new();
        };
        let query = clean_tag_name(&self.tag_popover_query).to_lowercase();
        self.data
            .tags
            .iter()
            .filter(|t| !note.tags.contains(&t.id))
            .filter(|t| query.is_empty() || t.name.to_lowercase().contains(&query))
            .take(8)
            .cloned()
            .collect()
    }

    pub(super) fn tag_popover_can_create(&self) -> bool {
        let query = clean_tag_name(&self.tag_popover_query);
        !query.is_empty()
            && !self
                .data
                .tags
                .iter()
                .any(|t| t.name.eq_ignore_ascii_case(&query))
    }

    pub(super) fn commit_tag_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note_id) = self.selected_note_id.clone() else {
            self.close_tag_popover(cx);
            return;
        };
        let query = clean_tag_name(&self.tag_popover_query);
        let tags = self.tag_popover_tags();
        let chosen = if self.tag_popover_active < tags.len() {
            Some(tags[self.tag_popover_active].id.clone())
        } else if self.tag_popover_can_create() {
            self.create_tag(&query, &TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1)
        } else {
            None
        };
        if let Some(id) = chosen {
            self.add_tag_to_note(&note_id, &id);
            self.close_tag_popover(cx);
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
    }

    pub(super) fn commit_tag_popover_color(
        &mut self,
        name: &str,
        color: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = clean_tag_name(name);
        if query.is_empty() {
            self.close_tag_popover(cx);
            return;
        }
        let Some(note_id) = self.selected_note_id.clone() else {
            self.close_tag_popover(cx);
            return;
        };
        if let Some(id) = self.create_tag(&query, color) {
            self.add_tag_to_note(&note_id, &id);
            self.close_tag_popover(cx);
            self.push_toast(format!("Tag “{query}” created"), ToastKind::Success, cx);
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
    }

    pub(super) fn tag_popover_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "escape" => self.close_tag_popover(cx),
            "enter" | "return" | "\r" => self.commit_tag_popover(window, cx),
            "arrow_down" | "down" | "arrow_up" | "up" => {
                let count = self.tag_popover_tags().len() + usize::from(self.tag_popover_can_create());
                if count > 0 {
                    if matches!(event.keystroke.key.as_str(), "arrow_down" | "down") {
                        self.tag_popover_active = (self.tag_popover_active + 1) % count;
                    } else {
                        self.tag_popover_active = (self.tag_popover_active + count - 1) % count;
                    }
                    cx.notify();
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl InkwellShell {
    pub(super) fn check_automatic_backup(&mut self, cx: &mut Context<Self>) {
        if !self.data.settings.automaticBackups { return; }
        let interval = self.data.settings.backupIntervalMinutes.clamp(10, 60) as i64 * 60_000;
        if self.last_backup.is_none_or(|last| now_ms().saturating_sub(last) >= interval) {
            self.make_snapshot(cx);
        }
    }

    pub(super) fn make_snapshot(&mut self, cx: &mut Context<Self>) {
        let timestamp = now_ms();
        match crate::persist::create_snapshot(&self.data, timestamp) {
            Ok(()) => { self.last_backup = Some(timestamp); self.backup_error = None; }
            Err(error) => { self.backup_error = Some(error); }
        }
        cx.notify();
    }
}
