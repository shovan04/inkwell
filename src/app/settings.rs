use super::*;
use std::{cell::Cell, rc::Rc};

fn shorten_data_path(path: &str) -> String {
    let parts: Vec<&str> = path
        .trim_matches('/')
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() <= 4 {
        return path.to_string();
    }
    let leading = if path.starts_with('/') { "/" } else { "" };
    format!(
        "{}{}/{}/...../{}/{}",
        leading,
        parts[0],
        parts[1],
        parts[parts.len() - 2],
        parts[parts.len() - 1]
    )
}

impl InkwellShell {
    pub(super) fn setting_row(&self, theme: &Theme, label: &str, control: impl IntoElement) -> Div {
        let description = match label {
            "Line numbers" => "Display the line-number gutter beside the editor.",
            "Line wrapping" => "Wrap long lines to fit the editor pane.",
            "Format toolbar" => "Show formatting actions above the editor.",
            "Spellcheck" => "Underline misspelled words while editing.",
            "Export backup" => "Save a complete JSON copy of your workspace.",
            "Import backup" => "Restore a workspace from a JSON backup.",
            "Import Markdown" => "Import individual Markdown files as notes.",
            "Import Folder" => "Import Markdown notes from a folder.",
            "Reset workspace" => "Replace the current workspace with the demo data.",
            "Editor font" => "Choose the typeface used in the Markdown editor.",
            "Font size" => "Adjust the editor text size.",
            "Line height" => "Adjust spacing between lines of editor text.",
            _ => "",
        };
        div().flex().items_center().justify_between().gap(px(16.)).px(px(14.)).py(px(12.))
            .rounded(px(8.)).bg(theme.elevated()).border_1().border_color(theme.border_subtle())
            .child(div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(4.))
                .child(div().text_size(px(13.)).text_color(theme.text()).child(label.to_string()))
                .when(!description.is_empty(), |el| el.child(div().text_size(px(11.5))
                    .text_color(theme.text_3()).child(description))))
            .child(control)
    }

    pub(super) fn setting_button(
        &self,
        theme: &Theme,
        label: &str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let toggle = matches!(label, "On" | "Off");
        let enabled = label == "On";
        let button = div()
            .id(SharedString::from(format!("setting-btn-{}", label.replace(' ', "-"))))
            .flex_none().flex().items_center().justify_center()
            .cursor_pointer();
        let button = if toggle {
            button.w(px(34.)).h(px(20.)).px(px(3.)).rounded_full()
                .justify_between()
                .bg(if enabled { theme.accent() } else { theme.hover_strong() })
                .child(div().size(px(14.)).rounded_full()
                    .bg(if enabled { theme.accent_contrast() } else { theme.text_2() })
                    .when(enabled, |el| el.ml(px(14.))))
        } else {
            button.h(px(28.)).px(px(10.)).rounded(px(6.))
                .bg(theme.hover()).text_size(px(12.)).text_color(theme.text())
                .hover(|s| s.bg(theme.hover_strong())).child(label.to_string())
        };
        button.on_click(cx.listener(move |this, _event: &gpui::ClickEvent, window, cx| {
            on_click(this, window, cx);
        }))
    }

    fn setting_dropdown(
        &self,
        theme: &Theme,
        name: &'static str,
        selected: String,
        entries: Vec<MenuEntry>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const BUTTON_HEIGHT: f32 = 28.;
        const BUTTON_PADDING: f32 = 10.;
        let anchor = Rc::new(Cell::new(None));
        let layout_anchor = anchor.clone();
        div()
            .on_children_prepainted(move |bounds, _, _| {
                layout_anchor.set(bounds.first().map(|label| {
                    point(
                        label.origin.x - px(BUTTON_PADDING),
                        label.center().y + px(BUTTON_HEIGHT / 2.),
                    )
                }));
            })
            .id(name)
            .role(gpui::Role::Button)
            .aria_label(format!("{name}: {selected}"))
            .focusable()
            .tab_stop(true)
            .flex_none()
            .h(px(BUTTON_HEIGHT))
            .px(px(BUTTON_PADDING))
            .gap(px(6.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .bg(theme.hover())
            .hover(|s| s.bg(theme.hover_strong()))
            .focus_visible(|s| s.bg(theme.hover_strong()))
            .text_size(px(12.))
            .text_color(theme.text())
            .cursor_pointer()
            .child(div().child(selected))
            .child(icon_color(LucideIcon::ChevronDown, 12., theme.text_2()))
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                this.open_menu_at(
                    entries.clone(),
                    anchor.get().unwrap_or_else(|| event.position()),
                    window,
                    cx,
                );
                this.menu_active = entries.iter().position(|entry| {
                    matches!(entry, MenuEntry::Item { checked: true, .. })
                });
            }))
            .into_any_element()
    }

    fn backup_interval_dropdown(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.data.settings.backupIntervalMinutes;
        let mut intervals = vec![10, 30, 60];
        if !intervals.contains(&selected) {
            intervals.push(selected);
            intervals.sort_unstable();
        }
        let entries = intervals.into_iter().map(|minutes| {
            menu_check(format!("{minutes} min"), None, None, selected == minutes,
                MenuAction::SetBackupInterval(minutes))
        }).collect();
        self.setting_dropdown(theme, "Backup interval", format!("{selected} min"), entries, cx)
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
            .child(div().h(px(54.)).rounded(px(5.)).overflow_hidden().bg(theme.editor())
                .flex().child(div().w(px(28.)).h_full().bg(theme.sidebar()))
                .child(div().w(px(32.)).h_full().bg(theme.list()))
                .child(div().flex_1().px(px(5.)).py(px(8.)).flex().flex_col().gap(px(4.))
                    .child(div().h(px(3.)).w(px(28.)).rounded_full().bg(theme.accent()))
                    .child(div().h(px(2.)).w_full().bg(theme.text_3()))
                    .child(div().h(px(2.)).w(px(23.)).bg(theme.text_3()))))
            .child(div().flex().items_center().justify_between()
                .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text()).child(name))
                .child(if active { icon_color(LucideIcon::Check, 14., theme.accent_text()) }
                    else { icon_color(if dark { LucideIcon::Moon } else { LucideIcon::Sun }, 12., theme.text_3()) }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_theme(&id, window, cx);
            }))
    }

    fn format_local_time(ms: i64) -> String {
        let Ok(dt) = time::OffsetDateTime::from_unix_timestamp(ms / 1000) else {
            return "Unknown".to_string();
        };
        let offset = time::UtcOffset::local_offset_at(dt).unwrap_or_else(|_| time::UtcOffset::UTC);
        let dt = dt.to_offset(offset);
        let (hour, ampm) = match dt.hour() {
            0 => (12, "AM"),
            1..=11 => (dt.hour(), "AM"),
            12 => (12, "PM"),
            _ => (dt.hour() - 12, "PM"),
        };
        format!(
            "{} {}, {} at {}:{:02} {}",
            dt.month(),
            dt.day(),
            dt.year(),
            hour,
            dt.minute(),
            ampm
        )
    }

    fn data_section(&self, theme: &Theme, title: &str, children: Vec<AnyElement>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(0.))
            .child(
                div()
                    .px(px(2.))
                    .pb(px(6.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_2())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border_subtle())
                    .rounded(px(9.))
                    .overflow_hidden()
                    .children(children),
            )
            .into_any_element()
    }

    fn data_row(&self, theme: &Theme, label: &str, control: impl IntoElement) -> AnyElement {
        let description = match label {
            "Export backup" => "Save a complete JSON copy of your workspace.",
            "Import backup" => "Restore a workspace from a JSON backup.",
            "Import Markdown" => "Import individual Markdown files as notes.",
            "Import Folder" => "Import Markdown notes from a folder.",
            "Reset workspace" => "Replace the current workspace with the demo data.",
            _ => "",
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(14.))
            .py(px(12.))
            .border_b_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child(label.to_string()),
                    )
                    .when(!description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme.text_3())
                                .child(description),
                        )
                    }),
            )
            .child(control)
            .into_any_element()
    }

    fn backup_controls(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let enabled = self.data.settings.automaticBackups;
        let (status_text, status_color) = if let Some(error) = &self.backup_error {
            (
                format!("Backup failed · {error}"),
                theme.danger_text(),
            )
        } else if let Some(time) = self.last_backup {
            (
                format!("Last snapshot · {}", Self::format_local_time(time)),
                theme.text_2(),
            )
        } else {
            ("No snapshots yet".to_string(), theme.text_3())
        };
        let status = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .max_w(px(360.))
                    .text_size(px(11.5))
                    .text_color(status_color)
                    .child(status_text),
            )
            .child(self.primary_button(theme, "Back up now", |this, _, cx| this.make_snapshot(cx), cx));
        div().flex().flex_col().gap(px(6.))
            .child(self.setting_row(theme, "Automatic backups", self.setting_button(
                theme, if enabled { "On" } else { "Off" },
                |this, _, cx| {
                    this.data.settings.automaticBackups = !this.data.settings.automaticBackups;
                    this.persist();
                    this.check_automatic_backup(cx);
                    cx.notify();
                }, cx)))
            .child(self.setting_row(theme, "Backup interval", self.backup_interval_dropdown(theme, cx)))
            .child(self.setting_row(theme, "Snapshot status", status))
            .child(div().px(px(4.)).text_size(px(11.)).text_color(theme.text_3())
                .child("Snapshots run while Inkwell is open. Keeps 24 recent snapshots and 7 daily copies."))
            .into_any_element()
    }

    fn path_control(
        &self,
        theme: &Theme,
        path: String,
        copy_label: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copy = self.copy_path_button(theme, path.clone(), copy_label, "Path copied", cx);
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_1()
            .min_w(px(120.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_size(px(11.))
                    .font_family("Menlo")
                    .text_color(theme.text_3())
                    .child(path),
            )
            .child(copy)
            .into_any_element()
    }

    fn copy_path_button(
        &self,
        theme: &Theme,
        full_path: String,
        label: &'static str,
        feedback: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id(label)
            .role(gpui::Role::Button)
            .flex_none()
            .size(px(24.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_3())
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
            .focusable()
            .tab_stop(true)
            .focus_visible(|s| s.bg(theme.hover()))
            .aria_label(label)
            .tooltip(icon_tooltip(theme, label))
            .child(icon_color(LucideIcon::Copy, 13., theme.text_3()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.copy_text_to_clipboard(full_path.clone(), feedback, cx);
            }))
            .into_any_element()
    }

    fn data_file_control(
        &self,
        theme: &Theme,
        full_path: String,
        feedback: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let display = shorten_data_path(&full_path);
        let copy = self.copy_path_button(theme, full_path, "Copy data file path", feedback, cx);
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_1()
            .min_w(px(160.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_size(px(11.))
                    .font_family("Menlo")
                    .text_color(theme.text_3())
                    .child(display),
            )
            .child(copy)
            .into_any_element()
    }

    fn setting_row_wrap(
        &self,
        theme: &Theme,
        label: &str,
        control: impl IntoElement,
    ) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(14.))
            .py(px(12.))
            .rounded(px(8.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child(label.to_string()),
                    ),
            )
            .child(control)
    }

    fn primary_button(
        &self,
        theme: &Theme,
        label: &str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(SharedString::from(format!("data-primary-{}", label.replace(' ', "-"))))
            .h(px(28.))
            .px(px(11.))
            .rounded(px(6.))
            .bg(theme.accent())
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(0xFFFFFFFF))
            .cursor_pointer()
            .hover(|s| s.opacity(0.92))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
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
                    "Note List",
                    self.setting_button(
                        theme,
                        if self.data.settings.noteListVisible {
                            "Hide note list"
                        } else {
                            "Show note list"
                        },
                        |this, window, cx| {
                            this.data.settings.noteListVisible =
                                !this.data.settings.noteListVisible;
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
                .child(div().pt(px(8.)).text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text()).child("Automatic backup"))
                .child(self.backup_controls(theme, cx))
                .child(self.setting_row_wrap(
                    theme,
                    "Data file",
                    self.data_file_control(
                        theme,
                        crate::persist::data_path().display().to_string(),
                        "Copied",
                        cx,
                    ),
                ))
                .into_any_element(),
            SettingsTab::Appearance => {
                let themes = theme::themes();
                let mut page = div().flex().flex_col().gap(px(14.))
                    .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child("Color theme"))
                    .child(div().text_size(px(12.)).text_color(theme.text_3())
                        .child("Choose a theme to apply it immediately."));
                for (dark, title) in [(true, "Dark themes"), (false, "Light themes")] {
                    let mut grid = div().flex().flex_wrap().gap(px(10.));
                    for t in themes.iter().filter(|t| t.is_dark() == dark) {
                        grid = grid.child(self.theme_button(t, t.id == self.data.settings.themeId, cx));
                    }
                    page = page.child(div().flex().flex_col().gap(px(8.))
                        .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_2()).child(title)).child(grid));
                }
                page.into_any_element()
            }
            SettingsTab::Editing => {
                let font_label = match self.data.settings.editorFont.as_str() {
                    "sans" => "Sans",
                    "serif" => "Serif",
                    _ => "Mono",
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
                    .gap(px(8.))
                    .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child("Default view"))
                    .child(div().text_size(px(12.)).text_color(theme.text_3()).child("Choose how the editor opens. Switch views any time from the editor header."))
                    .child(div().flex().gap(px(8.)).children(
                        [("edit", "Editor", "Markdown only"), ("split", "Side-by-side", "Editor + preview"), ("preview", "Preview", "Rendered only")]
                            .into_iter().map(|(mode, label, detail)| {
                                let active = self.data.settings.editorMode == mode;
                                div().id(SharedString::from(format!("default-view-{mode}"))).flex_1().min_w(px(0.)).px(px(12.)).py(px(12.))
                                    .rounded(px(8.)).border_1().border_color(if active { theme.accent() } else { theme.border() })
                                    .bg(if active { theme.accent_soft() } else { theme.code() }).cursor_pointer()
                                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child(label))
                                    .child(div().text_size(px(11.)).text_color(theme.text_3()).child(detail))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.data.settings.editorMode = mode.to_string();
                                        this.persist();
                                        cx.notify();
                                    }))
                            })
                    ))
                    .child(div().pt(px(12.)).text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child("Editor"))
                    .child(self.setting_row(
                        theme,
                        "Editor font",
                        self.setting_dropdown(
                            theme,
                            "Editor font",
                            font_label.into(),
                            [("sans", "Sans"), ("serif", "Serif"), ("mono", "Mono")]
                                .into_iter()
                                .map(|(value, label)| menu_check(label, None, None,
                                    self.data.settings.editorFont == value,
                                    MenuAction::SetEditorFont(value),
                                ))
                                .collect(),
                            cx,
                        ),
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
                        "Default status",
                        self.setting_dropdown(
                            theme,
                            "Default status",
                            default_label.into(),
                            [("none", "No status"), ("active", "Active"), ("onHold", "On Hold"), ("completed", "Completed"), ("dropped", "Dropped")]
                                .into_iter()
                                .map(|(value, label)| menu_check(label, None, None,
                                    self.data.settings.defaultStatus == value,
                                    MenuAction::SetDefaultStatus(value),
                                ))
                                .collect(),
                            cx,
                        ),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Sort order",
                        self.setting_dropdown(
                            theme,
                            "Sort order",
                            sort_label.into(),
                            [("updated", "Last updated"), ("created", "Created"), ("title", "Title")]
                                .into_iter()
                                .map(|(value, label)| menu_check(label, None, None,
                                    self.data.settings.sortOrder == value,
                                    MenuAction::SetSortOrder(value),
                                ))
                                .collect(),
                            cx,
                        ),
                    ))
                    .into_any_element()
            }
            SettingsTab::Keymap => {
                let rows: [(&str, &str, &str); 22] = [
                    ("⌘N", "Ctrl N", "New note"),
                    ("⌘⇧N", "Ctrl Shift N", "New notebook"),
                    ("⌘K", "Ctrl K", "Command palette"),
                    ("⌘T", "Ctrl T", "Template picker"),
                    ("⌘,", "Ctrl ,", "Settings"),
                    ("⌘/", "Ctrl /", "Toggle sidebar"),
                    ("⌘⇧D", "Ctrl Shift D", "Distraction-free"),
                    ("⌘1 / ⌘2 / ⌘3", "Ctrl 1 / 2 / 3", "All notes / Templates / Trash"),
                    ("⌃⌘F", "—", "Enter / exit full screen"),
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
                let mut page = div().flex().flex_col().gap(px(14.))
                    .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child("Keyboard shortcuts"))
                    .child(div().text_size(px(12.)).text_color(theme.text_3()).child("Reference for the shortcuts available in Inkwell."));
                for (title, indices) in [
                    ("Workspace", vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 19]),
                    ("Notes", vec![13, 14, 15, 16, 17, 18]),
                    ("Editor", vec![9, 10, 20, 21]),
                ] {
                    let mut group = div().flex().flex_col().rounded(px(9.)).overflow_hidden()
                        .bg(theme.elevated()).border_1().border_color(theme.border_subtle());
                    for index in indices {
                        let (mac, other, action) = rows[index];
                        let keys = if cfg!(target_os = "macos") { mac } else { other };
                        group = group.child(div().flex().items_center().justify_between().gap(px(12.))
                            .px(px(12.)).py(px(9.)).border_b_1().border_color(theme.border_subtle())
                            .child(div().text_size(px(13.)).text_color(theme.text()).child(action))
                            .child(div().px(px(7.)).py(px(3.)).rounded(px(5.)).bg(theme.hover())
                                .border_1().border_color(theme.border()).font_family("Menlo")
                                .text_size(px(11.)).text_color(theme.text_2()).child(keys)));
                    }
                    page = page.child(div().flex().flex_col().gap(px(7.))
                        .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_2()).child(title)).child(group));
                }
                page.into_any_element()
            }
            SettingsTab::Data => {
                let data_path = crate::persist::data_path().display().to_string();
                let backup_path = crate::persist::backup_path().display().to_string();
                let snapshot_dir = crate::persist::backup_directory().display().to_string();
                let export_button = self.setting_button(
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
                .into_any_element();
                let import_button = self.setting_button(
                    theme,
                    "Import Backup…",
                    |this, window, cx| this.import_backup_dialog(window, cx),
                    cx,
                )
                .into_any_element();
                let backup_card = self.data_section(
                    theme,
                    "Backup",
                    vec![
                        self.data_row(
                            theme,
                            "Automatic backups",
                            self.setting_button(
                                theme,
                                if self.data.settings.automaticBackups {
                                    "On"
                                } else {
                                    "Off"
                                },
                                |this, _, cx| {
                                    this.data.settings.automaticBackups =
                                        !this.data.settings.automaticBackups;
                                    this.persist();
                                    this.check_automatic_backup(cx);
                                    cx.notify();
                                },
                                cx,
                            )
                            .into_any_element(),
                        ),
                        self.data_row(
                            theme,
                            "Backup interval",
                            self.backup_interval_dropdown(theme, cx),
                        ),
                        self.data_row(
                            theme,
                            "Snapshot status",
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .max_w(px(380.))
                                        .text_size(px(11.5))
                                        .text_color({
                                            if self.backup_error.is_some() {
                                                theme.danger_text()
                                            } else if self.last_backup.is_some() {
                                                theme.text_2()
                                            } else {
                                                theme.text_3()
                                            }
                                        })
                                        .child({
                                            if let Some(error) = &self.backup_error {
                                                format!("Backup failed · {error}")
                                            } else if let Some(time) = self.last_backup {
                                                format!(
                                                    "Last snapshot · {}",
                                                    Self::format_local_time(time)
                                                )
                                            } else {
                                                "No snapshots yet".to_string()
                                            }
                                        }),
                                )
                                .child(self.primary_button(
                                    theme,
                                    "Back up now",
                                    |this, _, cx| this.make_snapshot(cx),
                                    cx,
                                )),
                        ),
                        div()
                            .px(px(14.))
                            .py(px(10.))
                            .text_size(px(11.))
                            .text_color(theme.text_3())
                            .child("Snapshots run while Inkwell is open. Keeps 24 recent snapshots and 7 daily copies.")
                            .into_any_element(),
                        self.data_row(theme, "Export backup", export_button),
                        self.data_row(theme, "Import backup", import_button),
                    ],
                );
                let storage_card = self.data_section(
                    theme,
                    "Storage",
                    vec![
                        self.data_row(
                            theme,
                            "Data file",
                            self.data_file_control(theme, data_path, "Copied", cx),
                        ),
                        self.data_row(
                            theme,
                            "Snapshot folder",
                            self.path_control(theme, snapshot_dir, "Copy snapshot folder path", cx),
                        ),
                        self.data_row(
                            theme,
                            "First-save backup",
                            self.path_control(theme, backup_path, "Copy first-save backup path", cx),
                        ),
                    ],
                );
                let import_card = self.data_section(
                    theme,
                    "Import notes",
                    vec![
                        self.data_row(
                            theme,
                            "Import Markdown",
                            self.setting_button(
                                theme,
                                "Import Markdown files…",
                                |this, window, cx| this.import_markdown_files(window, cx),
                                cx,
                            )
                            .into_any_element(),
                        ),
                        self.data_row(
                            theme,
                            "Import Folder",
                            self.setting_button(
                                theme,
                                "Import Folder…",
                                |this, window, cx| this.import_markdown_folder(window, cx),
                                cx,
                            )
                            .into_any_element(),
                        ),
                    ],
                );
                let reset_card = self.data_section(
                    theme,
                    "Workspace",
                    vec![self.data_row(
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
                    )],
                );
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text()).child("Data & Backup"))
                    .child(div().text_size(px(12.)).text_color(theme.text_3())
                        .child("Manage local files, export a backup, or import notes."))
                    .child(backup_card)
                    .child(storage_card)
                    .child(import_card)
                    .child(reset_card)
                    .into_any_element()
            }
            SettingsTab::Plugins => div().flex().flex_col().gap(px(14.))
                .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text()).child("Plugins"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .p(px(16.))
                        .rounded(px(9.))
                        .bg(theme.elevated())
                        .border_1()
                        .border_color(theme.border_subtle())
                        .child(div().flex().items_center().gap(px(8.))
                            .child(icon_color(LucideIcon::Puzzle, 18., theme.accent_text()))
                            .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text()).child("No plugin manager in this build")))
                        .child(div().text_size(px(12.)).text_color(theme.text_2())
                            .child("Inkwell currently opens notes, notebooks, and templates without a plugin runtime."))
                        .child(div().text_size(px(12.)).text_color(theme.text_3())
                            .child("Plugin installation, the marketplace, and plugin APIs are not available yet. Nothing is downloaded or executed."))
                        .child(div().text_size(px(12.)).text_color(theme.text_3())
                            .child("Plugins can be added in a future release.")),
                )
                .into_any_element(),
            SettingsTab::About => div().flex().flex_col().gap(px(14.))
                .child(div().flex().items_center().gap(px(16.)).p(px(20.))
                    .rounded(px(12.)).bg(theme.elevated()).border_1().border_color(theme.border_subtle())
                    .child(div().size(px(56.)).rounded(px(14.)).overflow_hidden().bg(theme.accent_soft())
                        .child(gpui::img(std::sync::Arc::new(gpui::Image::from_bytes(
                            gpui::ImageFormat::Png,
                            include_bytes!("../../resources/inkwell.png").to_vec(),
                        )))
                            .w(px(56.)).h(px(56.)).object_fit(gpui::ObjectFit::Contain)))
                    .child(div().flex().flex_col().gap(px(4.))
                        .child(div().text_size(px(24.)).font_weight(FontWeight::BOLD)
                            .text_color(theme.text()).child("Inkwell"))
                        .child(div().text_size(px(12.)).text_color(theme.text_2())
                            .child("Your local-first Markdown notebook"))
                        .child(div().text_size(px(11.)).text_color(theme.accent_text())
                            .child(format!("Version {}", env!("CARGO_PKG_VERSION"))))))
                .child(div().flex().flex_col().gap(px(8.)).p(px(16.))
                    .rounded(px(10.)).bg(theme.elevated()).border_1().border_color(theme.border_subtle())
                    .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text()).child("Workspace"))
                    .child(div().text_size(px(12.)).text_color(theme.text_2())
                        .child(format!("{live} notes · {templates} templates · {} notebooks", self.data.notebooks.len())))
                    .child(div().text_size(px(11.)).font_family("Menlo").text_color(theme.text_3())
                        .child(crate::persist::data_path().display().to_string())))
                .child(div().text_size(px(12.)).text_color(theme.text_3())
                    .child("Built with Rust and GPUI. Notes are stored on this device."))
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
            SettingsTab::Plugins,
            SettingsTab::About,
        ];
        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for tab in tabs {
            let active = self.settings_tab == tab;
            let icon = match tab {
                SettingsTab::General => LucideIcon::SlidersHorizontal,
                SettingsTab::Appearance => LucideIcon::Palette,
                SettingsTab::Editing => LucideIcon::SquarePen,
                SettingsTab::Keymap => LucideIcon::Command,
                SettingsTab::Data => LucideIcon::Database,
                SettingsTab::Plugins => LucideIcon::Puzzle,
                SettingsTab::About => LucideIcon::Info,
            };
            tab_buttons.push(div().id(SharedString::from(format!("settings-tab-{}", tab.label())))
                .h(px(34.)).px(px(10.)).rounded(px(7.)).flex().items_center().gap(px(9.))
                .text_size(px(13.)).text_color(if active { theme.text() } else { theme.text_2() })
                .bg(if active { theme.accent_soft() } else { rgba(0x00000000) })
                .cursor_pointer().hover(|s| s.bg(theme.hover()))
                .child(icon_color(icon, 16., if active { theme.accent_text() } else { theme.text_3() }))
                .child(div().flex_1().child(tab.label()))
                .when(active, |el| el.child(icon_color(LucideIcon::ChevronRight, 13., theme.text_3())))
                .on_click(cx.listener(move |this, _, _, cx| this.set_settings_tab(tab, cx)))
                .into_any_element());
        }
        let content = self.render_settings_content(self.settings_tab, &theme, window, cx);
        let left = div().w(px(232.)).flex_none().h_full().bg(theme.sidebar())
            .flex().flex_col().px(px(10.)).pt(px(44.)).pb(px(14.)).gap(px(4.))
            .child(div().px(px(10.)).pb(px(16.)).text_size(px(19.))
                .font_weight(FontWeight::BOLD).text_color(theme.text()).child("Preferences"))
            .child(div().id("settings-navigation").flex_1().min_h(px(0.)).overflow_y_scroll().flex().flex_col()
                .gap(px(3.)).children(tab_buttons))
            .child(div().border_t_1().border_color(theme.border_subtle()).pt(px(10.))
                .px(px(8.)).text_size(px(11.)).text_color(theme.text_3()).child("esc  closes preferences"));
        let right = div().flex_1().min_w(px(0.)).h_full().flex().flex_col()
            .child(div().flex_none().h(px(46.)).px(px(20.)).flex().items_center().justify_between()
                .border_b_1().border_color(theme.border_subtle())
                .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text()).child(self.settings_tab.label()))
                .child(div().id("settings-close").size(px(28.)).rounded(px(6.)).flex().items_center()
                    .justify_center().cursor_pointer().hover(|s| s.bg(theme.hover()))
                    .child(icon_color(LucideIcon::X, 16., theme.text_2()))
                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)))))
            .child(div().id("settings-content").flex_1().min_h(px(0.)).overflow_y_scroll()
                .track_scroll(&self.settings_scroll)
                .child(div().w_full().max_w(px(760.)).mx_auto().px(px(24.)).py(px(24.)).child(content)));
        let chrome = if window.is_fullscreen() || window.is_simple_fullscreen() {
            div()
        } else {
            self.chrome_strip(rgba(0x00000000), cx)
                .absolute()
                .left(px(0.))
                .top(px(0.))
        };
        div().absolute().top(px(0.)).left(px(0.)).size_full().occlude()
            .flex().flex_col().bg(theme.editor()).track_focus(&self.settings_focus)
            .tab_group()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.close_settings(cx),
                    "tab" => {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(chrome)
            .child(div().flex_1().min_h(px(0.)).flex().flex_row().min_w(px(0.)).child(left).child(right))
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


    pub(super) fn set_sort_order(&mut self, order: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.sortOrder = order.to_string();
        self.refresh_editor_settings(window, cx);
    }

}

#[cfg(test)]
mod data_path_tests {
    use super::shorten_data_path;

    #[test]
    fn short_paths_are_unchanged() {
        assert_eq!(
            shorten_data_path("/Users/alex/data.json"),
            "/Users/alex/data.json"
        );
        assert_eq!(
            shorten_data_path("/Users/alex/Library/data.json"),
            "/Users/alex/Library/data.json"
        );
        assert_eq!(shorten_data_path("data.json"), "data.json");
    }

    #[test]
    fn long_paths_keep_first_two_and_last_two() {
        assert_eq!(
            shorten_data_path(
                "/Users/alex/Library/Application Support/Inkwell/data.json"
            ),
            "/Users/alex/...../Inkwell/data.json"
        );
    }

    #[test]
    fn long_relative_path_is_shortened_without_leading_slash() {
        assert_eq!(
            shorten_data_path("Library/Application/Support/Inkwell/data.json"),
            "Library/Application/...../Inkwell/data.json"
        );
    }

    #[test]
    fn four_components_are_unchanged() {
        assert_eq!(
            shorten_data_path("/Users/alex/Library/data.json"),
            "/Users/alex/Library/data.json"
        );
    }

    #[test]
    fn spaces_are_preserved_in_shortened_paths() {
        assert_eq!(
            shorten_data_path("/Users/alex/Library/Application Support/data.json"),
            "/Users/alex/...../Application Support/data.json"
        );
    }
}
