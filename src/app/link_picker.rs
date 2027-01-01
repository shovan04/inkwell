use super::*;

impl InkwellShell {
    pub(super) fn filtered_link_notes(&self) -> Vec<Note> {
        let query = self.link_picker_query.trim().to_lowercase();
        self.data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .filter(|n| {
                query.is_empty()
                    || n.title.to_lowercase().contains(&query)
                    || n.body.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    pub(super) fn open_link_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.capture_overlay_focus(window, cx);
        self.link_picker_open = true;
        self.link_picker_query.clear();
        self.link_picker_active = 0;
        self.menu = None;
        self.link_picker_scroll.scroll_to_item(0);
        let focus = self.link_picker_focus.clone();
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }

    pub(super) fn close_link_picker(&mut self, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        self.overlay_focus_pending = true;
        cx.notify();
    }

    pub(super) fn link_picker_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let notes = self.filtered_link_notes();
        let ks = &event.keystroke;
        if apply_field_deletion(&mut self.link_picker_query, ks) {
            self.link_picker_active = 0;
            self.link_picker_scroll.scroll_to_item(0);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match ks.key.as_str() {
            "escape" => self.close_link_picker(cx),
            "enter" | "return" | "\r" => {
                let Some(note) = notes
                    .get(self.link_picker_active.min(notes.len().saturating_sub(1)))
                else {
                    return;
                };
                let id = note.id.clone();
                self.close_link_picker(cx);
                self.insert_note_link(&id, window, cx);
            }
            "arrow_down" | "down" => {
                if !notes.is_empty() {
                    self.link_picker_active = (self.link_picker_active + 1) % notes.len();
                    self.link_picker_scroll.scroll_to_item(self.link_picker_active);
                    cx.notify();
                }
            }
            "arrow_up" | "up" => {
                if !notes.is_empty() {
                    self.link_picker_active =
                        (self.link_picker_active + notes.len() - 1) % notes.len();
                    self.link_picker_scroll.scroll_to_item(self.link_picker_active);
                    cx.notify();
                }
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.link_picker_query.push_str(text);
                    self.link_picker_active = 0;
                    self.link_picker_scroll.scroll_to_item(0);
                    cx.notify();
                }
            }
        }
    }

    pub(super) fn insert_note_link(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        let text = format!("[[{title}]]");
        self.body_editor
            .update(cx, |ed, cx| ed.insert_text(&text, window, cx));
        let focus = self.body_editor.read(cx).focus_handle_ref().clone();
        window.focus(&focus, cx);
        cx.notify();
    }
}
