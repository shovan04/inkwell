use super::*;

pub(super) struct Shortcut {
    pub id: ShortcutId,
    pub label: &'static str,
    pub key: &'static str,
    context: Option<&'static str>,
}

impl Shortcut {
    fn binding(&self) -> KeyBinding {
        KeyBinding::new(self.key, RunShortcut { id: self.id }, self.context)
    }

    pub fn display_key(&self) -> String {
        self.key
            .split('-')
            .map(|part| match part {
                "cmd" => "Cmd".into(),
                "ctrl" => "Ctrl".into(),
                "alt" if cfg!(target_os = "macos") => "Option".into(),
                "alt" => "Alt".into(),
                "shift" => "Shift".into(),
                "backspace" => "Backspace".into(),
                "period" => ".".into(),
                "plus" => "+".into(),
                _ => part.to_uppercase(),
            })
            .collect::<Vec<_>>()
            .join("+")
    }
}

macro_rules! shortcut {
    ($id:ident, $label:literal, $mac:literal, $other:literal) => {
        Shortcut {
            id: ShortcutId::$id,
            label: $label,
            key: if cfg!(target_os = "macos") { $mac } else { $other },
            context: None,
        }
    };
    ($id:ident, $label:literal, $mac:literal, $other:literal, $context:literal) => {
        Shortcut {
            context: Some($context),
            ..shortcut!($id, $label, $mac, $other)
        }
    };
}

pub(super) const PALETTE_SHORTCUT: Shortcut =
    shortcut!(Palette, "Global command palette", "cmd-shift-p", "ctrl-shift-p");

pub(super) const SHORTCUT_GROUPS: &[(&str, &[Shortcut])] = &[
    ("Workspace", &[
        shortcut!(NewNote, "New note", "cmd-n", "ctrl-n"),
        shortcut!(NewNotebook, "New notebook", "cmd-shift-n", "ctrl-shift-n"),
        PALETTE_SHORTCUT,
        shortcut!(TemplatePicker, "Open template picker", "cmd-t", "ctrl-t"),
        shortcut!(Settings, "Open settings", "cmd-,", "ctrl-,"),
        shortcut!(ToggleSidebar, "Toggle sidebar", "cmd-/", "ctrl-/"),
        shortcut!(ToggleNoteList, "Toggle note list", "cmd-shift-l", "ctrl-shift-l"),
        shortcut!(DistractionFree, "Toggle distraction-free mode", "cmd-shift-d", "ctrl-shift-d"),
        shortcut!(ToggleAppearance, "Toggle light or dark appearance", "cmd-shift-y", "ctrl-shift-y"),
        shortcut!(AllNotes, "Show all notes", "cmd-1", "ctrl-1"),
        shortcut!(TemplatesView, "Show templates", "cmd-2", "ctrl-2"),
        shortcut!(TrashView, "Show Trash", "cmd-3", "ctrl-3"),
        shortcut!(SearchFocus, "Focus note list search", "cmd-shift-f", "ctrl-shift-f"),
        shortcut!(SearchGlobal, "Toggle global note list search", "cmd-shift-alt-f", "ctrl-shift-alt-f"),
        shortcut!(Save, "Save workspace", "cmd-s", "ctrl-s"),
    ]),
    ("Notes", &[
        shortcut!(Pin, "Toggle pin or unpin note", "cmd-k", "ctrl-k"),
        shortcut!(CopyLink, "Copy note link", "cmd-shift-o", "ctrl-shift-o"),
        shortcut!(Duplicate, "Duplicate note", "cmd-d", "ctrl-d"),
        shortcut!(Trash, "Move to Trash", "cmd-backspace", "ctrl-backspace", "NoteEditor || (!Editor && !SearchInput)"),
        shortcut!(DeletePermanently, "Delete selected notes permanently (Trash only)", "cmd-shift-backspace", "ctrl-shift-backspace", "!Editor && !SearchInput"),
        shortcut!(SelectAll, "Select all notes", "cmd-a", "ctrl-a"),
    ]),
    ("Editor", &[
        shortcut!(FindInNote, "Find in note", "cmd-f", "ctrl-f"),
        shortcut!(TogglePreview, "Toggle preview", "cmd-e", "ctrl-e"),
        shortcut!(Split, "Toggle split preview", "cmd-shift-e", "ctrl-shift-e"),
        shortcut!(Bold, "Bold", "cmd-b", "ctrl-b"),
        shortcut!(Italic, "Italic", "cmd-i", "ctrl-i"),
        shortcut!(Strike, "Strikethrough", "cmd-shift-x", "ctrl-shift-x"),
        shortcut!(Code, "Inline code", "cmd-shift-c", "ctrl-shift-c"),
        shortcut!(CodeBlock, "Code block", "cmd-alt-c", "ctrl-alt-c"),
        shortcut!(Link, "Insert link", "cmd-shift-k", "ctrl-shift-k"),
        shortcut!(H1, "Heading 1", "cmd-alt-1", "ctrl-alt-1"),
        shortcut!(H2, "Heading 2", "cmd-alt-2", "ctrl-alt-2"),
        shortcut!(H3, "Heading 3", "cmd-alt-3", "ctrl-alt-3"),
        shortcut!(H4, "Heading 4", "cmd-alt-4", "ctrl-alt-4"),
        shortcut!(Ul, "Bullet list", "cmd-shift-8", "ctrl-shift-8"),
        shortcut!(Ol, "Numbered list", "cmd-shift-7", "ctrl-shift-7"),
        shortcut!(Task, "Task list", "cmd-shift-9", "ctrl-shift-9"),
        shortcut!(Quote, "Blockquote", "cmd-shift-period", "ctrl-shift-period"),
    ]),
    #[cfg(target_os = "macos")]
    ("Window", &[
        shortcut!(Fullscreen, "Toggle full screen", "cmd-ctrl-f", ""),
        shortcut!(Minimize, "Minimize window", "cmd-ctrl-m", ""),
        shortcut!(Zoom, "Zoom window", "cmd-ctrl-plus", ""),
    ]),
];

pub(super) fn bind_shortcuts(cx: &mut App) {
    cx.bind_keys([dialogs::submit_dialog_binding()]);
    cx.bind_keys(SHORTCUT_GROUPS.iter().flat_map(|(_, shortcuts)| {
        shortcuts.iter().map(Shortcut::binding)
    }));
}

impl InkwellShell {
    pub(super) fn run_shortcut(
        &mut self,
        id: ShortcutId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if id == ShortcutId::Palette {
            self.toggle_palette(&TogglePalette, window, cx);
            return;
        }
        if self.palette_open {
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
            )
        {
            return;
        }
        let in_body = self.body_editor.read(cx).focus_handle_ref().is_focused(window);
        let in_title = self.title_editor.read(cx).focus_handle_ref().is_focused(window);
        let text_focused = in_body
            || in_title
            || self.search_focus.is_focused(window)
            || self.find_focus.is_focused(window)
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
                if self.selected_note().is_some_and(|note| !note.isTemplate) {
                    self.toggle_pin(cx);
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
                if not_editable || in_body || in_title {
                    self.trash_selected(window, cx);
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trash_shortcut_wins_in_the_note_editor_and_spares_search_and_other_editors() {
        let shortcut = SHORTCUT_GROUPS.iter().flat_map(|(_, group)| *group)
            .find(|shortcut| shortcut.id == ShortcutId::Trash).unwrap();
        let key = gpui::Keystroke::parse(shortcut.key).unwrap();
        let mut keymap = gpui::Keymap::default();
        keymap.add_bindings(editor::key_bindings());
        keymap.add_bindings([shortcut.binding()]);

        for context in ["Editor NoteEditor", "NoteList"] {
            let stack = [gpui::KeyContext::parse(context).unwrap()];
            let (bindings, _) = keymap.bindings_for_input(std::slice::from_ref(&key), &stack);
            assert!(bindings[0].action().partial_eq(&RunShortcut { id: ShortcutId::Trash }));
        }
        for context in ["Editor", "SearchInput"] {
            let stack = [gpui::KeyContext::parse(context).unwrap()];
            let (bindings, _) = keymap.bindings_for_input(std::slice::from_ref(&key), &stack);
            assert!(bindings.first().is_none_or(|binding| {
                !binding.action().partial_eq(&RunShortcut { id: ShortcutId::Trash })
            }));
        }
    }
}
