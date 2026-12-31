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
        window.focus(&self.tag_popover_focus, cx);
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
        if query.is_empty() {
            return;
        }
        let tags = self.tag_popover_tags();
        let chosen = if !tags.is_empty() {
            tags.get(self.tag_popover_active.min(tags.len() - 1))
                .map(|t| t.id.clone())
        } else if self.tag_popover_can_create() {
            self.create_tag(
                &query,
                &TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1,
            )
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
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => self.close_tag_popover(cx),
            "enter" | "return" | "\r" => self.commit_tag_popover(window, cx),
            "arrow_down" | "down" => {
                let count = self.tag_popover_tags().len()
                    + usize::from(self.tag_popover_can_create());
                if count == 0 {
                    return;
                }
                self.tag_popover_active = (self.tag_popover_active + 1) % count;
                cx.notify();
            }
            "arrow_up" | "up" => {
                let count = self.tag_popover_tags().len()
                    + usize::from(self.tag_popover_can_create());
                if count == 0 {
                    return;
                }
                self.tag_popover_active = (self.tag_popover_active + count - 1) % count;
                cx.notify();
            }
            "backspace" => {
                self.tag_popover_query.pop();
                self.tag_popover_active = 0;
                cx.notify();
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command && ks.key == "v" {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.tag_popover_query
                            .push_str(&text.replace(['\n', '\r'], " "));
                        self.tag_popover_active = 0;
                        cx.notify();
                    }
                    return;
                }
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.tag_popover_query.push_str(text);
                    self.tag_popover_active = 0;
                    cx.notify();
                }
            }
        }
    }
}
