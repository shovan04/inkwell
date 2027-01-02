use super::*;

impl InkwellShell {
    pub(super) fn open_menu(
        &mut self,
        entries: Vec<MenuEntry>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_open = false;
        self.open_menu_at(entries, position, window, cx);
    }

    /// Opens a menu anchored to a row's bounds (keyboard activation). The
    /// menu is placed just below the row, or above it when there is no room.
    pub(super) fn open_menu_for_bounds(
        &mut self,
        entries: Vec<MenuEntry>,
        bounds: &Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let anchor = point(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height,
        );
        self.open_menu(entries, anchor, window, cx);
    }

    pub(super) fn open_menu_at(
        &mut self,
        entries: Vec<MenuEntry>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.capture_overlay_focus(window, cx);
        self.link_picker_open = false;
        self.menu = Some(AppMenu {
            x: position.x.into(),
            y: position.y.into(),
            entries,
        });
        self.menu_active = None;
        self.tag_popover_open = false;
        let focus = self.menu_focus.clone();
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.menu_active = None;
        self.overlay_focus_pending = true;
        cx.notify();
    }

    pub(super) fn note_by_id(&self, id: &str) -> Option<Note> {
        self.data.notes.iter().find(|n| &n.id == id).cloned()
    }

    pub(super) fn note_to_markdown_text(&self, note: &Note) -> String {
        let tag_names: Vec<String> = note
            .tags
            .iter()
            .filter_map(|id| self.data.tags.iter().find(|t| &t.id == id).map(|t| t.name.clone()))
            .collect();
        let path = notebook_path(&self.data, &note.bookId);
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        let yaml = |value: &str| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""));
        let mut lines = vec!["---".to_string()];
        lines.push(format!("title: {}", yaml(title)));
        lines.push(format!("notebook: {}", yaml(&path)));
        lines.push(format!(
            "tags: [{}]",
            tag_names.iter().map(|t| yaml(t)).collect::<Vec<_>>().join(", ")
        ));
        lines.push(format!("status: {}", note.status));
        if note.pinned {
            lines.push("pinned: true".into());
        }
        lines.push(format!("created: {}", format_iso(note.createdAt)));
        lines.push(format!("updated: {}", format_iso(note.updatedAt)));
        lines.push("---".into());
        lines.push(String::new());
        let body = note.body.replace("\r\n", "\n");
        let first_line = body.trim_start().split('\n').next().unwrap_or("").trim().to_lowercase();
        if first_line != format!("# {}", title).to_lowercase() {
            lines.push(format!("# {title}"));
            lines.push(String::new());
        }
        lines.push(crate::attachments::portable_markdown(&body, &self.data.attachments));
        lines.join("\n").trim_end().to_string() + "\n"
    }

    pub(super) fn copy_text_to_clipboard(
        &mut self,
        text: String,
        message: &str,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.push_toast(message.to_string(), ToastKind::Success, cx);
    }

    pub(super) fn run_menu_action(
        &mut self,
        action: MenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            MenuAction::SetBackupInterval(minutes) => {
                self.data.settings.backupIntervalMinutes = minutes;
                self.persist();
                self.check_automatic_backup(cx);
                cx.notify();
            }
            MenuAction::SetEditorFont(font) => self.set_editor_font(font, window, cx),
            MenuAction::SetDefaultStatus(status) => self.set_default_status(status, window, cx),
            MenuAction::SetSortOrder(order) => self.set_sort_order(order, window, cx),
            MenuAction::SetView(view) => self.set_view(view, window, cx),
            MenuAction::NewNoteInBook(book) => {
                self.view = View::Notebook(book.clone());
                self.search.clear();
                self.search_global = true;
                self.create_note(window, cx);
            }
            MenuAction::TogglePin(id) => {
                if self.selected_note_id.as_deref() != Some(id.as_str()) {
                    self.select_note(Some(id), window, cx);
                }
                self.toggle_pin(cx);
            }
            MenuAction::DuplicateNote(id) => {
                if self.selected_note_id.as_deref() != Some(id.as_str()) {
                    self.select_note(Some(id), window, cx);
                }
                self.duplicate_note(window, cx);
            }
            MenuAction::MoveNotesDialog { ids, mode } => {
                self.open_dialog(DialogState::MoveNotes { ids, mode }, window, cx);
            }
            MenuAction::TrashNotes(ids) => self.trash_notes(ids, window, cx),
            MenuAction::RestoreNotes(ids) => self.restore_notes(ids, None, window, cx),
            MenuAction::DeleteForeverDialog { ids } => {
                self.open_dialog(DialogState::DeleteForever { ids }, window, cx);
            }
            MenuAction::SetStatus { note_id, status } => {
                if self.selected_note_id.as_deref() != Some(note_id.as_str()) {
                    self.select_note(Some(note_id), window, cx);
                }
                self.set_status(&status, cx);
            }
            MenuAction::SetNoteBook { note_id, book_id } => {
                let select_id = note_id.clone();
                if self.selected_note_id.as_deref() != Some(note_id.as_str()) {
                    self.select_note(Some(select_id), window, cx);
                }
                self.move_notes_to_book(vec![note_id], &book_id, window, cx);
            }
            MenuAction::SetTagColor { tag_id, color } => self.set_tag_color(&tag_id, &color, cx),
            MenuAction::AddTagToNote { note_id, tag_id } => {
                self.add_tag_to_note(&note_id, &tag_id);
                cx.notify();
            }
            MenuAction::RemoveTagFromNote { note_id, tag_id } => {
                self.remove_tag_from_note(&note_id, &tag_id, window, cx);
            }
            MenuAction::CopyNoteLink(id) => {
                if let Some(note) = self.note_by_id(&id) {
                    let link = format!(
                        "[{}](inkwell://note/{})",
                        if note.title.trim().is_empty() { "Untitled" } else { note.title.trim() },
                        note.id
                    );
                    self.copy_text_to_clipboard(link, "Note link copied", cx);
                }
            }
            MenuAction::CopyNoteMarkdown(id) => {
                if let Some(note) = self.note_by_id(&id) {
                    let markdown = self.note_to_markdown_text(&note);
                    self.copy_text_to_clipboard(markdown, "Note copied as Markdown", cx);
                }
            }
            MenuAction::ExportNoteMarkdown(id) => self.export_note(&id, true, cx),
            MenuAction::ExportNoteHtml(id) => self.export_note(&id, false, cx),
            MenuAction::ToggleDistractionFree => {
                self.toggle_distraction_free(&ToggleDistractionFree, window, cx);
            }
            MenuAction::ToggleBookCollapsed(id) => {
                let next = !self
                    .data
                    .settings
                    .collapsedBooks
                    .get(&id)
                    .copied()
                    .unwrap_or(false);
                self.data
                    .settings
                    .collapsedBooks
                    .insert(id, next);
                self.persist();
                cx.notify();
            }
            MenuAction::EmptyTrash => self.open_dialog(DialogState::EmptyTrash, window, cx),
            MenuAction::NewSubNotebook(parent) => {
                self.open_dialog(DialogState::NewNotebook { parent_id: Some(parent) }, window, cx);
            }
            MenuAction::RenameNotebook(id) => {
                self.open_dialog(DialogState::RenameNotebook { id }, window, cx);
            }
            MenuAction::DeleteNotebook(id) => {
                self.open_dialog(DialogState::DeleteNotebook { id }, window, cx);
            }
            MenuAction::RenameTag(id) => {
                self.open_dialog(DialogState::RenameTag { id }, window, cx)
            }
            MenuAction::DeleteTag(id) => self.open_dialog(DialogState::DeleteTag { id }, window, cx),
            MenuAction::NewTag => self.open_dialog(DialogState::NewTag, window, cx),
            MenuAction::TemplatePicker(note_id) => {
                self.open_template_picker(window, cx);
                let target_is_note = self
                    .note_by_id(&note_id)
                    .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                    .unwrap_or(false);
                if target_is_note {
                    self.template_picker_target = Some(note_id);
                }
            }
            MenuAction::CreateFromTemplate(key) => {
                self.create_note_from_template_key(&key, window, cx);
            }
            MenuAction::ApplyTemplateToCurrent(key) => {
                let target = self.selected_note_id.clone().filter(|id| {
                    self.note_by_id(id)
                        .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                        .unwrap_or(false)
                });
                match target {
                    Some(note_id) => {
                        self.open_template_picker(window, cx);
                        self.template_picker_target = Some(note_id);
                    }
                    None => self.create_note_from_template_key(&key, window, cx),
                }
            }
            MenuAction::ForkTemplate(key) => self.fork_template(&key, window, cx),
            MenuAction::DuplicateTemplate(note_id) => self.duplicate_template(&note_id, window, cx),
            MenuAction::DeleteTemplate(note_id) => self.delete_template(&note_id, window, cx),
            MenuAction::OpenWorkspace(id) => self.open_workspace(id, window, cx),
            MenuAction::ExitWorkspace => self.exit_workspace(window, cx),
            MenuAction::ImportBackup => self.import_backup_dialog(window, cx),
            MenuAction::ImportMarkdownFiles => self.import_markdown_files(window, cx),
            MenuAction::ImportMarkdownFolder => self.import_markdown_folder(window, cx),
            MenuAction::ExportBackup => match self.export_backup(cx) {
                Ok(Some(path)) => self.push_toast(
                    format!("Backup exported to {path}"),
                    ToastKind::Success,
                    cx,
                ),
                Ok(None) => {}
                Err(err) => self.push_toast(format!("Could not export backup: {err}"), ToastKind::Error, cx),
            },
            MenuAction::CloseWindow => cx.quit(),
            MenuAction::SetEditorMode(mode) => self.set_editor_mode(mode, window, cx),
            MenuAction::OpenNote(id) => {
                self.select_note(Some(id.clone()), window, cx);
                self.set_view(View::Note(id), window, cx);
            }
            MenuAction::OpenNotebook(id) => self.set_view(View::Notebook(id), window, cx),
            MenuAction::ManageTags => self.open_dialog(DialogState::ManageTags, window, cx),
        }
    }

    pub(super) fn menu_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        let entries = match &self.menu {
            Some(menu) => menu.entries.clone(),
            None => return,
        };
        let nav = menu_navigable(&entries);
        match ks.key.as_str() {
            "escape" => self.close_menu(cx),
            "enter" | "return" | "\r" => {
                let Some(idx) = self.menu_active.filter(|i| nav.contains(i)) else {
                    return;
                };
                let action = match entries.get(idx) {
                    Some(MenuEntry::Item {
                        action: Some(action),
                        disabled: false,
                        ..
                    }) => Some(action.clone()),
                    _ => None,
                };
                if let Some(action) = action {
                    self.close_menu(cx);
                    self.run_menu_action(action, window, cx);
                }
            }
            "arrow_down" | "down" => {
                if nav.is_empty() {
                    return;
                }
                let current = self.menu_active.unwrap_or(0);
                let pos = nav
                    .iter()
                    .position(|i| *i == current)
                    .map(|p| (p + 1) % nav.len())
                    .unwrap_or(0);
                self.menu_active = Some(nav[pos]);
                cx.notify();
            }
            "arrow_up" | "up" => {
                if nav.is_empty() {
                    return;
                }
                let current = self.menu_active.unwrap_or(0);
                let pos = nav
                    .iter()
                    .position(|i| *i == current)
                    .map(|p| (p + nav.len() - 1) % nav.len())
                    .unwrap_or(0);
                self.menu_active = Some(nav[pos]);
                cx.notify();
            }
            "home" => {
                if let Some(first) = nav.first() {
                    self.menu_active = Some(*first);
                    cx.notify();
                }
            }
            "end" => {
                if let Some(last) = nav.last() {
                    self.menu_active = Some(*last);
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    pub(super) fn open_note_context_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_ids.contains(&note_id.to_string()) {
            self.select_note(Some(note_id.to_string()), window, cx);
        }
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let ids = self.selected_ids.clone();
        let live_ids: Vec<String> = ids
            .iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| n.id == **id && n.deletedAt.is_none() && !n.isTemplate)
            })
            .cloned()
            .collect();
        let trashed_ids: Vec<String> = ids
            .iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| n.id == **id && n.deletedAt.is_some())
            })
            .cloned()
            .collect();
        let mut entries: Vec<MenuEntry> = Vec::new();
        if note.deletedAt.is_some() {
            let count = trashed_ids.len();
            entries.push(menu_entry(
                if count == 1 {
                    "Restore Note".to_string()
                } else {
                    format!("Restore {count} Notes")
                },
                Some(LucideIcon::RotateCcw),
                MenuAction::RestoreNotes(trashed_ids.clone()),
                false,
            ));
            entries.push(menu_entry(
                "Restore to Notebook…",
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: trashed_ids.clone(),
                    mode: MoveMode::Restore,
                },
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                if count == 1 {
                    "Delete Permanently…".to_string()
                } else {
                    format!("Delete {count} Notes Permanently…")
                },
                Some(LucideIcon::Trash2),
                MenuAction::DeleteForeverDialog { ids: trashed_ids },
                true,
            ));
        } else {
            let pinned = note.pinned;
            entries.push(menu_entry(
                if pinned {
                    "Unpin Note"
                } else {
                    "Pin Note"
                },
                Some(if pinned {
                    LucideIcon::PinOff
                } else {
                    LucideIcon::Pin
                }),
                MenuAction::TogglePin(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Duplicate Note",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateNote(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            let count = live_ids.len();
            entries.push(menu_entry(
                if count == 1 {
                    "Move to Notebook…".to_string()
                } else {
                    format!("Move {count} Notes to Notebook…")
                },
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: live_ids.clone(),
                    mode: MoveMode::Move,
                },
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                "Use Template…",
                Some(LucideIcon::FileText),
                MenuAction::TemplatePicker(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                "Copy Note Link",
                Some(LucideIcon::Link2),
                MenuAction::CopyNoteLink(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Copy as Markdown",
                Some(LucideIcon::ClipboardCopy),
                MenuAction::CopyNoteMarkdown(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Export as Markdown…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteMarkdown(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Export as HTML…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteHtml(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                if count == 1 {
                    "Move to Trash".to_string()
                } else {
                    format!("Move {count} Notes to Trash")
                },
                Some(LucideIcon::Trash2),
                MenuAction::TrashNotes(live_ids),
                true,
            ));
        }
        self.open_menu(entries, position, window, cx);
    }

    pub(super) fn open_notebook_context_menu(
        &mut self,
        notebook_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == notebook_id).cloned() else {
            return;
        };
        let disabled = self.data.notebooks.len() <= 1;
        let entries = vec![
            menu_entry(
                "Open Notebook",
                Some(LucideIcon::BookOpen),
                MenuAction::SetView(View::Notebook(notebook_id.to_string())),
                false,
            ),
            menu_entry(
                if self.data.settings.workspaceId.as_deref() == Some(notebook_id) {
                    "Exit Workspace"
                } else {
                    "Open as Workspace"
                },
                Some(LucideIcon::BookOpen),
                if self.data.settings.workspaceId.as_deref() == Some(notebook_id) {
                    MenuAction::ExitWorkspace
                } else {
                    MenuAction::OpenWorkspace(notebook_id.to_string())
                },
                false,
            ),
            menu_entry(
                "New Note in Notebook",
                Some(LucideIcon::SquarePen),
                MenuAction::NewNoteInBook(notebook_id.to_string()),
                false,
            ),
            menu_entry(
                "New Sub-notebook…",
                Some(LucideIcon::FolderPlus),
                MenuAction::NewSubNotebook(notebook_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Rename…",
                Some(LucideIcon::Pencil),
                MenuAction::RenameNotebook(notebook_id.to_string()),
                false,
            ),
            menu_separator(),
            MenuEntry::Item {
                label: "Delete Notebook…".to_string(),
                icon: Some(LucideIcon::Trash2),
                dot_color: None,
                hint: None,
                checked: false,
                disabled,
                danger: true,
                action: Some(MenuAction::DeleteNotebook(notebook_id.to_string())),
            },
        ];
        let _ = nb;
        self.open_menu(entries, position, window, cx);
    }

    pub(super) fn open_tag_context_menu(
        &mut self,
        tag_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id).cloned() else {
            return;
        };
        let entries = vec![
            menu_entry(
                format!("Show notes tagged #{}", tag.name),
                Some(LucideIcon::Search),
                MenuAction::SetView(View::Tag(tag_id.to_string())),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Edit Tag…",
                Some(LucideIcon::Pencil),
                MenuAction::RenameTag(tag_id.to_string()),
                false,
            ),
            MenuEntry::Swatches {
                tag_id: tag_id.to_string(),
                active: tag.color.clone(),
            },
            menu_separator(),
            menu_entry(
                "Delete Tag…",
                Some(LucideIcon::Trash2),
                MenuAction::DeleteTag(tag_id.to_string()),
                true,
            ),
        ];
        self.open_menu(entries, position, window, cx);
    }

    pub(super) fn open_note_more_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let pinned = note.pinned;
        let entries = vec![
            menu_entry(
                if pinned {
                    "Unpin Note"
                } else {
                    "Pin Note"
                },
                Some(if pinned {
                    LucideIcon::PinOff
                } else {
                    LucideIcon::Pin
                }),
                MenuAction::TogglePin(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Duplicate Note",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateNote(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Move to Notebook…",
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: vec![note_id.to_string()],
                    mode: MoveMode::Move,
                },
                false,
            ),
            menu_separator(),
            menu_entry(
                "Use Template…",
                Some(LucideIcon::FileText),
                MenuAction::TemplatePicker(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Copy Note Link",
                Some(LucideIcon::Link2),
                MenuAction::CopyNoteLink(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Copy as Markdown",
                Some(LucideIcon::ClipboardCopy),
                MenuAction::CopyNoteMarkdown(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Export as Markdown…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteMarkdown(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Export as HTML…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteHtml(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_check(
                "Distraction-Free Mode",
                Some(LucideIcon::Eye),
                None,
                self.distraction_free,
                MenuAction::ToggleDistractionFree,
            ),
            menu_separator(),
            menu_entry(
                "Move to Trash",
                Some(LucideIcon::Trash2),
                MenuAction::TrashNotes(vec![note_id.to_string()]),
                true,
            ),
        ];
        self.open_menu(entries, position, window, cx);
    }

    pub(super) fn open_status_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let theme = self.current_theme();
        let mut entries: Vec<MenuEntry> = vec![menu_check(
            "No status",
            None,
            Some(theme.text_3()),
            note.status == "none",
            MenuAction::SetStatus {
                note_id: note_id.to_string(),
                status: "none".to_string(),
            },
        )];
        for status in STATUS_ORDER {
            entries.push(menu_check(
                status_label(status),
                None,
                Some(status_color(&theme, status)),
                note.status == status,
                MenuAction::SetStatus {
                    note_id: note_id.to_string(),
                    status: status.to_string(),
                },
            ));
        }
        self.open_menu(entries, position, window, cx);
    }

    pub(super) fn open_notebook_meta_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let current = note.bookId.clone();
        let mut entries: Vec<MenuEntry> = Vec::new();
        for (depth, nb) in self.books_flat() {
            let label = if depth == 0 {
                nb.name.clone()
            } else {
                notebook_path(&self.data, &nb.id)
            };
            entries.push(MenuEntry::Item {
                label,
                icon: Some(nb_icon(nb)),
                dot_color: None,
                hint: None,
                checked: nb.id == current,
                disabled: false,
                danger: false,
                action: Some(MenuAction::SetNoteBook {
                    note_id: note_id.to_string(),
                    book_id: nb.id.clone(),
                }),
            });
        }
        entries.push(menu_separator());
        entries.push(menu_entry(
            "New Notebook…",
            Some(LucideIcon::FolderPlus),
            MenuAction::NewSubNotebook(current),
            false,
        ));
        self.open_menu(entries, position, window, cx);
    }
}
