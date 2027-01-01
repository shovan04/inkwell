use super::*;

impl InkwellShell {
    pub(super) fn run_shortcut(
        &mut self,
        id: ShortcutId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(
            id,
            ShortcutId::SettingsNextTab
                | ShortcutId::SettingsPrevTab
                | ShortcutId::Settings
                | ShortcutId::Fullscreen
        ) {
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("/tmp/inkwell_debug.log")
            {
                use std::io::Write;
                let _ = writeln!(
                    f,
                    "shortcut {:?} settings_open={}",
                    id, self.settings_open
                );
            }
        }
        if self.palette_open {
            if id == ShortcutId::Palette {
                self.toggle_palette(&TogglePalette, window, cx);
            }
            return;
        }
        if self.dialog.is_some()
            || self.menu.is_some()
            || self.template_picker_open
            || self.link_picker_open
        {
            return;
        }
        if self.settings_open
            && !matches!(
                id,
                ShortcutId::Fullscreen
                    | ShortcutId::Zoom
                    | ShortcutId::Minimize
                    | ShortcutId::BringAllToFront
                    | ShortcutId::SettingsNextTab
                    | ShortcutId::SettingsPrevTab
            )
        {
            return;
        }
        let in_body = self.body_editor.read(cx).focus_handle_ref().is_focused(window);
        let in_title = self.title_editor.read(cx).focus_handle_ref().is_focused(window);
        let text_focused = in_body
            || in_title
            || self.search_focus.is_focused(window)
            || self.dialog_focus.is_focused(window)
            || self.tag_editor.read(cx).is_focused(window)
            || self.palette_focus.is_focused(window)
            || self.menu_focus.is_focused(window);
        let editor_focused = in_body;
        let not_editable = !text_focused;
        match id {
            ShortcutId::NewNote => self.create_note(window, cx),
            ShortcutId::NewNotebook => {
                self.open_dialog(DialogState::NewNotebook { parent_id: None }, window, cx);
            }
            ShortcutId::Palette => self.toggle_palette(&TogglePalette, window, cx),
            ShortcutId::TemplatePicker => self.open_template_picker(window, cx),
            ShortcutId::Settings => self.open_settings(window, cx),
            ShortcutId::SettingsNextTab => {
                if self.settings_open {
                    self.cycle_settings_tab(1, cx);
                }
            }
            ShortcutId::SettingsPrevTab => {
                if self.settings_open {
                    self.cycle_settings_tab(-1, cx);
                }
            }
            ShortcutId::ToggleSidebar => {
                self.data.settings.sidebarVisible = !self.data.settings.sidebarVisible;
                self.persist();
                if !self.data.settings.sidebarVisible {
                    window.focus(&self.root_focus, cx);
                }
                cx.notify();
            }
            ShortcutId::ToggleNoteList => {
                self.data.settings.noteListVisible = !self.data.settings.noteListVisible;
                self.persist();
                if self.data.settings.noteListVisible {
                    window.focus(&self.list_focus, cx);
                } else {
                    window.focus(&self.root_focus, cx);
                }
                cx.notify();
            }
            ShortcutId::Fullscreen => window.toggle_fullscreen(),
            ShortcutId::Minimize => window.minimize_window(),
            ShortcutId::Zoom => window.zoom_window(),
            ShortcutId::BringAllToFront => window.activate_window(),
            ShortcutId::DistractionFree => {
                self.toggle_distraction_free(&ToggleDistractionFree, window, cx)
            }
            ShortcutId::ToggleAppearance => self.toggle_appearance(window, cx),
            ShortcutId::AllNotes => self.set_view(View::All, window, cx),
            ShortcutId::TemplatesView => self.set_view(View::Templates, window, cx),
            ShortcutId::TrashView => self.set_view(View::Trash, window, cx),
            ShortcutId::SearchFocus => {
                window.focus(&self.search_focus, cx);
                cx.notify();
            }
            ShortcutId::SearchGlobal => {
                self.search_global = !self.search_global;
                cx.notify();
            }
            ShortcutId::FindInNote => self.toggle_find(window, cx),
            ShortcutId::TogglePreview => self.toggle_editor_preview(window, cx),
            ShortcutId::Split => self.toggle_split_preview(window, cx),
            ShortcutId::Save => {
                self.persist();
                self.push_toast("Workspace saved", ToastKind::Success, cx);
            }
            ShortcutId::CopyLink => {
                if let Some(note) = self.selected_note().cloned() {
                    let link = format!(
                        "[{}](inkwell://note/{})",
                        if note.title.trim().is_empty() {
                            "Untitled"
                        } else {
                            note.title.trim()
                        },
                        note.id
                    );
                    cx.write_to_clipboard(ClipboardItem::new_string(link));
                    self.push_toast("Note link copied", ToastKind::Success, cx);
                }
            }
            ShortcutId::Bold => {
                if editor_focused {
                    self.apply_format(FormatKind::Bold, window, cx);
                }
            }
            ShortcutId::Italic => {
                if editor_focused {
                    self.apply_format(FormatKind::Italic, window, cx);
                }
            }
            ShortcutId::Strike => {
                if editor_focused {
                    self.apply_format(FormatKind::Strike, window, cx);
                }
            }
            ShortcutId::Code => {
                if editor_focused {
                    self.apply_format(FormatKind::Code, window, cx);
                }
            }
            ShortcutId::CodeBlock => {
                if editor_focused {
                    self.apply_format(FormatKind::CodeBlock, window, cx);
                }
            }
            ShortcutId::Link => {
                if editor_focused {
                    self.apply_format(FormatKind::Link, window, cx);
                }
            }
            ShortcutId::H1 => {
                if editor_focused {
                    self.apply_format(FormatKind::H1, window, cx);
                }
            }
            ShortcutId::H2 => {
                if editor_focused {
                    self.apply_format(FormatKind::H2, window, cx);
                }
            }
            ShortcutId::H3 => {
                if editor_focused {
                    self.apply_format(FormatKind::H3, window, cx);
                }
            }
            ShortcutId::H4 => {
                if editor_focused {
                    self.apply_format(FormatKind::H4, window, cx);
                }
            }
            ShortcutId::Ul => {
                if editor_focused {
                    self.apply_format(FormatKind::Ul, window, cx);
                }
            }
            ShortcutId::Ol => {
                if editor_focused {
                    self.apply_format(FormatKind::Ol, window, cx);
                }
            }
            ShortcutId::Task => {
                if editor_focused {
                    self.apply_format(FormatKind::Task, window, cx);
                }
            }
            ShortcutId::Quote => {
                if editor_focused {
                    self.apply_format(FormatKind::Quote, window, cx);
                }
            }
            ShortcutId::Pin => {
                if not_editable {
                    if let Some(note) = self.selected_note().cloned()
                        && note.deletedAt.is_none()
                        && !note.isTemplate
                    {
                        self.toggle_pin(cx);
                    }
                }
            }
            ShortcutId::Duplicate => {
                if not_editable {
                    if let Some(note) = self.selected_note()
                        && !note.isTemplate
                    {
                        self.duplicate_note(window, cx);
                    }
                }
            }
            ShortcutId::Trash => {
                if not_editable {
                    if let Some(note) = self.selected_note()
                        && note.deletedAt.is_none()
                        && !note.isTemplate
                    {
                        self.trash_selected(window, cx);
                    }
                }
            }
            ShortcutId::DeletePermanently => {
                // Permanent deletion is deliberately gated: it only applies to
                // notes already in Trash and always opens the confirmation
                // dialog instead of deleting immediately. It is ignored while a
                // text field or overlay owns the keyboard.
                if not_editable && self.dialog.is_none() && !self.any_overlay_open() {
                    let ids: Vec<String> = self
                        .selected_ids
                        .iter()
                        .filter(|id| {
                            self.data
                                .notes
                                .iter()
                                .any(|n| &n.id == *id && n.deletedAt.is_some())
                        })
                        .cloned()
                        .collect();
                    if !ids.is_empty() {
                        self.open_dialog(DialogState::DeleteForever { ids }, window, cx);
                    }
                }
            }
            ShortcutId::SelectAll => {
                if not_editable {
                    self.select_all_visible(window, cx);
                }
            }
            ShortcutId::Back => {
                if not_editable {
                    self.navigate_history(false, window, cx);
                }
            }
            ShortcutId::Forward => {
                if not_editable {
                    self.navigate_history(true, window, cx);
                }
            }
        }
    }
}
