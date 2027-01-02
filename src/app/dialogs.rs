use super::*;

pub(super) fn submit_dialog_binding() -> KeyBinding {
    KeyBinding::new("enter", SubmitDialog, Some("Dialog"))
}

impl InkwellShell {
    pub(super) fn open_dialog(
        &mut self,
        state: DialogState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.link_picker_open = false;
        if self.tag_popover_open {
            self.close_tag_popover(cx);
        }
        self.return_to_tag_manager = matches!(self.dialog, Some(DialogState::ManageTags))
            && matches!(
                state,
                DialogState::NewTag | DialogState::RenameTag { .. } | DialogState::DeleteTag { .. }
            );
        self.capture_overlay_focus(window, cx);
        let (name, icon, color, target) = match &state {
            DialogState::NewNotebook { .. } => {
                (String::new(), "notebook".to_string(), String::new(), String::new())
            }
            DialogState::RenameNotebook { id } => {
                let nb = self.data.notebooks.iter().find(|b| &b.id == id);
                (
                    nb.map(|b| b.name.clone()).unwrap_or_default(),
                    nb.map(|b| b.icon.clone()).unwrap_or_else(|| "notebook".into()),
                    String::new(),
                    String::new(),
                )
            }
            DialogState::NewTag => (
                String::new(),
                String::new(),
                TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string(),
                String::new(),
            ),
            DialogState::ManageTags => (String::new(), String::new(), String::new(), String::new()),
            DialogState::RenameTag { id } => {
                let tag = self.data.tags.iter().find(|t| &t.id == id);
                (
                    tag.map(|t| t.name.clone()).unwrap_or_default(),
                    String::new(),
                    tag.map(|t| t.color.clone()).unwrap_or_else(|| TAG_COLORS[0].1.to_string()),
                    String::new(),
                )
            }
            DialogState::DeleteNotebook { id } => {
                let nb = self.data.notebooks.iter().find(|b| &b.id == id);
                (
                    nb.map(|b| b.name.clone()).unwrap_or_default(),
                    nb.map(|b| b.icon.clone()).unwrap_or_else(|| "notebook".into()),
                    String::new(),
                    String::new(),
                )
            }
            DialogState::DeleteTag { id } => {
                let tag = self.data.tags.iter().find(|t| &t.id == id);
                (
                    tag.map(|t| t.name.clone()).unwrap_or_default(),
                    String::new(),
                    tag.map(|t| t.color.clone()).unwrap_or_else(|| TAG_COLORS[0].1.to_string()),
                    String::new(),
                )
            }
            DialogState::EmptyTrash | DialogState::ResetDemo => (String::new(), String::new(), String::new(), String::new()),
            DialogState::ImportBackup { .. } => (String::new(), String::new(), String::new(), String::new()),
            DialogState::DeleteForever { .. } => {
                (String::new(), String::new(), String::new(), String::new())
            }
            DialogState::MoveNotes { ids, mode } => {
                let first = ids.first();
                let fallback_book = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| b.id == self.data.settings.lastBookId)
                    .map(|b| b.id.clone())
                    .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()))
                    .unwrap_or_default();
                let target = if *mode == MoveMode::Restore {
                    first
                        .and_then(|id| {
                            self.data
                                .notes
                                .iter()
                                .find(|n| &n.id == id)
                                .and_then(|n| n.trashedFromBookId.clone())
                        })
                        .filter(|b| self.data.notebooks.iter().any(|nb| &nb.id == b))
                        .unwrap_or_else(|| fallback_book.clone())
                } else {
                    first
                        .and_then(|id| {
                            self.data
                                .notes
                                .iter()
                                .find(|n| &n.id == id)
                                .map(|n| n.bookId.clone())
                        })
                        .filter(|b| self.data.notebooks.iter().any(|nb| &nb.id == b))
                        .unwrap_or_else(|| fallback_book.clone())
                };
                let _ = target.clone();
                (String::new(), String::new(), String::new(), target)
            }
        };
        self.settings_open = false;
        let manage_tags = matches!(state, DialogState::ManageTags);
        let select_name = matches!(state, DialogState::RenameTag { .. });
        let placeholder = match &state {
            DialogState::NewTag | DialogState::RenameTag { .. } => "e.g. research",
            _ => "e.g. Reading list",
        };
        self.dialog = Some(state);
        self.dialog_editor.update(cx, |editor, cx| {
            editor.set_placeholder(placeholder.into(), cx);
            editor.set_content(&name, window, cx);
            if select_name {
                editor.select_all_text(window, cx);
            }
        });
        self.dialog_name = name;
        self.dialog_icon = icon;
        self.dialog_color = color;
        self.dialog_target = target;
        self.dialog_error = None;
        let focus = if manage_tags {
            self.dialog_focus.clone()
        } else {
            self.dialog_editor.read(cx).focus_handle_ref().clone()
        };
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }

    pub(super) fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.return_to_tag_manager = false;
        self.dialog_error = None;
        self.overlay_focus_pending = true;
        cx.notify();
    }

    pub(super) fn dismiss_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.return_to_tag_manager {
            self.open_dialog(DialogState::ManageTags, window, cx);
        } else {
            self.close_dialog(cx);
        }
    }

    pub(super) fn confirm_dialog(
        &mut self,
        _: &SubmitDialog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_submit_enabled() {
            self.submit_dialog(window, cx);
        }
    }

    pub(super) fn dialog_submit_enabled(&self) -> bool {
        match &self.dialog {
            Some(DialogState::NewNotebook { .. }) | Some(DialogState::RenameNotebook { .. }) => {
                !self.dialog_name.trim().is_empty()
            }
            Some(DialogState::NewTag) | Some(DialogState::RenameTag { .. }) => {
                !clean_tag_name(&self.dialog_name).is_empty()
            }
            Some(DialogState::DeleteForever { ids }) => !ids.is_empty(),
            Some(DialogState::MoveNotes { ids, .. }) => !ids.is_empty() && !self.dialog_target.is_empty(),
            _ => true,
        }
    }

    pub(super) fn dialog_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "escape" => self.dismiss_dialog(window, cx),
            "enter" | "return" | "\r" => self.confirm_dialog(&SubmitDialog, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn submit_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.dialog.clone() else {
            return;
        };
        match dialog {
            DialogState::NewNotebook { parent_id } => {
                let name = self.dialog_name.clone();
                let icon = self.dialog_icon.clone();
                if self.create_notebook(&name, parent_id, &icon, window, cx).is_some() {
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                }
            }
            DialogState::RenameNotebook { id } => {
                let name = self.dialog_name.clone();
                let icon = self.dialog_icon.clone();
                if self.rename_notebook(&id, &name, &icon) {
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                } else {
                    self.dialog_error = Some("Notebook name can’t be empty.".into());
                    cx.notify();
                }
            }
            DialogState::DeleteNotebook { id } => {
                if self.delete_notebook(&id, window, cx) {
                    self.close_dialog(cx);
                }
            }
            DialogState::ManageTags => {
                self.close_dialog(cx);
            }
            DialogState::NewTag => {
                let name = clean_tag_name(&self.dialog_name);
                let color = self.dialog_color.clone();
                if name.is_empty() {
                    self.dialog_error = Some("Tag name can’t be empty.".into());
                    cx.notify();
                    return;
                }
                if self.data.tags.iter().any(|t| t.name.eq_ignore_ascii_case(&name)) {
                    self.dialog_error = Some("A tag with that name already exists.".into());
                    cx.notify();
                    return;
                }
                if let Some(id) = self.create_tag(&name, &color) {
                    if self.return_to_tag_manager {
                        self.dismiss_dialog(window, cx);
                    } else {
                        self.view = View::Tag(id);
                        self.search.clear();
                        self.search_global = true;
                        self.close_dialog(cx);
                        self.restore_focus_after_dialog(window, cx);
                    }
                    self.push_toast(format!("Tag “{name}” created"), ToastKind::Success, cx);
                }
            }
            DialogState::RenameTag { id } => {
                let name = clean_tag_name(&self.dialog_name);
                match data::edit_tag(&mut self.data.tags, &id, &name, &self.dialog_color) {
                    Ok(()) => {
                        self.persist();
                        self.dismiss_dialog(window, cx);
                        self.push_toast(format!("Tag “{name}” updated"), ToastKind::Success, cx);
                    }
                    Err(error) => {
                        self.dialog_error = Some(error.into());
                        cx.notify();
                    }
                }
            }
            DialogState::DeleteTag { id } => {
                self.delete_tag(&id, window, cx);
                self.dismiss_dialog(window, cx);
            }
            DialogState::EmptyTrash => {
                self.empty_trash(window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
            }
            DialogState::DeleteForever { ids } => {
                let targets: Vec<String> = ids
                    .into_iter()
                    .filter(|id| self.data.notes.iter().any(|n| &n.id == id))
                    .collect();
                if targets.is_empty() {
                    self.dialog_error = Some("Nothing to delete.".into());
                    cx.notify();
                    return;
                }
                self.delete_notes_forever(targets, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
            }
            DialogState::MoveNotes { ids, mode } => {
                let valid_books: HashSet<String> =
                    self.data.notebooks.iter().map(|b| b.id.clone()).collect();
                let target = self.dialog_target.clone();
                if !valid_books.contains(&target) {
                    self.dialog_error = Some("Choose a notebook.".into());
                    cx.notify();
                    return;
                }
                let targets: Vec<String> = ids
                    .into_iter()
                    .filter(|id| {
                        self.data.notes.iter().any(|n| {
                            &n.id == id
                                && !n.isTemplate
                                && n.deletedAt.is_some() == (mode == MoveMode::Restore)
                        })
                    })
                    .collect();
                if targets.is_empty() {
                    self.dialog_error = Some("Nothing to move.".into());
                    cx.notify();
                    return;
                }
                match mode {
                    MoveMode::Move => {
                        self.move_notes_to_book(targets, &target, window, cx)
                    }
                    MoveMode::Restore => {
                        self.restore_notes(targets, Some(target), window, cx)
                    }
                }
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
            }
            DialogState::ImportBackup { data, .. } => {
                self.data = *data;
                self.persist();
                self.view = View::All;
                self.search.clear();
                self.search_global = true;
                let first = self
                    .data
                    .notes
                    .iter()
                    .find(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .map(|n| n.id.clone());
                self.select_note(first, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
                self.push_toast("Backup restored", ToastKind::Success, cx);
            }
            DialogState::ResetDemo => {
                self.data = data::seed_data();
                self.persist();
                self.view = View::All;
                self.search.clear();
                self.search_global = true;
                let first = self
                    .data
                    .notes
                    .iter()
                    .find(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .map(|n| n.id.clone());
                self.select_note(first, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
                self.push_toast("Workspace reset to demo content", ToastKind::Success, cx);
            }
        }
    }

    pub(super) fn restore_focus_after_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let title_focus = self.title_editor.read(cx).focus_handle_ref().clone();
        let trashed = self
            .selected_note_id
            .as_ref()
            .and_then(|id| self.data.notes.iter().find(|n| &n.id == id))
            .map(|n| n.deletedAt.is_some())
            .unwrap_or(true);
        window.focus(if trashed { &title_focus } else { &body_focus }, cx);
    }

    // The final flag indicates whether the confirmation button is enabled.
    pub(super) fn dialog_meta(&self, dialog: &DialogState) -> (String, String, LucideIcon, String, bool, bool) {
        match dialog {
            DialogState::NewNotebook { parent_id } => {
                let subtitle = match parent_id {
                    Some(pid) => format!("Inside {}", notebook_path(&self.data, pid)),
                    None => "At the top level of your sidebar".to_string(),
                };
                (
                    "New Notebook".into(),
                    subtitle,
                    LucideIcon::FolderPlus,
                    "Create Notebook".into(),
                    false,
                    !self.dialog_name.trim().is_empty(),
                )
            }
            DialogState::RenameNotebook { id } => {
                let name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| &b.id == id)
                    .map(|b| b.name.clone())
                    .unwrap_or_else(|| "Notebook".into());
                (
                    "Rename Notebook".into(),
                    name,
                    LucideIcon::Pencil,
                    "Save Changes".into(),
                    false,
                    !self.dialog_name.trim().is_empty(),
                )
            }
            DialogState::DeleteNotebook { id } => {
                let name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| &b.id == id)
                    .map(|b| b.name.clone())
                    .unwrap_or_else(|| "notebook".into());
                (
                    format!("Delete “{name}”?"),
                    String::new(),
                    LucideIcon::Trash2,
                    "Delete Notebook".into(),
                    true,
                    true,
                )
            }
            DialogState::NewTag => (
                "New Tag".into(),
                String::new(),
                LucideIcon::Hash,
                "Create Tag".into(),
                false,
                !clean_tag_name(&self.dialog_name).is_empty(),
            ),
            DialogState::ManageTags => (
                "Manage Tags".into(),
                "Rename, delete, or create tags.".into(),
                LucideIcon::Hash,
                "Done".into(),
                false,
                true,
            ),
            DialogState::RenameTag { id } => {
                let name = self
                    .data
                    .tags
                    .iter()
                    .find(|t| &t.id == id)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "Tag".into());
                (
                    "Edit Tag".into(),
                    name,
                    LucideIcon::Pencil,
                    "Save Changes".into(),
                    false,
                    !clean_tag_name(&self.dialog_name).is_empty(),
                )
            }
            DialogState::DeleteTag { id } => {
                let name = self
                    .data
                    .tags
                    .iter()
                    .find(|t| &t.id == id)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "tag".into());
                (
                    format!("Delete tag “{name}”?"),
                    String::new(),
                    LucideIcon::Trash2,
                    "Delete Tag".into(),
                    true,
                    true,
                )
            }
            DialogState::EmptyTrash => (
                "Empty Trash?".into(),
                String::new(),
                LucideIcon::Trash2,
                "Empty Trash".into(),
                true,
                true,
            ),
            DialogState::DeleteForever { ids } => {
                let (title, label) = if ids.len() == 1 {
                    ("Delete Note Permanently?".to_string(), "Delete Permanently".to_string())
                } else {
                    (
                        format!("Delete {} Notes Permanently?", ids.len()),
                        format!("Delete {} Notes", ids.len()),
                    )
                };
                (title, String::new(), LucideIcon::TriangleAlert, label, true, true)
            }
            DialogState::MoveNotes { ids, mode } => {
                let count = ids.len();
                let title = match mode {
                    MoveMode::Move => {
                        if count == 1 {
                            "Move Note to Notebook".to_string()
                        } else {
                            format!("Move {count} Notes")
                        }
                    }
                    MoveMode::Restore => {
                        if count == 1 {
                            "Restore Note to Notebook".to_string()
                        } else {
                            format!("Restore {count} Notes")
                        }
                    }
                };
                let label = match mode {
                    MoveMode::Move => {
                        if count == 1 {
                            "Move Note".to_string()
                        } else {
                            format!("Move {count} Notes")
                        }
                    }
                    MoveMode::Restore => {
                        if count == 1 {
                            "Restore Note".to_string()
                        } else {
                            format!("Restore {count} Notes")
                        }
                    }
                };
                (
                    title,
                    if ids.is_empty() {
                        String::new()
                    } else {
                        format!("Choose a destination for {}", self.summarize_titles(ids))
                    },
                    LucideIcon::FolderInput,
                    label,
                    false,
                    !ids.is_empty() && !self.dialog_target.is_empty(),
                )
            }
            DialogState::ResetDemo => (
                "Reset Workspace to Demo Content?".into(),
                String::new(),
                LucideIcon::RotateCcw,
                "Reset Workspace".into(),
                true,
                true,
            ),
            DialogState::ImportBackup { path, .. } => (
                "Restore This Backup?".into(),
                path.clone(),
                LucideIcon::Database,
                "Restore Backup".into(),
                true,
                true,
            ),
        }
    }

    pub(super) fn summarize_titles(&self, ids: &[String]) -> String {
        let names: Vec<String> = ids
            .iter()
            .take(3)
            .map(|id| format!("“{}”", self.note_title_for(id)))
            .collect();
        if ids.len() <= 3 {
            names.join(", ")
        } else {
            format!("{} and {} more", names.join(", "), ids.len() - 3)
        }
    }

    pub(super) fn dialog_input(
        &self,
        id: &'static str,
        _placeholder: &str,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.dialog_editor.read(cx).is_focused(window);
        let editor = self.dialog_editor.clone();
        div()
            .id(id)
            .on_click(cx.listener(|this, _, window, cx| {
                let focus = this.dialog_editor.read(cx).focus_handle_ref().clone();
                window.focus(&focus, cx);
            }))
            .flex()
            .items_center()
            .w_full()
            .min_w(px(0.))
            .h(px(32.))
            .px(px(10.))
            .rounded(px(7.))
            .bg(theme.input())
            .border_1()
            .border_color(if focused {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .overflow_hidden()
            .child(div().w_full().min_w(px(0.)).h(px(20.)).overflow_hidden().child(editor))
            .into_any_element()
    }

    pub(super) fn dialog_icon_picker(
        &self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut grid = div()
            .id("dialog-icon-grid")
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .p(px(6.))
            .rounded(px(9.))
            .bg(theme.code())
            .border_1()
            .border_color(theme.border_subtle());
        for choice in NOTEBOOK_ICON_KEYS {
            let active = choice.key == self.dialog_icon;
            let key = choice.key;
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("dialog-icon-{key}")))
                    .size(px(30.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if active {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(icon_color(notebook_icon(key), 16., if active { theme.accent_text() } else { theme.text_2() }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_icon = key.to_string();
                        cx.notify();
                    })),
            );
        }
        grid.into_any_element()
    }

    pub(super) fn dialog_color_picker(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut grid = div()
            .id("dialog-color-grid")
            .flex()
            .flex_wrap()
            .gap(px(9.))
            .p(px(2.));
        for (_, value) in TAG_COLORS {
            let active = value == self.dialog_color;
            let value = value.to_string();
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("dialog-color-{value}")))
                    .size(px(26.))
                    .rounded_full()
                    .bg(parse_hex_color(&value).unwrap_or(theme.accent()))
                    .border_1()
                    .border_color(if active {
                        theme.text()
                    } else {
                        theme.border_subtle()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(if active {
                        lucide(LucideIcon::Check)
                            .size(px(13.))
                            .text_color(rgba(0xFFFFFFFF))
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_color = value.clone();
                        cx.notify();
                    })),
            );
        }
        grid.into_any_element()
    }

    pub(super) fn dialog_book_list(
        &self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = div()
            .id("dialog-book-list")
            .flex()
            .flex_col()
            .gap(px(1.))
            .p(px(4.))
            .rounded(px(9.))
            .bg(theme.code())
            .border_1()
            .border_color(theme.border_subtle())
            .overflow_y_scroll()
            .max_h(px(270.));
        for (depth, nb) in self.books_flat() {
            let selected = self.dialog_target == nb.id;
            let path = if depth > 0 {
                notebook_path(&self.data, &nb.id)
                    .rsplit_once(" / ")
                    .map(|(parent, _)| parent.to_string())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let id = nb.id.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("dialog-book-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .pl(px(8. + depth as f32 * 14.))
                    .bg(if selected {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(
                        div()
                            .size(px(13.))
                            .rounded_full()
                            .border_1()
                            .border_color(if selected { theme.accent() } else { theme.border_strong() })
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(if selected {
                                lucide(LucideIcon::Check)
                                    .size(px(10.))
                                    .text_color(theme.text_2())
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(lucide(nb_icon(nb)).size(px(14.)).text_color(theme.text_2()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .text_size(px(12.5))
                            .text_color(theme.text())
                            .child(nb.name.clone()),
                    )
                    .child(if path.is_empty() {
                        div()
                    } else {
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.text_3())
                            .child(path)
                    })
                    .child(if selected {
                        div()
                    } else {
                        div()
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_target = id.clone();
                        this.dialog_error = None;
                        cx.notify();
                    })),
            );
        }
        list.into_any_element()
    }

    pub(super) fn dialog_body(
        &self,
        dialog: &DialogState,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let error = |theme: &Theme| -> Option<Div> {
            self.dialog_error
                .as_ref()
                .map(|msg| {
                    div()
                        .text_size(px(12.))
                        .text_color(theme.danger_text())
                        .child(msg.clone())
                })
        };
        match dialog {
            DialogState::NewNotebook { .. } | DialogState::RenameNotebook { .. } => {
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("NAME"),
                            )
                            .child(self.dialog_input(
                                "dialog-name-input",
                                "e.g. Reading list",
                                theme,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("ICON"),
                            )
                            .child(self.dialog_icon_picker(theme, cx)),
                    );
                if let Some(err) = error(theme) {
                    body = body.child(err);
                }
                body.into_any_element()
            }
            DialogState::ManageTags => {
                let mut list = div().flex().flex_col().gap(px(4.));
                if self.data.tags.is_empty() {
                    list = list.child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_3())
                            .child("No tags yet — create one to get started."),
                    );
                } else {
                    for tag in &self.data.tags {
                        let count = self
                            .data
                            .notes
                            .iter()
                            .filter(|n| n.tags.contains(&tag.id))
                            .count();
                        let rename_id = tag.id.clone();
                        let delete_id = tag.id.clone();
                        let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
                        list = list.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .px(px(8.))
                                .py(px(6.))
                                .rounded(px(6.))
                                .bg(theme.hover())
                                .child(
                                    div()
                                        .w(px(9.))
                                        .h(px(9.))
                                        .rounded_full()
                                        .bg(color),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .text_ellipsis()
                                        .text_size(px(12.5))
                                        .text_color(theme.text())
                                        .child(tag.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(theme.text_3())
                                        .child(count.to_string()),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "manage-tag-rename-{}",
                                            rename_id
                                        )))
                                        .px(px(8.))
                                        .h(px(24.))
                                        .rounded(px(5.))
                                        .text_size(px(11.))
                                        .text_color(theme.text_2())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(theme.hover_strong()))
                                        .child("Rename")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_dialog(
                                                DialogState::RenameTag {
                                                    id: rename_id.clone(),
                                                },
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "manage-tag-delete-{}",
                                            delete_id
                                        )))
                                        .px(px(8.))
                                        .h(px(24.))
                                        .rounded(px(5.))
                                        .text_size(px(11.))
                                        .text_color(theme.danger_text())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(theme.danger_soft()))
                                        .child("Delete")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_dialog(
                                                DialogState::DeleteTag {
                                                    id: delete_id.clone(),
                                                },
                                                window,
                                                cx,
                                            );
                                        })),
                                ),
                        );
                    }
                }
                list.child(
                    div()
                        .id("manage-tag-new")
                        .px(px(10.))
                        .h(px(28.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .text_size(px(12.))
                        .text_color(theme.accent_text())
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.hover()))
                        .child("+ New Tag…")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_dialog(DialogState::NewTag, window, cx);
                        })),
                )
                .into_any_element()
            }
            DialogState::NewTag | DialogState::RenameTag { .. } => {
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("NAME"),
                            )
                            .child(self.dialog_input(
                                "dialog-tag-name-input",
                                "e.g. research",
                                theme,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("COLOR"),
                            )
                            .child(self.dialog_color_picker(theme, cx)),
                    );
                if let Some(err) = error(theme) {
                    body = body.child(err);
                }
                body.into_any_element()
            }
            DialogState::DeleteNotebook { id } => {
                let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == id) else {
                    return div().into_any_element();
                };
                let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
                let child_count = ids.len().saturating_sub(1);
                let note_count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| !n.isTemplate && ids.contains(&n.bookId))
                    .count();
                let template_count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| n.isTemplate && ids.contains(&n.bookId))
                    .count();
                let remaining: Vec<&data::Notebook> = self
                    .data
                    .notebooks
                    .iter()
                    .filter(|b| !ids.contains(&b.id))
                    .collect();
                let fallback: Option<String> = nb
                    .parentId
                    .as_deref()
                    .filter(|p| remaining.iter().any(|b| b.id == *p))
                    .map(|p| p.to_string())
                    .or_else(|| remaining.iter().find(|b| b.parentId.is_none()).map(|b| b.id.clone()))
                    .or_else(|| remaining.first().map(|b| b.id.clone()));
                let fallback_name = fallback
                    .and_then(|f| {
                        self.data
                            .notebooks
                            .iter()
                            .find(|b| b.id == f)
                            .map(|b| b.name.clone())
                    })
                    .unwrap_or_else(|| "a notebook".into());
                let mut text = String::new();
                if child_count > 0 {
                    text.push_str(&format!(
                        "This also deletes {child_count} nested {}. ",
                        if child_count == 1 { "notebook" } else { "notebooks" }
                    ));
                }
                if note_count > 0 {
                    text.push_str(&format!(
                        "Its {note_count} {} will not be deleted — they move to “{fallback_name}”.",
                        if note_count == 1 { "note" } else { "notes" }
                    ));
                } else {
                    text.push_str("The notebook is empty, so no notes are affected.");
                }
                if template_count > 0 {
                    text.push_str(&format!(
                        " {} custom {} will move to the default notebook.",
                        template_count,
                        if template_count == 1 { "template" } else { "templates" }
                    ));
                }
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(text)
                    .into_any_element()
            }
            DialogState::DeleteTag { id } => {
                let count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| !n.isTemplate && n.tags.iter().any(|t| t == id))
                    .count();
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(format!(
                        "The tag is removed from {} {}. The notes themselves are kept.",
                        count,
                        if count == 1 { "note" } else { "notes" }
                    ))
                    .into_any_element()
            }
            DialogState::EmptyTrash => {
                let count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                    .count();
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(format!(
                        "All {count} note{} in Trash will be deleted permanently. This cannot be undone.",
                        if count == 1 { "" } else { "s" }
                    ))
                    .into_any_element()
            }
            DialogState::DeleteForever { ids } => {
                let targets: Vec<String> = ids
                    .iter()
                    .filter(|id| self.data.notes.iter().any(|n| &n.id == *id))
                    .cloned()
                    .collect();
                let count = targets.len();
                let text = if count == 1 {
                    format!(
                        "“{}” will be gone for good. This cannot be undone.",
                        self.note_title_for(&ids[0])
                    )
                } else {
                    format!(
                        "These {count} notes will be gone for good. This cannot be undone."
                    )
                };
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .text_color(theme.text_2())
                            .child(text),
                    );
                if count > 1 {
                    let mut list = div()
                        .id("dialog-note-list")
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .px(px(12.))
                        .py(px(8.))
                        .max_h(px(140.))
                        .overflow_y_scroll()
                        .rounded(px(8.))
                        .bg(theme.code())
                        .border_1()
                        .border_color(theme.border_subtle())
                        .text_size(px(12.5))
                        .line_height(relative(1.6))
                        .text_color(theme.text_2());
                    for (i, id) in targets.iter().take(6).enumerate() {
                        let title = self.note_title_for(id);
                        list = list.child(
                            div().child(title)
                                .id(SharedString::from(format!("dialog-target-note-{i}"))),
                        );
                    }
                    if count > 6 {
                        list = list.child(
                            div()
                                .text_color(theme.text_3())
                                .child(format!("…and {} more", count - 6)),
                        );
                    }
                    body = body.child(list);
                }
                body.into_any_element()
            }
            DialogState::MoveNotes { ids, mode } => {
                let count = ids.len();
                let list = self.dialog_book_list(theme, cx);
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(list);
                let target_name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| b.id == self.dialog_target)
                    .map(|b| notebook_path(&self.data, &b.id))
                    .unwrap_or_else(|| "notebook".into());
                if *mode == MoveMode::Move {
                    body = body.child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(format!(
                                "The notes will be filed under “{target_name}”."
                            )),
                        );
                } else {
                    body = body.child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(format!(
                                "{count} {} selected. Choose where they should live.",
                                if count == 1 { "note is" } else { "notes are" }
                            )),
                        );
                }
                body.into_any_element()
            }
            DialogState::ImportBackup { data, path } => {
                let live = data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .count();
                let templates = data
                    .notes
                    .iter()
                    .filter(|n| n.isTemplate && n.deletedAt.is_none())
                    .count();
                let trashed = data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                    .count();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .text_color(theme.text_2())
                            .child(
                                "This replaces everything currently in your workspace — notebooks, tags, notes, templates and preferences — with the contents of:",
                            ),
                    )
                    .child(
                        div()
                            .id("backup-file")
                            .w_full()
                            .px(px(10.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .bg(theme.code())
                            .border_1()
                            .border_color(theme.border_subtle())
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(path.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{live} notes")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{templates} templates")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{trashed} in Trash")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{} notebooks", data.notebooks.len())),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{} tags", data.tags.len())),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(
                                "A backup of the current data file is kept automatically as data.backup.json before it is overwritten.",
                            ),
                    )
                    .into_any_element()
            }
            DialogState::ResetDemo => div()
                .text_size(px(13.))
                .line_height(relative(1.6))
                .text_color(theme.text_2())
                .child(
                    "Every notebook, tag, note and custom template in this workspace will be replaced by the original sample content. Your preferences are reset too. This cannot be undone.",
                )
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_submits_a_dialog_from_its_text_editor() {
        let mut keymap = gpui::Keymap::default();
        keymap.add_bindings(editor::key_bindings());
        keymap.add_bindings([submit_dialog_binding()]);
        let key = gpui::Keystroke::parse("enter").unwrap();
        let editor = gpui::KeyContext::parse("Editor").unwrap();
        let dialog = gpui::KeyContext::parse("Dialog").unwrap();

        let (bindings, _) =
            keymap.bindings_for_input(std::slice::from_ref(&key), &[dialog, editor.clone()]);
        assert_eq!(bindings.len(), 1);
        assert!(bindings[0].action().partial_eq(&SubmitDialog));

        let (bindings, _) = keymap.bindings_for_input(&[key], &[editor]);
        assert!(bindings[0].action().partial_eq(&editor::Newline));
    }
}
