use super::*;

impl InkwellShell {
    pub(super) fn note_row(
        &self,
        note: &Note,
        terms: &[String],
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let in_trash = note.deletedAt.is_some();
        let title = if note.title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            note.title.clone()
        };
        let is_selected = self.selected_ids.contains(&note.id);
        let is_active = self.selected_note_id.as_deref() == Some(note.id.as_str());
        let multi = self.selected_ids.len() > 1;
        let bg = if is_selected {
            if is_active && multi {
                theme.accent_soft()
            } else {
                theme.active_neutral()
            }
        } else {
            rgba(0x00000000)
        };
        let border = if is_active && multi {
            Theme::alpha(theme.accent, 0.4)
        } else {
            rgba(0x00000000)
        };
        let id = format!("note-{}", note.id);
        let note_id = note.id.clone();
        let plain = preview::strip_markdown(&note.body);
        let snippet = if plain.is_empty() {
            String::new()
        } else if !terms.is_empty() {
            search::excerpt_around(&plain, terms, 62)
        } else {
            let total = plain.chars().count();
            if total > 156 {
                format!("{}…", plain.chars().take(156).collect::<String>().trim_end())
            } else {
                plain.clone()
            }
        };
        let highlight_bg = Theme::alpha(theme.warning, 0.32);

        let title_el: AnyElement = if terms.is_empty()
            || search::highlight_ranges(&title, terms).is_empty()
        {
            title.clone().into_any_element()
        } else {
            highlighted_text(&title, terms, highlight_bg).into_any_element()
        };

        let status_dot_sm = status_color(&theme, &note.status);
        let mut title_row = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .min_w(px(0.));
        if note.status != "none" {
            title_row = title_row.child(
                div()
                    .w(px(7.))
                    .h(px(7.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(status_dot_sm),
            );
        }
        if note.pinned && !in_trash {
            title_row = title_row.child(
                lucide(LucideIcon::Pin)
                    .size(px(12.))
                    .text_color(theme.accent_text()),
            );
        }
        title_row = title_row.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text())
                .text_ellipsis()
                .child(title_el),
        );

        let date_ts = if in_trash {
            note.deletedAt.unwrap_or(note.updatedAt)
        } else {
            note.updatedAt
        };
        let mut meta = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(5.))
            .gap_y(px(3.))
            .text_size(px(11.))
            .text_color(theme.text_3())
            .child(
                div()
                    .flex_shrink_0()
                    .child(format_list_date(date_ts)),
            );
        if in_trash {
            let book_id = note
                .trashedFromBookId
                .as_deref()
                .unwrap_or(&note.bookId);
            let label = notebook_path(&self.data, book_id);
            meta = meta.child(format!("· {label}"));
            if let Some(deleted) = note.deletedAt {
                meta = meta.child(format!("· deleted {}", format_list_date(deleted)));
            }
        }
        let mut shown_tags = 0usize;
        for tag_id in &note.tags {
            if shown_tags >= 3 {
                break;
            }
            if let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id) {
                shown_tags += 1;
                let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
                meta = meta.child(
                    div()
                        .h(px(17.))
                        .px(px(6.))
                        .rounded_full()
                        .bg(color)
                        .flex()
                        .items_center()
                        .max_w(px(92.))
                        .overflow_hidden()
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(0xFFFFFFFF))
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(tag.name.clone()),
                );
            }
        }
        if note.tags.len() > shown_tags {
            meta = meta.child(format!("+{}", note.tags.len() - shown_tags));
        }

        let mut card = div()
            .id(id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pl(px(11.))
            .pr(px(10.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .hover(|s| s.bg(theme.hover()))
            .child(title_row)
            .child(meta);
        if !snippet.is_empty() {
            let snippet_el: AnyElement = if terms.is_empty()
                || search::highlight_ranges(&snippet, terms).is_empty()
            {
                snippet.clone().into_any_element()
            } else {
                highlighted_text(&snippet, terms, highlight_bg).into_any_element()
            };
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .line_height(relative(1.5))
                    .child(snippet_el),
            );
        }
        let menu_note_id = note_id.clone();
        let card = card.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                if event.button == MouseButton::Right {
                    this.open_note_context_menu(&menu_note_id, event.position, window, cx);
                }
            }),
        );
        let click_note_id = note_id.clone();
        card.on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            let modifiers = event.modifiers();
            let additive = modifiers.platform || modifiers.control;
            let range = modifiers.shift;
            this.select_note_click(&click_note_id, additive, range, window, cx);
            // Keep the list pane as the keyboard owner after picking a note so
            // list-scoped shortcuts (pin, duplicate, trash, delete) still run.
            window.focus(&this.list_focus, cx);
            cx.notify();
        }))
    }

    pub(super) fn render_templates_list(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.current_theme();
        let entries = self.template_entries();
        let query = self.search.trim().to_lowercase();
        let filtered: Vec<&templates::TemplateEntry> = entries
            .iter()
            .filter(|entry| {
                query.is_empty()
                    || entry.name.to_lowercase().contains(&query)
                    || entry.description.to_lowercase().contains(&query)
                    || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect();
        let mut rows: Vec<AnyElement> = Vec::new();
        if filtered.is_empty() {
            rows.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(48.))
                    .px(px(22.))
                    .text_center()
                    .text_size(px(12.5))
                    .text_color(theme.text_3())
                    .child(icon_color(LucideIcon::ClipboardList, 22., theme.text_3()))
                    .child(if query.is_empty() {
                        "No templates yet — open a note’s menu and choose “Use Template…” to build one."
                    } else {
                        "No templates match your search."
                    })
                    .into_any_element(),
            );
        }
        for (entry_index, entry) in filtered.iter().enumerate() {
            if entry_index == 0 || filtered[entry_index - 1].category != entry.category {
                rows.push(div().px(px(10.)).pt(px(12.)).pb(px(4.))
                    .text_size(px(10.)).font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3()).child(entry.category.to_uppercase()).into_any_element());
            }
            let key = entry.key.clone();
            let menu_key = key.clone();
            let is_custom = entry.kind == "custom";
            let card_selected = self.template_selected_key.as_deref() == Some(entry.key.as_str());
            let name = entry.name.clone();
            let description = entry.description.clone();
            rows.push(
                div().id(SharedString::from(format!("template-card-{}", entry.key)))
                    .w_full().flex().items_start().gap(px(9.)).px(px(9.)).py(px(9.))
                    .rounded(px(8.)).bg(if card_selected { theme.accent_soft() } else { rgba(0x00000000) })
                    .hover(|s| s.bg(theme.hover())).cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.template_selected_key = Some(key.clone());
                        this.selected_note_id = None;
                        this.selected_ids.clear();
                        this.load_note(None, window, cx);
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                        if event.button == MouseButton::Right {
                            this.open_template_context_menu(&menu_key, event.position, window, cx);
                        }
                    }))
                    .child(div().flex_none().size(px(26.)).rounded(px(6.)).flex().items_center().justify_center()
                        .bg(if is_custom || card_selected { theme.accent_soft() } else { theme.hover() })
                        .child(icon_color(if is_custom { LucideIcon::FileText } else { LucideIcon::Sparkles },
                            15., if card_selected || is_custom { theme.accent_text() } else { theme.text_3() })))
                    .child(div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(4.))
                        .child(div().text_size(px(13.)).font_weight(if card_selected { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                            .text_color(theme.text()).text_ellipsis().child(name))
                        .child(div().text_size(px(12.)).line_height(relative(1.4)).text_color(theme.text_2())
                            .child(if description.chars().count() > 95 {
                                format!("{}…", description.chars().take(95).collect::<String>())
                            } else { description })))
                    .into_any_element()
            );
        }
        div()
            .w(px(318.))
            .max_h_full()
            .min_h(px(0.))
            .flex_shrink_0()
            .bg(theme.list())
            .border_r_1()
            .border_color(theme.border_subtle())
            .track_focus(&self.list_focus)
            .flex()
            .flex_col()
            .overflow_hidden()
            .pt(if !window.is_fullscreen() && !self.data.settings.sidebarVisible {
                px(28.)
            } else {
                px(0.)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(46.))
                    .px(px(14.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text())
                            .child("Note Templates"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(self.sidebar_restore_control(&theme, cx))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme.text_3())
                                    .child(format!("{} templates", filtered.len())),
                            )
                            .child(
                                div()
                                    .id("templates-new-template")
                                    .size(px(22.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::Plus, 13., theme.text_3()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.create_empty_template(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(div().flex_none().px(px(10.)).pb(px(8.))
                .child(div().id("template-filter").track_focus(&self.search_focus)
                    .on_key_down(cx.listener(Self::search_key_down))
                    .on_action(cx.listener(|this, _: &editor::Cut, _, cx| this.search_cut(cx)))
                    .on_action(cx.listener(|this, _: &editor::Copy, _, cx| this.search_copy(cx)))
                    .on_action(cx.listener(|this, _: &editor::Paste, _, cx| this.search_paste(cx)))
                    .on_action(cx.listener(|this, _: &editor::SelectAll, window, cx| {
                        this.search_select_all(window, cx)
                    }))
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.focus(&this.search_focus, cx);
                        cx.notify();
                    }))
                    .h(px(32.)).px(px(9.)).rounded(px(7.)).bg(theme.input())
                    .border_1().border_color(theme.border_subtle()).flex().items_center().gap(px(7.))
                    .child(icon_color(LucideIcon::Search, 14., theme.text_3()))
                    .child(div().flex_1().text_size(px(12.5))
                        .text_color(if query.is_empty() { theme.text_3() } else { theme.text() })
                        .child(if query.is_empty() { "Filter templates".to_string() } else { self.search.clone() }))
                    .when(!query.is_empty(), |el| el.child(div().id("clear-template-filter")
                        .child(icon_color(LucideIcon::X, 13., theme.text_3()))
                        .on_click(cx.listener(|this, _, _, cx| { this.search.clear(); cx.notify(); })))) ))
            .child(
                div()
                    .id("template-list-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.note_list_scroll)
                    .px(px(8.))
                    .py(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .children(rows),
            )
            .child(
                if !window.is_fullscreen() && !self.data.settings.sidebarVisible {
                    self.chrome_strip(theme.list(), cx)
                        .absolute()
                        .left(px(0.))
                        .top(px(0.))
                } else {
                    div()
                },
            )
            .child(
                self.list_footer(
                    &theme,
                    "Select to preview",
                    None,
                ),
            )
            .into_any_element()
    }

    pub(super) fn render_template_detail(
        &self,
        blocks: &[Block],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.current_theme();
        let chrome = !window.is_fullscreen()
            && !self.data.settings.sidebarVisible
            && !self.data.settings.noteListVisible;
        let entry = self.template_selected_key.as_ref().and_then(|key|
            self.template_entries().into_iter().find(|entry| &entry.key == key));
        let Some(entry) = entry else {
            let mut empty = div().flex_1().size_full().bg(theme.editor()).flex()
                .items_center().justify_center().text_color(theme.text_3())
                .child("Select a template to preview");
            if chrome {
                empty = empty.child(
                    self.chrome_strip(theme.editor(), cx)
                        .absolute()
                        .left(px(0.))
                        .top(px(0.)),
                );
            }
            return empty.into_any_element();
        };
        let use_key = entry.key.clone();
        let edit_key = entry.key.clone();
        let custom_id = entry.note_id.clone();
        let mut tasks = 0;
        let preview = self.render_blocks(blocks, &theme, theme.text(), false, false, cx, &mut tasks);
        let source = entry.body.lines().enumerate().map(|(i, line)| {
            let heading = line.trim_start().starts_with('#');
            div().flex().gap(px(12.)).text_size(px(12.)).font_family("Menlo")
                .child(div().w(px(30.)).text_color(theme.text_3()).child((i + 1).to_string()))
                .child(div().flex_1().text_color(if heading { theme.accent_text() } else { theme.text() })
                    .child(if line.is_empty() { " ".to_string() } else { line.to_string() }))
        }).collect::<Vec<_>>();
        let action = |id: &'static str, label: &'static str, primary: bool| {
            div().id(id).px(px(12.)).h(px(30.)).rounded(px(7.)).flex().items_center()
                .text_size(px(12.)).font_weight(FontWeight::MEDIUM).cursor_pointer()
                .bg(if primary { theme.accent() } else { theme.hover() })
                .text_color(if primary { theme.accent_contrast() } else { theme.text() })
                .child(label)
        };
        let detail = div().relative().flex_1().min_w(px(0.)).min_h(px(0.)).h_full().flex().flex_col().bg(theme.editor())
            .child(div().flex_none().px(px(20.)).py(px(12.)).flex().flex_col().gap(px(10.))
                .border_b_1().border_color(theme.border_subtle())
                .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD)
                    .text_color(theme.text()).child(entry.name.clone()))
                .child(div().flex().items_center().gap(px(8.))
                    .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).text_color(theme.text_2())
                        .child(format!("{} template · {}", if entry.kind == "custom" { "Custom" } else { "Built-in" }, entry.category)))
                    .child(action("use-template", "Use Template", true)
                        .on_click(cx.listener(move |this, _, window, cx| this.create_note_from_template_key(&use_key, window, cx))))
                    .child(action("edit-template", if entry.kind == "custom" { "Edit" } else { "Customize" }, false)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(id) = custom_id.clone() {
                                this.selected_note_id = Some(id.clone());
                                this.selected_ids = vec![id.clone()];
                                this.load_note(Some(id), window, cx);
                            } else {
                                this.fork_template(&edit_key, window, cx);
                            }
                            cx.notify();
                        })))))
            .child(div().px(px(16.)).pt(px(12.)).pb(px(6.)).text_size(px(12.))
                .text_color(theme.text_2()).child(if entry.kind == "custom" {
                    "Use Template creates a note from this template."
                } else {
                    "Built-in templates are read-only. Customize creates an editable copy."
                }))
            .child(div().flex_1().min_h(px(0.)).min_w(px(0.)).flex().gap(px(10.)).p(px(16.))
                .child(div().flex_1().min_w(px(0.)).min_h(px(0.)).flex().flex_col()
                    .rounded(px(9.)).border_1().border_color(theme.border_subtle()).overflow_hidden()
                    .child(div().px(px(12.)).py(px(9.)).text_size(px(11.)).text_color(theme.text_3())
                        .child("MARKDOWN · Read-only"))
                    .child(div().id("template-source-scroll").flex_1().min_h(px(0.))
                        .overflow_y_scroll().px(px(10.)).children(source)))
                .child(div().flex_1().min_w(px(0.)).min_h(px(0.)).flex().flex_col()
                    .rounded(px(9.)).border_1().border_color(theme.border_subtle()).overflow_hidden()
                    .child(div().px(px(12.)).py(px(9.)).text_size(px(11.)).text_color(theme.text_3()).child("PREVIEW"))
                    .child(div().id("template-preview-scroll").flex_1().min_h(px(0.))
                        .overflow_y_scroll().px(px(14.)).py(px(10.)).flex().flex_col().children(preview))))
            .child(if chrome {
                self.chrome_strip(theme.editor(), cx)
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
            } else {
                div()
            });

        detail.into_any_element()
    }

    pub(super) fn sidebar_restore_control(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if self.data.settings.sidebarVisible {
            return div().into_any_element();
        }
        div()
            .id("show-sidebar-btn")
            .h(px(28.))
            .px(px(6.))
            .gap(px(4.))
            .text_size(px(11.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_2())
            .hover(|s| s.bg(theme.hover()))
            .cursor_pointer()
            .child(icon_color(LucideIcon::PanelLeftOpen, 16., theme.text_2()))
            .child("Show sidebar")
            .on_click(cx.listener(|this, _, _, cx| {
                this.data.settings.sidebarVisible = true;
                this.persist();
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn render_list(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if matches!(self.view, View::Templates) {
            return self.render_templates_list(window, cx);
        }
        let theme = self.current_theme();
        let notes = self.visible_notes();
        let count = notes.len();
        let in_trash = matches!(self.view, View::Trash);
        let title = self.view.title(&self.data);
        let has_query = !self.search.trim().is_empty();
        let search_focused = self.search_focus.is_focused(window);
        let can_global = self.can_search_globally();
        let terms = self.current_highlight_terms();
        let multi = self.selected_ids.len() > 1;
        let tag_to_edit = match &self.view {
            View::Tag(id) => Some(id.clone()),
            _ => None,
        };

        let mut panel = div()
            .w(px(318.))
            .max_h_full()
            .min_h(px(0.))
            .flex_shrink_0()
            .bg(theme.list())
            .border_r_1()
            .border_color(theme.border_subtle())
            .track_focus(&self.list_focus)
            .flex()
            .flex_col()
            .overflow_hidden()
            .min_w(px(0.))
            .pt(if !window.is_fullscreen() && !self.data.settings.sidebarVisible {
                px(28.)
            } else {
                px(0.)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(46.))
                    .px(px(14.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text())
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .child(self.sidebar_restore_control(&theme, cx))
                            .when_some(tag_to_edit, |el, tag_id| {
                                el.child(
                                    div()
                                        .id("edit-tag-btn")
                                        .size(px(28.))
                                        .rounded(px(6.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_color(theme.text_2())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(theme.hover()))
                                        .child(icon_color(LucideIcon::Pencil, 15., theme.text_2()))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_dialog(
                                                DialogState::RenameTag { id: tag_id.clone() },
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                            })
                            .child(
                                div()
                                    .id("new-note-btn")
                                    .size(px(28.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_2())
                                    .hover(|s| s.bg(theme.hover()))
                                    .cursor_pointer()
                                    .child(icon_color(LucideIcon::SquarePen, 17., theme.text_2()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.create_note(window, cx);
                                    })),
                            ),
                    ),
            );

        // Search box.
        let mut search_wrap = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(10.))
            .pb(px(8.));
        let mut search_box = div()
            .id("search-box")
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::search_key_down))
            .on_action(cx.listener(|this, _: &editor::Cut, _, cx| this.search_cut(cx)))
            .on_action(cx.listener(|this, _: &editor::Copy, _, cx| this.search_copy(cx)))
            .on_action(cx.listener(|this, _: &editor::Paste, _, cx| this.search_paste(cx)))
            .on_action(cx.listener(|this, _: &editor::SelectAll, window, cx| {
                this.search_select_all(window, cx)
            }))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.search_focus, cx);
                cx.notify();
            }))
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(30.))
            .px(px(8.))
            .pl(px(9.))
            .rounded(px(7.))
            .bg(theme.input())
            .border_1()
            .border_color(if search_focused {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .child(
                lucide(LucideIcon::Search)
                    .size(px(14.))
                    .flex_shrink_0()
                    .text_color(theme.text_3()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .when(search_focused && !has_query, |el| {
                        el.child(div().w(px(1.5)).h(px(15.)).bg(theme.text()))
                    })
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(12.5))
                            .text_color(if has_query {
                                theme.text()
                            } else {
                                theme.text_3()
                            })
                            .child(if has_query {
                                self.search.clone()
                            } else if in_trash {
                                "Filter trash".to_string()
                            } else {
                                "Filter".to_string()
                            }),
                    )
                    .when(search_focused && has_query, |el| {
                        el.child(div().w(px(1.5)).h(px(15.)).bg(theme.text()))
                    }),
            );
        if has_query {
            search_box = search_box.child(
                div()
                    .id("search-clear")
                    .size(px(18.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(icon_color(LucideIcon::X, 13., theme.text_3()))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_search(String::new(), cx);
                        window.focus(&this.search_focus, cx);
                    })),
            );
        }
        search_wrap = search_wrap.child(search_box);

        if can_global && has_query {
            let scope_label = if self.search_global {
                "All notes".to_string()
            } else {
                title.clone()
            };
            search_wrap = search_wrap.child(
                div()
                    .id("scope-chip")
                    .self_start()
                    .max_w_full()
                    .h(px(20.))
                    .px(px(7.))
                    .rounded(px(5.))
                    .bg(if self.search_global {
                        theme.accent_soft()
                    } else {
                        theme.hover()
                    })
                    .border_1()
                    .border_color(theme.border_subtle())
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if self.search_global {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .child(scope_label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.search_global = !this.search_global;
                        cx.notify();
                    })),
            );
        }

        let last_token = self
            .search
            .trim()
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        let suggestions: Vec<&str> = if has_query && !last_token.contains(':') {
            ["book:", "tag:", "status:", "title:", "body:"]
                .into_iter()
                .filter(|s| !self.search.contains(s))
                .collect()
        } else {
            Vec::new()
        };
        if has_query && !suggestions.is_empty() {
            let mut hints = div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(theme.text_3())
                        .child("Qualifiers"),
                );
            for (i, s) in suggestions.iter().enumerate() {
                let prefix = s.to_string();
                hints = hints.child(
                    div()
                        .id(("qualifier-chip", i))
                        .h(px(20.))
                        .px(px(6.))
                        .rounded(px(5.))
                        .bg(theme.hover())
                        .font_family("Menlo")
                        .text_size(px(10.5))
                        .text_color(theme.text_2())
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(|st| st.bg(theme.hover_strong()).text_color(theme.text()))
                        .child(prefix.clone())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let trimmed = this.search.trim_end().to_string();
                            let next = if trimmed.is_empty() {
                                prefix.clone()
                            } else {
                                format!("{trimmed} {prefix}")
                            };
                            this.set_search(next, cx);
                            window.focus(&this.search_focus, cx);
                        })),
                );
            }
            search_wrap = search_wrap.child(hints);
        }
        panel = panel.child(search_wrap);

        // Multi-select bulk bar.
        if multi {
            let ids = self.selected_ids.clone();
            let mut bulk = div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(3.))
                .mx(px(10.))
                .mb(px(6.))
                .p(px(4.))
                .pl(px(10.))
                .rounded(px(7.))
                .bg(theme.accent_soft())
                .border_1()
                .border_color(Theme::alpha(theme.accent, 0.24))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.accent_text())
                        .child(format!("{} selected", ids.len())),
                );
            if in_trash {
                let ids_restore = ids.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-restore",
                        "Restore",
                        LucideIcon::RotateCcw,
                        false,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.restore_notes(ids_restore.clone(), None, window, cx);
                        }),
                        cx,
                    ),
                );
                let ids_delete = ids.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-delete",
                        "Delete…",
                        LucideIcon::Trash2,
                        true,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.open_dialog(
                                DialogState::DeleteForever { ids: ids_delete.clone() },
                                window,
                                cx,
                            );
                        }),
                        cx,
                    ),
                );
            } else {
                let ids_trash = ids
                    .iter()
                    .filter(|id| {
                        self.data.notes.iter().any(|n| {
                            &n.id == *id && n.deletedAt.is_none() && !n.isTemplate
                        })
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                let ids_move = ids_trash.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-move",
                        "Move",
                        LucideIcon::FolderInput,
                        false,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.open_dialog(
                                DialogState::MoveNotes {
                                    ids: ids_move.clone(),
                                    mode: MoveMode::Move,
                                },
                                window,
                                cx,
                            );
                        }),
                        cx,
                    ),
                );
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-trash",
                        "Trash",
                        LucideIcon::Trash2,
                        true,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.trash_notes(ids_trash.clone(), window, cx);
                        }),
                        cx,
                    ),
                );
            }
            bulk = bulk.child(
                div()
                    .id("bulk-clear")
                    .size(px(24.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(icon_color(LucideIcon::X, 13., theme.text_3()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clear_multi_selection(cx);
                    })),
            );
            panel = panel.child(bulk);
        }

        // Trash toolbar.
        let trash_count = self.data.notes.iter()
            .filter(|note| note.deletedAt.is_some() && !note.isTemplate).count();
        if in_trash && trash_count > 0 {
            panel = panel.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(14.))
                    .pb(px(8.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child(format!("{trash_count} in Trash"))
                    .child(
                        div()
                            .id("empty-trash")
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.danger_text())
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child("Empty Trash…")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_dialog(DialogState::EmptyTrash, window, cx);
                                cx.notify();
                            })),
                    ),
            );
        }

        // List rows / empty state.
        let mut rows: Vec<AnyElement> = notes
            .iter()
            .map(|n| self.note_row(n, &terms, cx).into_any_element())
            .collect();
        if rows.is_empty() {
            rows.push(self.render_list_empty(&title, has_query, in_trash, can_global, cx));
        }
        panel = panel.child(
            div()
                .id("note-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .track_scroll(&self.note_list_scroll)
                .px(px(8.))
                .pb(px(8.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(rows),
        );

        // Footer.
        let mut footer_text = if in_trash {
            format!("{count} in Trash")
        } else {
            format!("{count} note{}", if count == 1 { "" } else { "s" })
        };
        if has_query && can_global && self.search_global {
            footer_text.push_str(" · all notebooks");
        }
        let footer_right = if in_trash {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(icon_color(LucideIcon::Trash2, 11., theme.text_3()))
                .child("read-only")
        } else if has_query {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(icon_color(LucideIcon::Search, 11., theme.text_3()))
                .child("filtered")
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(icon_color(LucideIcon::Star, 11., theme.text_3()))
                .child("pinned on top")
        };
        panel = panel.child(self.list_footer(&theme, footer_text, Some(footer_right.into_any_element())));

        panel = panel.child(
            if !window.is_fullscreen() && !self.data.settings.sidebarVisible {
                self.chrome_strip(theme.list(), cx)
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
            } else {
                div()
            },
        );

        panel.into_any_element()
    }

    pub(super) fn list_action_button(
        &self,
        id: &'static str,
        label: &str,
        icon: LucideIcon,
        danger: bool,
        theme: &Theme,
        action: Box<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .h(px(24.))
            .px(px(7.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if danger {
                theme.danger_text()
            } else {
                theme.text_2()
            })
            .cursor_pointer()
            .hover(|s| {
                if danger {
                    s.bg(theme.danger_soft())
                } else {
                    s.bg(theme.hover()).text_color(theme.text())
                }
            })
            .child(icon_color(icon, 13., if danger { theme.danger_text() } else { theme.text_2() }))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _, window, cx| {
                action(this, window, cx);
            }))
    }

    /// Shared bottom bar so All Notes, filtered views, Templates, and Trash
    /// keep the same height, padding, baseline, and behavior.
    pub(super) fn list_footer(
        &self,
        theme: &Theme,
        left: impl Into<String>,
        right: Option<AnyElement>,
    ) -> Div {
        div()
            .flex_none()
            .flex_shrink_0()
            .h(px(32.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(14.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .text_size(px(11.))
            .text_color(theme.text_3())
            .overflow_hidden()
            .whitespace_nowrap()
            .child(left.into())
            .when_some(right, |el, right| el.child(right))
    }

    pub(super) fn render_list_empty(
        &self,
        title: &str,
        has_query: bool,
        in_trash: bool,
        can_global: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.current_theme();
        if has_query {
            let mut block = div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .gap(px(6.))
                .pt(px(46.))
                .pb(px(24.))
                .px(px(22.))
                .text_color(theme.text_3())
                .text_size(px(12.5))
                .child(
                    lucide(LucideIcon::Search)
                        .size(px(22.))
                        .text_color(theme.text_3()),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("No notes match your search"),
                );
            if can_global && !self.search_global {
                block = block
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.5))
                            .child(format!("You are only searching in {title}.")),
                    )
                    .child(
                        div()
                            .id("search-all-notes")
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.accent_text())
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child("Search all notes instead")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.search_global = true;
                                cx.notify();
                            })),
                    );
            } else {
                block = block.child(
                    div()
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .child("Try fewer words, or remove a qualifier such as book: or tag:."),
                );
            }
            return block.into_any_element();
        }
        if in_trash {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .gap(px(6.))
                .pt(px(46.))
                .pb(px(24.))
                .px(px(22.))
                .text_color(theme.text_3())
                .text_size(px(12.5))
                .child(icon_color(LucideIcon::Trash2, 22., theme.text_3()))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("Trash is empty"),
                )
                .child(
                    div()
                        .line_height(relative(1.5))
                        .child("Notes you move to Trash stay here until you delete them permanently."),
                )
                .into_any_element();
        }
        let hint = match &self.view {
            View::Pinned => "Pin important notes to keep them at the top of this list.".to_string(),
            View::Tag(_) => "Add this tag to notes to collect them here.".to_string(),
            View::Status(status) => {
                format!("Set a note’s status to “{}” to see it here.", status_label(status))
            }
            _ => "Create your first note in this notebook.".to_string(),
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap(px(6.))
            .pt(px(46.))
            .pb(px(24.))
            .px(px(22.))
            .text_color(theme.text_3())
            .text_size(px(12.5))
            .child(icon_color(LucideIcon::FileText, 22., theme.text_3()))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text())
                    .child("No notes here yet"),
            )
            .child(div().line_height(relative(1.5)).child(hint))
            .child(
                div()
                    .id("list-empty-new-note")
                    .mt(px(6.))
                    .h(px(28.))
                    .px(px(11.))
                    .rounded(px(6.))
                    .bg(theme.accent())
                    .text_color(theme.accent_contrast())
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child(icon_color(LucideIcon::SquarePen, 14., theme.accent_contrast()))
                    .child("New Note")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.create_note(window, cx);
                    })),
            )
            .into_any_element()
    }

    // ---- preview renderer ----
}
