use super::*;

impl InkwellShell {
    pub(super) fn setting_row(&self, theme: &Theme, label: &str, control: impl IntoElement) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .py(px(10.))
            .border_b_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.text())
                    .child(label.to_string()),
            )
            .child(control)
    }

    pub(super) fn setting_button(
        &self,
        theme: &Theme,
        label: &str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(SharedString::from(format!("setting-btn-{}", label.replace(' ', "-"))))
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .gap(px(5.))
            .bg(theme.hover())
            .text_size(px(12.))
            .text_color(theme.text())
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover_strong()))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _event: &gpui::ClickEvent, window, cx| {
                on_click(this, window, cx);
            }))
    }

    pub(super) fn theme_button(
        &self,
        theme: &Theme,
        active: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = theme.id.clone();
        let name = theme.name.clone();
        let dark = theme.is_dark();
        div()
            .id(SharedString::from(format!("settings-theme-{id}")))
            .w(px(148.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(8.))
            .border_1()
            .border_color(if active {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .bg(if active {
                theme.accent_soft()
            } else {
                theme.code()
            })
            .cursor_pointer()
            .hover(|s| s.border_color(theme.accent()))
            .child(
                div()
                    .flex()
                    .gap(px(3.))
                    .child(
                        div()
                            .h(px(18.))
                            .flex_1()
                            .rounded(px(4.))
                            .bg(theme.sidebar),
                    )
                    .child(
                        div()
                            .h(px(18.))
                            .flex_1()
                            .rounded(px(4.))
                            .bg(theme.list),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text())
                            .child(name),
                    )
                    .child(
                        div()
                            .size(px(7.))
                            .rounded_full()
                            .bg(if dark { theme.text_2() } else { theme.accent() }),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_theme(&id, window, cx);
            }))
    }

    pub(super) fn render_settings_content(
        &self,
        tab: SettingsTab,
        theme: &Theme,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let live = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .count();
        let trashed = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .count();
        let templates = self
            .data
            .notes
            .iter()
            .filter(|n| n.isTemplate && n.deletedAt.is_none())
            .count();
        match tab {
            SettingsTab::General => div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(self.setting_row(
                    theme,
                    "Notes",
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child(format!(
                            "{live} active · {templates} templates · {trashed} in Trash"
                        )),
                ))
                .child(self.setting_row(
                    theme,
                    "Notebooks & tags",
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child(format!("{} notebooks · {} tags", self.data.notebooks.len(), self.data.tags.len())),
                ))
                .child(self.setting_row(
                    theme,
                    "Sidebar",
                    self.setting_button(
                        theme,
                        if self.data.settings.sidebarVisible {
                            "Hide sidebar"
                        } else {
                            "Show sidebar"
                        },
                        |this, window, cx| {
                            this.data.settings.sidebarVisible =
                                !this.data.settings.sidebarVisible;
                            this.refresh_editor_settings(window, cx);
                        },
                        cx,
                    )
                    .into_any_element(),
                ))
                .child(self.setting_row(
                    theme,
                    "Appearance",
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme.text_2())
                                .child(
                                    theme::find(&self.data.settings.themeId)
                                        .map(|t| t.name.clone())
                                        .unwrap_or_default(),
                                ),
                        )
                        .child(
                            self.setting_button(
                                theme,
                                "Toggle appearance",
                                |this, window, cx| this.toggle_appearance(window, cx),
                                cx,
                            )
                            .into_any_element(),
                        ),
                ))
                .child(self.setting_row(
                    theme,
                    "Data file",
                    div()
                        .text_size(px(11.))
                        .font_family("Menlo")
                        .text_color(theme.text_3())
                        .text_ellipsis()
                        .child(crate::persist::data_path().display().to_string()),
                ))
                .into_any_element(),
            SettingsTab::Appearance => {
                let themes = theme::themes();
                let mut grid = div()
                    .id("settings-theme-grid")
                    .flex()
                    .flex_wrap()
                    .gap(px(8.));
                for t in &themes {
                    let active = t.id == self.data.settings.themeId;
                    grid = grid.child(self.theme_button(t, active, cx));
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child("Theme"),
                    )
                    .child(grid)
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.5))
                            .text_color(theme.text_3())
                            .child(
                                "The theme applies immediately. The last used theme for each appearance is remembered.",
                            ),
                    )
                    .into_any_element()
            }
            SettingsTab::Editing => {
                let font_label = match self.data.settings.editorFont.as_str() {
                    "sans" => "Sans",
                    "serif" => "Serif",
                    _ => "Mono",
                };
                let mode_label = match self.data.settings.editorMode.as_str() {
                    "split" => "Split",
                    "preview" => "Preview",
                    _ => "Edit",
                };
                let default_label = match self.data.settings.defaultStatus.as_str() {
                    "active" => "Active",
                    "onHold" => "On Hold",
                    "completed" => "Completed",
                    "dropped" => "Dropped",
                    _ => "No status",
                };
                let sort_label = match self.data.settings.sortOrder.as_str() {
                    "created" => "Created",
                    "title" => "Title",
                    _ => "Last updated",
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.setting_row(
                        theme,
                        "Editor font",
                        self.setting_button(
                            theme,
                            font_label,
                            |this, window, cx| this.cycle_editor_font(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Font size",
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                self.setting_button(
                                    theme,
                                    "−",
                                    |this, window, cx| this.cycle_editor_size(-1, window, cx),
                                    cx,
                                )
                                .into_any_element(),
                            )
                            .child(
                                div()
                                    .min_w(px(28.))
                                    .text_center()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(self.data.settings.editorFontSize.to_string()),
                            )
                            .child(
                                self.setting_button(
                                    theme,
                                    "+",
                                    |this, window, cx| this.cycle_editor_size(1, window, cx),
                                    cx,
                                )
                                .into_any_element(),
                            ),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line height",
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                self.setting_button(
                                    theme,
                                    "−",
                                    |this, window, cx| {
                                        this.cycle_editor_line_height(-1, window, cx)
                                    },
                                    cx,
                                )
                                .into_any_element(),
                            )
                            .child(
                                div()
                                    .min_w(px(28.))
                                    .text_center()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!(
                                        "{:.1}",
                                        self.data.settings.editorLineHeight
                                    )),
                            )
                            .child(
                                self.setting_button(
                                    theme,
                                    "+",
                                    |this, window, cx| {
                                        this.cycle_editor_line_height(1, window, cx)
                                    },
                                    cx,
                                )
                                .into_any_element(),
                            ),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line numbers",
                        self.setting_button(
                            theme,
                            if self.data.settings.showLineNumbers {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("showLineNumbers", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line wrapping",
                        self.setting_button(
                            theme,
                            if self.data.settings.lineWrapping {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("lineWrapping", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Format toolbar",
                        self.setting_button(
                            theme,
                            if self.data.settings.showToolbar {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("showToolbar", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Spellcheck",
                        self.setting_button(
                            theme,
                            if self.data.settings.spellcheck {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("spellcheck", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Default view",
                        self.setting_button(
                            theme,
                            mode_label,
                            |this, _window, cx| {
                                let mode = if this.data.settings.editorMode == "split" {
                                    "edit"
                                } else if this.data.settings.editorMode == "preview" {
                                    "split"
                                } else {
                                    "preview"
                                };
                                this.data.settings.editorMode = mode.to_string();
                                this.persist();
                                cx.notify();
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Default status",
                        self.setting_button(
                            theme,
                            default_label,
                            |this, window, cx| {
                                this.cycle_default_status(1, window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Sort order",
                        self.setting_button(
                            theme,
                            sort_label,
                            |this, window, cx| this.cycle_sort_order(1, window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .into_any_element()
            }
            SettingsTab::Keymap => {
                let rows: [(&str, &str, &str); 21] = [
                    ("⌘N", "Ctrl N", "New note"),
                    ("⌘⇧N", "Ctrl Shift N", "New notebook"),
                    ("⌘K", "Ctrl K", "Command palette"),
                    ("⌘T", "Ctrl T", "Template picker"),
                    ("⌘,", "Ctrl ,", "Settings"),
                    ("⌘/", "Ctrl /", "Toggle sidebar"),
                    ("⌘⇧D", "Ctrl Shift D", "Distraction-free"),
                    ("⌘1 / ⌘2 / ⌘3", "Ctrl 1 / 2 / 3", "All notes / Templates / Trash"),
                    ("⌘⇧F", "Ctrl Shift F", "Focus search"),
                    ("⌘E", "Ctrl E", "Preview"),
                    ("⌘P", "Ctrl P", "Split preview"),
                    ("⌘S", "Ctrl S", "Save workspace"),
                    ("⌥⌘L", "Ctrl Alt L", "Copy note link"),
                    ("⌘⇧P", "Ctrl Shift P", "Pin / unpin note"),
                    ("⌘D", "Ctrl D", "Duplicate note"),
                    ("⌘⌫", "Ctrl Backspace", "Move to Trash"),
                    ("⌥⌘⌫", "Ctrl Alt Backspace", "Delete permanently (Trash only)"),
                    ("⌘A", "Ctrl A", "Select all notes"),
                    ("⌘← / ⌘→", "Alt + ← / →", "Back / forward"),
                    ("⌘B / ⌘I / ⌘⇧X", "Ctrl B / I / Shift X", "Bold / italic / strikethrough"),
                    ("⌘⇧C / ⌥⌘C", "Ctrl Shift C / Alt Ctrl C", "Code / code block"),
                ];
                let mut list = div()
                    .id("settings-keymap")
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .overflow_y_scroll()
                    .max_h(px(380.));
                for (mac, other, action) in rows {
                    let keys = if cfg!(target_os = "macos") {
                        mac
                    } else {
                        other
                    };
                    list = list.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .py(px(6.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .font_family("Menlo")
                                    .text_size(px(11.))
                                    .text_color(theme.accent_text())
                                    .child(keys.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(action.to_string()),
                            ),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child("Keyboard shortcuts"),
                    )
                    .child(list)
                    .into_any_element()
            }
            SettingsTab::Data => {
                let data_path = crate::persist::data_path().display().to_string();
                let backup_path = crate::persist::backup_path().display().to_string();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_2())
                            .child("Backup and restore your workspace. Backups are JSON files next to the data file."),
                    )
                    .child(self.setting_row(
                        theme,
                        "Export backup",
                        self.setting_button(
                            theme,
                            "Export Backup…",
                            |this, _window, cx| {
                                match this.export_backup(cx) {
                                    Ok(Some(path)) => this.push_toast(
                                        format!("Backup exported: {path}"),
                                        ToastKind::Success,
                                        cx,
                                    ),
                                    Ok(None) => {}
                                    Err(err) => this.push_toast(
                                        format!("Export failed: {err}"),
                                        ToastKind::Error,
                                        cx,
                                    ),
                                }
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import backup",
                        self.setting_button(
                            theme,
                            "Import Backup…",
                            |this, window, cx| this.import_backup_dialog(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import Markdown",
                        self.setting_button(
                            theme,
                            "Import Markdown files…",
                            |this, window, cx| this.import_markdown_files(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import Folder",
                        self.setting_button(
                            theme,
                            "Import Folder…",
                            |this, window, cx| this.import_markdown_folder(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Data file",
                        div()
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(data_path),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Automatic backup",
                        div()
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(backup_path),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Reset workspace",
                        self.setting_button(
                            theme,
                            "Reset Workspace…",
                            |this, window, cx| {
                                this.open_dialog(DialogState::ResetDemo, window, cx);
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .into_any_element()
            }
            SettingsTab::About => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("Inkwell"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child("A completely native Rust/GPUI desktop notebook."),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_3())
                        .child("Version 0.1.0 · built with GPUI, pulldown-cmark and syntect."),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_family("Menlo")
                        .text_color(theme.text_3())
                        .child(crate::persist::data_path().display().to_string()),
                )
                .into_any_element(),
        }
    }

    pub(super) fn render_settings(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if !self.settings_open {
            return div();
        }
        let theme = self.current_theme();
        let tabs = [
            SettingsTab::General,
            SettingsTab::Appearance,
            SettingsTab::Editing,
            SettingsTab::Keymap,
            SettingsTab::Data,
            SettingsTab::About,
        ];
        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for tab in tabs {
            let active = self.settings_tab == tab;
            let id = tab.label();
            tab_buttons.push(
                div()
                    .id(SharedString::from(format!("settings-tab-{id}")))
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(6.))
                    .text_size(px(12.5))
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(if active { theme.text() } else { theme.text_2() })
                    .bg(if active { theme.active_neutral() } else { rgba(0x00000000) })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w(px(2.))
                                    .h(px(14.))
                                    .rounded(px(1.))
                                    .bg(if active {
                                        theme.accent()
                                    } else {
                                        rgba(0x00000000)
                                    }),
                            )
                            .child(tab.label()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_settings_tab(tab, cx);
                    }))
                    .into_any_element(),
            );
        }
        let content = self.render_settings_content(self.settings_tab, &theme, window, cx);
        let page_title = self.settings_tab.label();
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_settings(cx)))
            .child(
                div()
                    .id("settings-card")
                    .w(px(760.))
                    .max_w_full()
                    .h(px(560.))
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .track_focus(&self.settings_focus)
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        match event.keystroke.key.as_str() {
                            "escape" => this.close_settings(cx),
                            "up" | "left" => this.cycle_settings_tab(-1, cx),
                            "down" | "right" => this.cycle_settings_tab(1, cx),
                            _ => {}
                        }
                    }))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(14.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child(page_title),
                            )
                            .child(
                                div()
                                    .id("settings-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::X, 15., theme.text_3()))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h(px(0.))
                            .child(
                                div()
                                    .id("settings-tabs")
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .w(px(190.))
                                    .h_full()
                                    .px(px(10.))
                                    .py(px(12.))
                                    .overflow_y_scroll()
                                    .track_scroll(&self.settings_scroll)
                                    .children(tab_buttons),
                            )
                            .child(
                                div()
                                    .id("settings-content")
                                    .flex_1()
                                    .min_w(px(0.))
                                    .h_full()
                                    .overflow_y_scroll()
                                    .px(px(24.))
                                    .py(px(16.))
                                    .child(content),
                            ),
                    ),
            )
    }

    pub(super) fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        self.capture_overlay_focus(window, cx);
        self.settings_open = true;
        self.settings_scroll.scroll_to_item(0);
        let focus = self.settings_focus.clone();
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }

    pub(super) fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.overlay_focus_pending = true;
        cx.notify();
    }

    pub(super) fn set_settings_tab(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.settings_tab = tab;
        cx.notify();
    }

    pub(super) fn cycle_settings_tab(&mut self, delta: i32, cx: &mut Context<Self>) {
        let tabs = [
            SettingsTab::General,
            SettingsTab::Appearance,
            SettingsTab::Editing,
            SettingsTab::Keymap,
            SettingsTab::Data,
            SettingsTab::About,
        ];
        let index = tabs
            .iter()
            .position(|tab| *tab == self.settings_tab)
            .unwrap_or(0) as i32;
        let next = (index + delta).rem_euclid(tabs.len() as i32) as usize;
        self.set_settings_tab(tabs[next], cx);
    }

    pub(super) fn apply_theme(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(theme) = theme::find(id) else {
            return;
        };
        if theme.is_dark() {
            self.data.settings.lastThemeByAppearance.dark = id.to_string();
        } else {
            self.data.settings.lastThemeByAppearance.light = id.to_string();
        }
        self.data.settings.themeId = id.to_string();
        self.persist();
        self.refresh_editor_configs(window, cx);
        cx.notify();
    }

    pub(super) fn toggle_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current_dark = theme::find(&self.data.settings.themeId)
            .map(|t| t.is_dark())
            .unwrap_or(true);
        let target = if current_dark {
            self.data.settings.lastThemeByAppearance.light.clone()
        } else {
            self.data.settings.lastThemeByAppearance.dark.clone()
        };
        if !target.is_empty() {
            self.apply_theme(&target, window, cx);
        }
    }

    pub(super) fn refresh_editor_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.persist();
        self.refresh_editor_configs(window, cx);
        cx.notify();
    }

    pub(super) fn set_editor_font(&mut self, font: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorFont = font.to_string();
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn cycle_editor_font(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = match self.data.settings.editorFont.as_str() {
            "sans" => "serif",
            "serif" => "mono",
            _ => "sans",
        };
        self.set_editor_font(next, window, cx);
    }

    pub(super) fn set_editor_size(&mut self, size: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorFontSize = size.clamp(10, 24);
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn cycle_editor_size(&mut self, delta: i32, window: &mut Window, cx: &mut Context<Self>) {
        let size = self.data.settings.editorFontSize + delta as i64;
        self.set_editor_size(size, window, cx);
    }

    pub(super) fn set_editor_line_height(&mut self, line_height: f64, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorLineHeight = (line_height * 10.0).round() / 10.0;
        self.data.settings.editorLineHeight = self.data.settings.editorLineHeight.clamp(1.0, 2.5);
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn cycle_editor_line_height(
        &mut self,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lh = self.data.settings.editorLineHeight + delta as f64 * 0.1;
        self.set_editor_line_height(lh, window, cx);
    }

    pub(super) fn toggle_setting_flag(
        &mut self,
        flag: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match flag {
            "showLineNumbers" => self.data.settings.showLineNumbers = !self.data.settings.showLineNumbers,
            "lineWrapping" => self.data.settings.lineWrapping = !self.data.settings.lineWrapping,
            "showToolbar" => self.data.settings.showToolbar = !self.data.settings.showToolbar,
            "spellcheck" => self.data.settings.spellcheck = !self.data.settings.spellcheck,
            "sidebarVisible" => {
                self.data.settings.sidebarVisible = !self.data.settings.sidebarVisible
            }
            _ => {}
        }
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn set_default_status(&mut self, status: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.defaultStatus = status.to_string();
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn cycle_default_status(&mut self, direction: i32, window: &mut Window, cx: &mut Context<Self>) {
        let order = ["none", "active", "onHold", "completed", "dropped"];
        let current = self
            .data
            .settings
            .defaultStatus
            .as_str();
        let idx = order
            .iter()
            .position(|s| *s == current)
            .unwrap_or(0) as i32;
        let next = order[((idx + direction + order.len() as i32) % order.len() as i32) as usize];
        self.set_default_status(next, window, cx);
    }

    pub(super) fn set_sort_order(&mut self, order: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.sortOrder = order.to_string();
        self.refresh_editor_settings(window, cx);
    }

    pub(super) fn cycle_sort_order(&mut self, direction: i32, window: &mut Window, cx: &mut Context<Self>) {
        let order = ["updated", "created", "title"];
        let current = self.data.settings.sortOrder.as_str();
        let idx = order.iter().position(|s| *s == current).unwrap_or(0) as i32;
        let next = order[((idx + direction + order.len() as i32) % order.len() as i32) as usize];
        self.set_sort_order(next, window, cx);
    }
}
