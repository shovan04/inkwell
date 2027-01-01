use super::*;

impl InkwellShell {
    pub(super) fn render_empty_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        let in_trash = self.view == View::Trash;
        div()
            .flex_1()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .p(px(40.))
            .child(
                div()
                    .size(px(72.))
                    .mb(px(10.))
                    .rounded(px(20.))
                    .bg(theme.hover())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        lucide(LucideIcon::FileText)
                            .size(px(34.))
                            .text_color(theme.text_3()),
                    ),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text())
                    .child(if in_trash { "Nothing selected" } else { "No note open" }),
            )
            .child(
                div()
                    .max_w(px(380.))
                    .text_center()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(if in_trash {
                        "Pick a note from Trash to read it, restore it, or delete it permanently."
                    } else {
                        "Create a new note, pick a template, or press the shortcut below to jump to any note with Telescope."
                    }),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(!in_trash, |el| {
                        el.child(
                            div()
                                .id("empty-new-note")
                                .h(px(32.))
                                .px(px(13.))
                                .rounded(px(7.))
                                .bg(theme.accent())
                                .text_color(theme.accent_contrast())
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                .child(icon_color(LucideIcon::SquarePen, 14., theme.accent_contrast()))
                                .child("New Note")
                                .child(
                                    div()
                                        .px(px(5.))
                                        .py(px(1.))
                                        .rounded(px(4.))
                                        .bg(rgba(0x00000026))
                                        .text_size(px(10.5))
                                        .child("⌘N"),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.create_note(window, cx);
                                })),
                        )
                    })
                    .child(
                        div()
                            .id("empty-palette")
                            .h(px(32.))
                            .px(px(13.))
                            .rounded(px(7.))
                            .bg(theme.hover())
                            .text_color(theme.text())
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .child("Telescope")
                            .child(
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .bg(theme.hover_strong())
                                    .text_size(px(10.5))
                                    .child("⌘K"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_palette(&TogglePalette, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_trash_banner(&self, note: &Note, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let deleted = note
            .deletedAt
            .map(|ts| format!(" · deleted {}", format_datetime(ts)))
            .unwrap_or_default();
        let note_id = note.id.clone();
        let note_id_restore = note.id.clone();
        let note_id_confirm = note.id.clone();
        let mut banner = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(8.))
            .pl(px(32.))
            .pr(px(14.))
            .py(px(7.))
            .bg(theme.warning_soft())
            .border_b_1()
            .border_color(Theme::alpha(theme.warning, 0.24))
            .text_size(px(12.))
            .text_color(theme.text())
            .child(
                lucide(LucideIcon::TriangleAlert)
                    .size(px(14.))
                    .text_color(theme.warning()),
            )
            .child(format!(
                "This note is in Trash{deleted}. Restore it to edit."
            ))
            .child(div().flex_1())
            .child(
                div()
                    .id("banner-restore")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .bg(theme.hover())
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .child(icon_color(LucideIcon::RotateCcw, 13., theme.text()))
                    .child("Restore")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.restore_note(&note_id, None, window, cx);
                    })),
            )
            .child(
                div()
                    .id("banner-restore-to")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_2())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(icon_color(LucideIcon::FolderInput, 13., theme.text_2()))
                    .child("Restore to…")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_dialog(
                            DialogState::MoveNotes {
                                ids: vec![note_id_restore.clone()],
                                mode: MoveMode::Restore,
                            },
                            window,
                            cx,
                        );
                    })),
            )
            .child(
                div()
                    .id("banner-delete")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.danger_text())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.danger_soft()))
                    .child(icon_color(LucideIcon::Trash2, 13., theme.danger_text()))
                    .child("Delete…")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_dialog(DialogState::DeleteForever { ids: vec![note_id_confirm.clone()] }, window, cx);
                        cx.notify();
                    })),
            );
        banner = banner.h(px(40.));
        banner
    }

    pub(super) fn seg_button(
        &self,
        index: usize,
        icon: LucideIcon,
        mode: EditorMode,
        theme: &Theme,
        window: &Window,
        focus: &FocusHandle,
        bottom_left: (f32, f32),
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let active = self.editor_mode == mode;
        let label = match mode {
            EditorMode::Edit => "Editor",
            EditorMode::Split => "Split View",
            EditorMode::Preview => "Preview",
        };
        let show_focus_label = window.last_input_was_keyboard() && focus.is_focused(window);
        div()
            .id(("seg-btn", index))
            .aria_label(label)
            .track_focus(focus)
            .tab_stop(true)
            .tooltip(icon_tooltip(theme, label))
            .w(px(28.))
            .h(px(24.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .bg(if active {
                theme.elevated()
            } else {
                rgba(0x00000000)
            })
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover()))
            .child(icon_color(icon, 14., if active { theme.text() } else { theme.text_3() }))
            .when(show_focus_label, |el| {
                el.child(focus_icon_tooltip(theme, label, bottom_left))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_editor_mode(mode, window, cx);
            }))
    }

    pub(super) fn toolbar_button(
        &self,
        id: (&'static str, usize),
        label: &'static str,
        icon: LucideIcon,
        icon_size: f32,
        theme: &Theme,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .aria_label(label)
            .tooltip(icon_tooltip(theme, label))
            .w(px(27.))
            .h(px(26.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_2())
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
            .child(icon_color(icon, icon_size, theme.text_2()))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
            }))
    }

    pub(super) fn render_format_toolbar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let sep = || {
            div()
                .w(px(1.))
                .h(px(16.))
                .mx(px(4.))
                .bg(theme.border_subtle())
        };
        let mut bar = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(2.))
            .gap_y(px(4.))
            .pl(px(20.))
            .pr(px(16.))
            .pb(px(8.))
            .child(
                self.toolbar_button(
                    ("tb-undo", 0),
                    "Undo",
                    LucideIcon::Undo2,
                    15.,
                    theme,
                    |this, window, cx| {
                        this.body_editor.update(cx, |ed, cx| ed.undo_action(window, cx));
                    },
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-redo", 1),
                    "Redo",
                    LucideIcon::Redo2,
                    15.,
                    theme,
                    |this, window, cx| {
                        this.body_editor.update(cx, |ed, cx| ed.redo_action(window, cx));
                    },
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-bold", 2),
                    "Bold",
                    LucideIcon::Bold,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Bold, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-italic", 3),
                    "Italic",
                    LucideIcon::Italic,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Italic, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-strike", 4),
                    "Strikethrough",
                    LucideIcon::Strikethrough,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Strike, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-code", 5),
                    "Inline Code",
                    LucideIcon::Code,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Code, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-h1", 6),
                    "Heading 1",
                    LucideIcon::Heading1,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H1, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-h2", 7),
                    "Heading 2",
                    LucideIcon::Heading2,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H2, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-h3", 8),
                    "Heading 3",
                    LucideIcon::Heading3,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H3, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-ul", 9),
                    "Bulleted List",
                    LucideIcon::List,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Ul, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-ol", 10),
                    "Numbered List",
                    LucideIcon::ListOrdered,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Ol, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-task", 11),
                    "Task List",
                    LucideIcon::ListTodo,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Task, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-quote", 12),
                    "Block Quote",
                    LucideIcon::Quote,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Quote, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-codeblock", 13),
                    "Code Block",
                    LucideIcon::SquareCode,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::CodeBlock, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-link", 14),
                    "Insert Link",
                    LucideIcon::Link,
                    15.,
                    theme,
                    |this, window, cx| this.open_link_picker(window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-hr", 15),
                    "Horizontal Rule",
                    LucideIcon::Minus,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Hr, window, cx),
                    cx,
                ),
            );
        let _ = &mut bar;
        bar
    }

    pub(super) fn apply_format(&mut self, kind: FormatKind, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.body_editor.read(cx).focus_handle_ref().clone();
        self.body_editor.update(cx, |ed, cx| {
            ed.apply_format(kind, window, cx);
        });
        window.focus(&focus, cx);
    }

    pub(super) fn render_editor(
        &mut self,
        blocks: &[Block],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.scroll_caret_into_view(cx);
        let theme = self.current_theme();
        let editor_leftmost =
            !self.distraction_free && !self.data.settings.sidebarVisible && !self.data.settings.noteListVisible;
        let editor_strip = !window.is_fullscreen() && !window.is_simple_fullscreen();
        let Some(note) = self.selected_note().cloned() else {
            let empty = div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .bg(theme.editor())
                .relative()
                .flex()
                .flex_col()
                .child(if editor_strip {
                    self.chrome_strip(theme.editor(), cx)
                } else {
                    div()
                })
                .child(self.render_empty_editor(cx));
            return empty.into_any_element();
        };
        let note_id = note.id.clone();
        let more_id = note_id.clone();
        let book_menu_id = note_id.clone();
        let status_menu_id = note_id.clone();
        let read_only = note.deletedAt.is_some();
        let show_toolbar = self.data.settings.showToolbar && !read_only && self.editor_mode != EditorMode::Preview;
        let title_focused = self.title_editor.read(cx).is_focused(window);
        let row_right = window.viewport_size().width.as_f32() - 14.;
        let more_x = row_right - 28.;
        let seg_x = more_x - 8. - 90.;
        let pin_x = seg_x - 8. - 28.;
        let seg_bottom_left = |i: usize| (seg_x + 2. + i as f32 * 29., 35.);
        let pin_bottom_left = (pin_x, 37.);
        let more_bottom_left = (more_x, 37.);
        let pin_show_focus = window.last_input_was_keyboard() && self.pin_focus.is_focused(window);
        let more_show_focus = window.last_input_was_keyboard() && self.more_focus.is_focused(window);

        let mut section = div()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .bg(theme.editor())
            .flex()
            .flex_col();

        if read_only {
            if editor_leftmost && editor_strip && cfg!(target_os = "macos") {
                section = section.child(self.chrome_strip(theme.editor(), cx));
            }
            section = section.child(self.render_trash_banner(&note, &theme, cx));
        }

        // Header: title row.
        let mut title_row = div()
            .flex_none()
            .relative()
            .h(px(46.))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(header_left_padding(window, editor_leftmost, 32.))
            .pr(px(14.))
            .child(self.header_drag(theme.editor(), cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(32.))
                    .px(px(6.))
                    .rounded(px(6.))
                    .when(title_focused, |el| el.bg(theme.accent_soft()))
                    .child(self.title_editor.clone()),
            );
        if !read_only {
            let pinned = note.pinned;
            let pin_label = if pinned { "Unpin Note" } else { "Pin Note" };
            title_row = title_row.child(
                div()
                    .id("pin-btn")
                    .aria_label(pin_label)
                    .track_focus(&self.pin_focus)
                    .tab_stop(true)
                    .tooltip(icon_tooltip(&theme, pin_label))
                    .size(px(28.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if pinned {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if pinned {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(icon_color(LucideIcon::Pin, 16., if pinned { theme.accent_text() } else { theme.text_2() }))
                    .when(pin_show_focus, |el| {
                        el.child(focus_icon_tooltip(&theme, pin_label, pin_bottom_left))
                    })
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.toggle_pin(cx);
                    })),
            );
        }
        let segmented = div()
            .flex()
            .items_center()
            .gap(px(1.))
            .h(px(28.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(theme.hover())
            .child(self.seg_button(0, LucideIcon::SquarePen, EditorMode::Edit, &theme, window, &self.mode_focus[0], seg_bottom_left(0), cx))
            .child(self.seg_button(1, LucideIcon::Columns2, EditorMode::Split, &theme, window, &self.mode_focus[1], seg_bottom_left(1), cx))
            .child(self.seg_button(2, LucideIcon::Eye, EditorMode::Preview, &theme, window, &self.mode_focus[2], seg_bottom_left(2), cx));
        title_row = title_row.child(segmented).child(
            div()
                .id("note-more-btn")
                .aria_label("More Note Actions")
                .track_focus(&self.more_focus)
                .tab_stop(true)
                .tooltip(icon_tooltip(&theme, "More Note Actions"))
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_2())
                .cursor_pointer()
                .hover(|s| s.bg(theme.hover()))
                .child(icon_color(LucideIcon::Ellipsis, 17., theme.text_2()))
                .when(more_show_focus, |el| {
                    el.child(focus_icon_tooltip(&theme, "More Note Actions", more_bottom_left))
                })
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.open_note_more_menu(&more_id, event.position(), window, cx);
                })),
        );
        section = section.child(title_row);

        // Meta row.
        let book_label = notebook_path(&self.data, &note.bookId);
        let book_icon = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == note.bookId)
            .map(nb_icon)
            .unwrap_or(LucideIcon::Inbox);
        let status_dot = status_color(&theme, &note.status);
        let mut meta_row = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(3.))
            .gap_y(px(4.))
            .pl(px(26.))
            .pr(px(14.))
            .pb(px(6.))
            .min_h(px(30.));
        if read_only {
            meta_row = meta_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .child(icon_color(book_icon, 14., theme.text_2()))
                    .child(book_label),
            );
        } else {
            meta_row = meta_row.child(
                div()
                    .id("meta-notebook")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(icon_color(book_icon, 14., theme.text_2()))
                    .child(book_label)
                    .child(lucide(LucideIcon::ChevronDown).size(px(12.)).text_color(theme.text_3()))
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_notebook_meta_menu(&book_menu_id, event.position(), window, cx);
                    })),
            );
            meta_row = meta_row.child(
                div()
                    .id("meta-status")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(status_dot))
                    .child(status_label(&note.status))
                    .child(lucide(LucideIcon::ChevronDown).size(px(12.)).text_color(theme.text_3()))
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_status_menu(&status_menu_id, event.position(), window, cx);
                    })),
            );
            meta_row = meta_row.child(self.render_tag_editor(&note, &theme, cx));
        }
        meta_row = meta_row.child(div().flex_1());
        if read_only {
            meta_row = meta_row.child(
                div()
                    .text_size(px(12.))
                    .italic()
                    .text_color(theme.text_3())
                    .child("Read-only while in Trash"),
            );
        }
        section = section.child(meta_row);

        if show_toolbar {
            section = section.child(self.render_format_toolbar(&theme, cx));
        }

        // Content: editor and/or preview.
        let editor_col = || {
            div()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .h_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(
                    div()
                        .id("editor-scroll")
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .track_scroll(&self.editor_scroll)
                        .pl(px(12.))
                        .pr(px(26.))
                        .pt(px(10.))
                        .pb(px(80.))
                        .child(self.body_editor.clone()),
                )
        };
        let preview_blocks = blocks;
        let interactive = !read_only;
        let split = self.editor_mode == EditorMode::Split;
        let mut preview_col = || {
            let mut tasks = 0usize;
            let children = self.render_blocks(
                preview_blocks,
                &theme,
                theme.text(),
                interactive,
                split,
                cx,
                &mut tasks,
            );
            div().flex_1().min_w(px(0.)).min_h(px(0.)).h_full().overflow_hidden().bg(theme.editor()).child(
                div().id("preview-scroll").size_full().overflow_y_scroll()
                    .track_scroll(&self.preview_scroll).flex().flex_col()
                    .pt(px(if split { 12. } else { 18. })).pb(px(96.))
                    .children(children.into_iter().map(|child| {
                        div().w_full().max_w(px(780.)).mx_auto()
                            .px(if split { px(16.) } else { px(36.) })
                            .child(child)
                    })),
            )
        };

        let content = div()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .flex()
            .overflow_hidden();
        let content = match self.editor_mode {
            EditorMode::Edit => content.child(editor_col()),
            EditorMode::Split => content
                .child(editor_col())
                .child(
                    div()
                        .w(px(1.))
                        .flex_shrink_0()
                        .bg(theme.border_subtle()),
                )
                .child(preview_col()),
            EditorMode::Preview => content.child(preview_col()),
        };
        section = section.child(content);

        // Status bar.
        let words = preview::strip_markdown(&note.body)
            .split_whitespace()
            .count();
        let chars = note.body.chars().count();
        let mode_label = match self.editor_mode {
            EditorMode::Edit => "Markdown",
            EditorMode::Split => "Side-by-side",
            EditorMode::Preview => "Preview",
        };
        let mut status = div()
            .flex_none()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(16.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .bg(theme.editor())
            .text_size(px(11.))
            .text_color(theme.text_3())
            .overflow_hidden()
            .child(format!(
                "{mode_label}{}",
                if read_only { " · read-only" } else { "" }
            ));
        if self.editor_mode != EditorMode::Preview {
            let (line, col, selected) = self.body_editor.read(cx).cursor_info();
            let mut cursor = format!("Ln {line}, Col {col}");
            if selected > 0 {
                cursor.push_str(&format!(" · {selected} selected"));
            }
            status = status.child(cursor);
        }
        status = status.child(div().flex_1())
            .child(format!("{words} {}", if words == 1 { "word" } else { "words" }))
            .child(format!("{chars} chars"));
        section = section.child(status);

        if self.find_open {
            section = section.child(self.render_find_bar(&note, &theme, cx));
        }

        section.into_any_element()
    }

    pub(super) fn toggle_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find_open {
            self.find_open = false;
            self.find_query.clear();
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
            cx.notify();
            return;
        }
        if self.selected_note().is_none() {
            return;
        }
        let initial = {
            let editor = self.body_editor.read(cx);
            let selection = editor.selection();
            if selection.is_empty() {
                None
            } else {
                Some(editor.content()[selection].to_string())
            }
        };
        self.find_query = initial.filter(|q| !q.is_empty()).unwrap_or_default();
        self.find_open = true;
        let focus = self.find_focus.clone();
        window.focus(&focus, cx);
        if !self.find_query.is_empty() {
            self.run_find(window, cx);
        }
        cx.notify();
    }

    pub(super) fn run_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find_query.is_empty() {
            return;
        }
        let query = self.find_query.clone();
        self.body_editor
            .update(cx, |ed, cx| ed.find_next(&query, window, cx));
    }

    pub(super) fn find_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => {
                self.find_open = false;
                self.find_query.clear();
                let focus = self.body_editor.read(cx).focus_handle_ref().clone();
                window.focus(&focus, cx);
                cx.notify();
                cx.stop_propagation();
            }
            "enter" | "return" | "\r" => {
                self.run_find(window, cx);
                cx.stop_propagation();
            }
            "backspace" | "delete" => {
                self.find_query.pop();
                self.run_find(window, cx);
                cx.notify();
                cx.stop_propagation();
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.find_query.push_str(text);
                    self.run_find(window, cx);
                    cx.notify();
                    cx.stop_propagation();
                }
            }
        }
    }

    pub(super) fn render_find_bar(
        &self,
        note: &Note,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let query = self.find_query.clone();
        let lower = note.body.to_lowercase();
        let needle = query.to_lowercase();
        let total = if needle.is_empty() {
            0
        } else {
            lower.matches(&needle).count()
        };
        let selection = self.body_editor.read(cx).selection();
        let current = if needle.is_empty() || total == 0 {
            0
        } else {
            let before = lower[..selection.start.min(lower.len())].matches(&needle).count();
            before + 1
        };
        let query_display = if query.is_empty() {
            "Find in note".to_string()
        } else {
            query.clone()
        };
        div()
            .absolute()
            .top(px(8.))
            .right(px(14.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(6.))
            .h(px(32.))
            .rounded(px(8.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border())
            .shadow_sm()
            .child(
                div()
                    .id("find-input")
                    .track_focus(&self.find_focus)
                    .on_key_down(cx.listener(|this, event, window, cx| {
                        this.find_key_down(event, window, cx)
                    }))
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.focus(&this.find_focus, cx);
                        cx.notify();
                    }))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .h(px(24.))
                    .rounded(px(5.))
                    .bg(theme.input())
                    .child(lucide(LucideIcon::Search).size(px(13.)).text_color(theme.text_3()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.))
                            .text_color(if query.is_empty() { theme.text_3() } else { theme.text() })
                            .child(query_display),
                    )
                    .when(total > 0, |el| {
                        el.child(
                            div()
                                .id("find-count")
                                .text_size(px(11.))
                                .text_color(theme.text_3())
                                .child(format!("{}/{}", current.min(total), total)),
                        )
                    })
                    .child(
                        div()
                            .id("find-close")
                            .size(px(20.))
                            .rounded(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()))
                            .child(icon_color(LucideIcon::X, 12., theme.text_3()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.find_open = false;
                                this.find_query.clear();
                                let focus = this.body_editor.read(cx).focus_handle_ref().clone();
                                window.focus(&focus, cx);
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn render_tag_editor(
        &self,
        note: &Note,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let note_id = note.id.clone();
        let attached: Vec<data::Tag> = note
            .tags
            .iter()
            .filter_map(|id| self.data.tags.iter().find(|t| &t.id == id).cloned())
            .collect();
        let mut row = div()
            .relative()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(3.));
        for tag in &attached {
            let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
            let tag_id = tag.id.clone();
            let name = tag.name.clone();
            let remove_note = note_id.clone();
            row = row.child(
                div()
                    .h(px(22.))
                    .pl(px(8.))
                    .pr(px(3.))
                    .rounded(px(6.))
                    .bg(color)
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(0xFFFFFFFF))
                    .child(name)
                    .child(
                        div()
                            .id(SharedString::from(format!("tag-remove-{}", tag.id)))
                            .size(px(15.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0x00000044)))
                            .child(lucide(LucideIcon::X).size(px(11.)).text_color(rgba(0xFFFFFFCC)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.remove_tag_from_note(&remove_note, &tag_id, window, cx);
                            })),
                    ),
            );
        }
        row = row.child(
            div()
                .id("meta-add-tag")
                .flex()
                .items_center()
                .gap(px(5.))
                .h(px(24.))
                .px(px(7.))
                .rounded(px(6.))
                .text_size(px(12.))
                .text_color(theme.text_2())
                .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                .child(icon_color(LucideIcon::Plus, 13., theme.text_2()))
                .when(note.tags.is_empty(), |el| el.child("Tag"))
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.open_tag_popover_at(event.position(), window, cx);
                })),
        );
        let mut editor = div().relative().child(row);
        if self.tag_popover_open && self.selected_note_id.as_deref() == Some(note.id.as_str()) {
            let pos = self.tag_popover_pos;
            let popover = self.render_tag_popover(theme, cx);
            editor = editor.child(
                deferred(anchored()
                    .position(pos)
                    .offset(point(px(0.), px(8.)))
                    .child(popover))
                .with_priority(1),
            );
        }
        editor.into_any_element()
    }

    pub(super) fn render_tag_popover(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let tags = self.tag_popover_tags();
        let can_create = self.tag_popover_can_create();
        let active = self.tag_popover_active.min((tags.len() + usize::from(can_create)).saturating_sub(1));
        let mut popover = div()
            .id("tag-popover")
            .key_context("TagPicker")
            .capture_key_down(cx.listener(Self::tag_popover_key_down))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_tag_popover(cx)))
            .flex()
            .flex_col()
            .gap(px(1.))
            .w(px(264.))
            .p(px(6.))
            .rounded(px(10.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border_strong())
            .shadow_lg()
            .occlude();
        popover = popover.child(
            div().id("tag-popover-input").h(px(30.)).px(px(8.))
                .flex().items_center().rounded(px(6.)).bg(theme.input())
                .border_1().border_color(theme.border_subtle())
                .child(div().w_full().h(px(20.)).child(self.tag_editor.clone()))
        );
        if tags.is_empty() && !can_create {
            popover = popover.child(
                div()
                    .px(px(8.))
                    .py(px(8.))
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child(if self.tag_popover_query.trim().is_empty() {
                        "No more tags — type to create one".to_string()
                    } else {
                        "Tag already added".to_string()
                    }),
            );
        }
        for (i, tag) in tags.iter().enumerate() {
            let selected = i == active;
            let id = tag.id.clone();
            popover = popover.child(
                div()
                    .id(SharedString::from(format!("tag-popover-item-{i}")))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(if selected {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(12.5))
                    .text_color(theme.text())
                    .child(
                        div()
                            .w(px(9.))
                            .h(px(9.))
                            .rounded_full()
                            .bg(parse_hex_color(&tag.color).unwrap_or(theme.accent())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .child(tag.name.clone()),
                    )
                    .child(if selected {
                        lucide(LucideIcon::Check)
                            .size(px(13.))
                            .text_color(theme.accent_text())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let note_id = this.selected_note_id.clone().unwrap_or_default();
                        this.add_tag_to_note(&note_id, &id);
                        this.close_tag_popover(cx);
                        let focus = this.body_editor.read(cx).focus_handle_ref().clone();
                        window.focus(&focus, cx);
                    })),
            );
        }
        if can_create {
            let query = clean_tag_name(&self.tag_popover_query);
            let index = tags.len();
            popover = popover.child(
                div()
                    .id(SharedString::from(format!("tag-popover-create-{index}")))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(if index == active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(12.5))
                    .text_color(theme.text())
                    .child(
                        lucide(LucideIcon::Plus)
                            .size(px(13.))
                            .text_color(theme.accent_text()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .child(format!("Create “{query}”")),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.commit_tag_popover(window, cx);
                    })),
            );
            popover = popover.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(5.))
                    .px(px(4.))
                    .py(px(3.))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.text_3())
                            .child("Create with color"),
                    ),
            );
            for (_, value) in TAG_COLORS {
                let color = value.to_string();
                let name = query.clone();
                popover = popover.child(
                    div()
                        .id(SharedString::from(format!("tag-popover-swatch-{color}")))
                        .size(px(18.))
                        .rounded_full()
                        .bg(parse_hex_color(&color).unwrap_or(theme.accent()))
                        .border_1()
                        .border_color(theme.border_subtle())
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.hover_strong()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.commit_tag_popover_color(&name, &color, window, cx);
                        })),
                );
            }
        }
        popover = popover.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(4.))
                .py(px(4.))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_3())
                        .child("↵ add · esc close"),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.accent_text())
                        .id("tag-popover-manage")
                        .cursor_pointer()
                        .hover(|s| s.underline())
                        .child("Manage tags…")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_tag_popover(cx);
                            this.open_dialog(DialogState::NewTag, window, cx);
                        })),
                ),
        );
        popover.into_any_element()
    }
}
