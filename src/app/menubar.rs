use super::*;

use gpui::{Menu, MenuItem, OsAction};

impl InkwellShell {
    /// Builds the native macOS menu bar from the current application state.
    ///
    /// Checkmarks and disabled states are static for the lifetime of the menu,
    /// so the menu bar is rebuilt whenever the signature changes (see
    /// `InkwellShell::render`).
    pub(super) fn native_menus(&self, window: &Window) -> Vec<Menu> {
        let note = self.selected_note();
        let has_live_note = note
            .map(|n| n.deletedAt.is_none() && !n.isTemplate)
            .unwrap_or(false);
        let pinned = note.map(|n| n.pinned).unwrap_or(false);
        let primary_id = self.selected_note_id.clone();
        let ids: Vec<String> = if self.selected_ids.is_empty() {
            primary_id.clone().into_iter().collect()
        } else {
            self.selected_ids.clone()
        };
        let note_action = |action: MenuAction| AppMenuAction(action);
        let note_disabled = !has_live_note
            || self.dialog.is_some()
            || self.palette_open
            || self.settings_open
            || self.template_picker_open
            || self.link_picker_open;
        let editor = self.editor_mode;

        let app_menu = Menu::new("Inkwell").items([
            MenuItem::action(
                "Settings…",
                RunShortcut {
                    id: ShortcutId::Settings,
                },
            ),
            MenuItem::separator(),
            MenuItem::action("Quit Inkwell", Quit),
        ]);

        let file_menu = Menu::new("File").items([
            MenuItem::action(
                "New Note",
                RunShortcut {
                    id: ShortcutId::NewNote,
                },
            ),
            MenuItem::action(
                "New Notebook",
                RunShortcut {
                    id: ShortcutId::NewNotebook,
                },
            ),
            MenuItem::separator(),
            MenuItem::submenu(Menu::new("Import").items([
                MenuItem::action("Backup…", note_action(MenuAction::ImportBackup)),
                MenuItem::action(
                    "Markdown Files…",
                    note_action(MenuAction::ImportMarkdownFiles),
                ),
                MenuItem::action(
                    "Markdown Folder…",
                    note_action(MenuAction::ImportMarkdownFolder),
                ),
            ])),
            MenuItem::separator(),
            MenuItem::submenu(
                Menu::new("Export").items([
                    MenuItem::action("Backup…", note_action(MenuAction::ExportBackup)),
                    MenuItem::action(
                        "Note as Markdown…",
                        note_action(MenuAction::ExportNoteMarkdown(
                            primary_id.clone().unwrap_or_default(),
                        )),
                    )
                    .disabled(!has_live_note),
                    MenuItem::action(
                        "Note as HTML…",
                        note_action(MenuAction::ExportNoteHtml(
                            primary_id.clone().unwrap_or_default(),
                        )),
                    )
                    .disabled(!has_live_note),
                ]),
            ),
            MenuItem::separator(),
            MenuItem::action("Close Window", note_action(MenuAction::CloseWindow)),
        ]);

        let edit_menu = Menu::new("Edit").items([
            MenuItem::os_action("Undo", editor::Undo, OsAction::Undo),
            MenuItem::os_action("Redo", editor::Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("Cut", editor::Cut, OsAction::Cut),
            MenuItem::os_action("Copy", editor::Copy, OsAction::Copy),
            MenuItem::os_action("Paste", editor::Paste, OsAction::Paste),
            MenuItem::os_action("Select All", editor::SelectAll, OsAction::SelectAll),
            MenuItem::separator(),
            MenuItem::action(
                "Find in Note",
                RunShortcut {
                    id: ShortcutId::FindInNote,
                },
            )
            .disabled(self.selected_note().is_none()),
        ]);

        let mut note_items: Vec<MenuItem> = Vec::new();
        note_items.push(
            MenuItem::action(
                if pinned { "Unpin" } else { "Pin" },
                RunShortcut { id: ShortcutId::Pin },
            )
            .disabled(note_disabled),
        );
        note_items.push(MenuItem::separator());
        note_items.push(
            MenuItem::action(
                "Move to Notebook…",
                note_action(MenuAction::MoveNotesDialog {
                    ids: ids.clone(),
                    mode: MoveMode::Move,
                }),
            )
            .disabled(ids.is_empty()),
        );
        let mut statuses: Vec<MenuItem> = Vec::new();
        statuses.push(
            MenuItem::action(
                "No status",
                note_action(MenuAction::SetStatus {
                    note_id: primary_id.clone().unwrap_or_default(),
                    status: "none".to_string(),
                }),
            )
            .disabled(note_disabled),
        );
        for status in STATUS_ORDER {
            let checked = note.map(|n| n.status == status).unwrap_or(false);
            statuses.push(
                MenuItem::action(
                    status_label(status),
                    note_action(MenuAction::SetStatus {
                        note_id: primary_id.clone().unwrap_or_default(),
                        status: status.to_string(),
                    }),
                )
                .checked(checked)
                .disabled(note_disabled),
            );
        }
        note_items.push(MenuItem::submenu(
            Menu::new("Change Status").items(statuses),
        ));
        note_items.push(MenuItem::separator());
        note_items.push(
            MenuItem::action("Manage Tags…", note_action(MenuAction::ManageTags))
                .disabled(self.dialog.is_some() || self.palette_open || self.template_picker_open || self.link_picker_open),
        );
        note_items.push(MenuItem::separator());
        note_items.push(
            MenuItem::action(
                "Duplicate",
                note_action(MenuAction::DuplicateNote(
                    primary_id.clone().unwrap_or_default(),
                )),
            )
            .disabled(note_disabled),
        );
        note_items.push(
            MenuItem::action(
                "Move to Trash",
                note_action(MenuAction::TrashNotes(ids.clone())),
            )
            .disabled(ids.is_empty() || note_disabled),
        );
        if note.map(|n| n.deletedAt.is_some()).unwrap_or(false) {
            note_items.push(MenuItem::separator());
            note_items.push(
                MenuItem::action(
                    "Delete Forever…",
                    note_action(MenuAction::DeleteForeverDialog { ids: ids.clone() }),
                )
                .disabled(ids.is_empty() || note_disabled),
            );
        }
        let note_menu = Menu::new("Note").items(note_items);

        let view_items = [
            MenuItem::action(
                "Global Command Palette",
                RunShortcut { id: ShortcutId::Palette },
            )
            .disabled(self.dialog.is_some()),
            MenuItem::separator(),
            MenuItem::action(
                "Toggle Sidebar",
                RunShortcut {
                    id: ShortcutId::ToggleSidebar,
                },
            )
            .checked(self.data.settings.sidebarVisible),
            MenuItem::action(
                "Toggle Note List",
                RunShortcut {
                    id: ShortcutId::ToggleNoteList,
                },
            )
            .checked(self.data.settings.noteListVisible),
            MenuItem::separator(),
            MenuItem::submenu(
                Menu::new("Editor").items([
                    MenuItem::action(
                        "Edit",
                        note_action(MenuAction::SetEditorMode(EditorMode::Edit)),
                    )
                    .checked(editor == EditorMode::Edit),
                    MenuItem::action(
                        "Split View",
                        note_action(MenuAction::SetEditorMode(EditorMode::Split)),
                    )
                    .checked(editor == EditorMode::Split),
                    MenuItem::action(
                        "Preview",
                        note_action(MenuAction::SetEditorMode(EditorMode::Preview)),
                    )
                    .checked(editor == EditorMode::Preview),
                ]),
            ),
            MenuItem::separator(),
            MenuItem::action(
                "Toggle Preview",
                RunShortcut {
                    id: ShortcutId::TogglePreview,
                },
            )
            .checked(editor == EditorMode::Preview),
            MenuItem::action(
                "Split View",
                RunShortcut {
                    id: ShortcutId::Split,
                },
            )
            .checked(editor == EditorMode::Split),
            MenuItem::separator(),
            MenuItem::action(
                "Toggle Focus Mode",
                RunShortcut {
                    id: ShortcutId::DistractionFree,
                },
            )
            .checked(self.distraction_free),
            MenuItem::separator(),
        ];
        let view_menu = Menu::new("View").items(view_items);

        let window_menu = Menu::new("Window").items([
            MenuItem::action(
                "Minimize",
                RunShortcut {
                    id: ShortcutId::Minimize,
                },
            ),
            MenuItem::action(
                "Zoom",
                RunShortcut {
                    id: ShortcutId::Zoom,
                },
            ),
            MenuItem::separator(),
            if window.is_fullscreen() || window.is_simple_fullscreen() {
                MenuItem::action(
                    "Exit Full Screen",
                    RunShortcut {
                        id: ShortcutId::Fullscreen,
                    },
                )
                .checked(true)
            } else {
                MenuItem::action(
                    "Enter Full Screen",
                    RunShortcut {
                        id: ShortcutId::Fullscreen,
                    },
                )
                .checked(false)
            },
            MenuItem::separator(),
            MenuItem::action(
                "Bring All to Front",
                RunShortcut {
                    id: ShortcutId::BringAllToFront,
                },
            ),
        ]);

        let help_menu = Menu::new("Help").items([
            MenuItem::action(
                "Getting Started",
                note_action(MenuAction::OpenNotebook("book-getting-started".to_string())),
            ),
            MenuItem::action(
                "Keyboard Shortcuts",
                note_action(MenuAction::OpenNote("note-shortcuts".to_string())),
            ),
            MenuItem::action(
                "Markdown & Live Preview",
                note_action(MenuAction::OpenNote("note-markdown-demo".to_string())),
            ),
        ]);

        vec![
            app_menu,
            file_menu,
            edit_menu,
            note_menu,
            view_menu,
            window_menu,
            help_menu,
        ]
    }

    pub(super) fn native_menu_signature(&self, window: &Window) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};

        let note = self.selected_note();
        let mut text = String::new();
        text.push_str(&format!("{:?}|", self.selected_note_id));
        text.push_str(&self.selected_ids.join(","));
        text.push('|');
        text.push_str(&format!(
            "{:?}|{:?}|{}|{:?}|",
            note.map(|n| (n.pinned, n.deletedAt.is_some(), n.isTemplate)),
            self.view,
            self.template_selected_key.clone().unwrap_or_default(),
            self.editor_mode.as_str(),
        ));
        text.push_str(&format!(
            "{}{}{}{}{}{}{}{}{}",
            self.data.settings.sidebarVisible as u8,
            self.data.settings.noteListVisible as u8,
            self.distraction_free as u8,
            self.dialog.is_some() as u8,
            self.menu.is_some() as u8,
            self.settings_open as u8,
            self.palette_open as u8,
            self.template_picker_open as u8,
            self.link_picker_open as u8,
        ));
        text.push_str(if window.is_fullscreen() {
            "fs"
        } else {
            "window"
        });
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }
}
