use super::*;

impl InkwellShell {
    pub(super) fn nav_row(
        &self,
        label: &str,
        icon: LucideIcon,
        view: View,
        active: bool,
        count: Option<usize>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("nav-{}", label);
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.))
            .px(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(lucide(icon).size(px(16.)).text_color(color))
            .child(div().flex_1().child(label.to_string()))
            .when_some(count, |el, count| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_3())
                        .child(format!("{count}")),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    pub(super) fn nb_row(
        &self,
        nb: &data::Notebook,
        depth: usize,
        active: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let pl = px(6.0 + depth as f32 * 14.0);
        let id = format!("nb-{}", nb.id);
        let nb_menu_id = nb.id.clone();
        let view = View::Notebook(nb.id.clone());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let has_children = self
            .data
            .notebooks
            .iter()
            .any(|b| b.parentId.as_deref() == Some(nb.id.as_str()));
        let collapsed = self
            .data
            .settings
            .collapsedBooks
            .get(&nb.id)
            .copied()
            .unwrap_or(false);
        let mut row = div()
            .id(id)
            .pl(pl)
            .pr(px(8.))
            .h(px(28.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button == MouseButton::Right {
                        this.open_notebook_context_menu(&nb_menu_id, event.position, window, cx);
                    }
                }),
            );
        if has_children {
            let nb_id = nb.id.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("nb-chevron-{}", nb.id)))
                    .size(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(theme.text_3())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover_strong()))
                    .child(
                        lucide(if collapsed {
                            LucideIcon::ChevronRight
                        } else {
                            LucideIcon::ChevronDown
                        })
                        .size(px(13.))
                        .text_color(theme.text_3()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let next = !this
                            .data
                            .settings
                            .collapsedBooks
                            .get(&nb_id)
                            .copied()
                            .unwrap_or(false);
                        this.data.settings.collapsedBooks.insert(nb_id.clone(), next);
                        this.persist();
                        cx.notify();
                    })),
            );
        } else {
            row = row.child(div().w(px(16.)));
        }
        row.child(lucide(nb_icon(nb)).size(px(15.)).text_color(color))
            .child(div().flex_1().min_w(px(0.)).text_ellipsis().child(nb.name.clone()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
    }

    pub(super) fn status_row(
        &self,
        status: &str,
        active: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("status-{}", status);
        let view = View::Status(status.to_string());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let dot = status_color(&theme, status);
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.))
            .px(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(div().w(px(15.)).flex().items_center().justify_center().child(
                div().w(px(8.)).h(px(8.)).rounded_full().bg(dot),
            ))
            .child(div().flex_1().child(status_label(status).to_string()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    pub(super) fn render_workspace_banner(&self, notebook: &data::Notebook, cx: &mut Context<Self>) -> Div {
        let theme = self.current_theme();
        let id = notebook.id.clone();
        let name = notebook.name.clone();
        let exit_id = SharedString::from(format!("workspace-exit-{id}"));
        div()
            .m(px(4.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(theme.accent_soft())
            .border_1()
            .border_color(theme.border_subtle())
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .id(SharedString::from(format!("workspace-open-{id}")))
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.set_view(View::Notebook(id.clone()), window, cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.accent_text())
                                    .child("WORKSPACE"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .text_ellipsis()
                                    .child(name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id(exit_id)
                            .size(px(20.))
                            .rounded(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(icon_color(LucideIcon::X, 12., theme.text_3()))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.exit_workspace(window, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(theme.text_3())
                    .child("Click to open this workspace"),
            )
    }

    pub(super) fn render_sidebar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let depths = notebook_depths(&self.data);
        let live_notes: Vec<&Note> = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .collect();
        let count_all = live_notes.len();
        let count_pinned = live_notes.iter().filter(|n| n.pinned).count();
        let count_templates = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && n.isTemplate)
            .count();
        let count_trash = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .count();
        let status_counts: Vec<usize> = STATUS_ORDER
            .iter()
            .map(|s| live_notes.iter().filter(|n| n.status == *s).count())
            .collect();
        let tag_counts: Vec<usize> = self
            .data
            .tags
            .iter()
            .map(|t| live_notes.iter().filter(|n| n.tags.contains(&t.id)).count())
            .collect();
        let book_counts: Vec<usize> = self
            .data
            .notebooks
            .iter()
            .map(|nb| {
                let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
                live_notes.iter().filter(|n| ids.contains(&n.bookId)).count()
            })
            .collect();
        let parent_for_new = match &self.view {
            View::Notebook(id) => Some(id.clone()),
            _ => None,
        };

        let mut nav = div()
            .id("sidebar-nav")
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(8.))
            .pb(px(16.))
            .w(px(232.))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.sidebar_scroll)
            .bg(theme.sidebar())
            .border_r_1()
            .border_color(theme.border_subtle())
            .child(
                match self
                    .data
                    .settings
                    .workspaceId
                    .as_ref()
                    .and_then(|id| self.data.notebooks.iter().find(|b| &b.id == id))
                {
                    Some(notebook) => self.render_workspace_banner(notebook, cx),
                    None => div(),
                },
            )
            .child(self.nav_row(
                "All Notes",
                LucideIcon::BookOpen,
                View::All,
                self.view == View::All,
                Some(count_all),
                cx,
            ))
            .child(self.nav_row(
                "Pinned",
                LucideIcon::Star,
                View::Pinned,
                self.view == View::Pinned,
                Some(count_pinned),
                cx,
            ))
            .child(self.nav_row(
                "Templates",
                LucideIcon::ClipboardList,
                View::Templates,
                self.view == View::Templates,
                Some(count_templates),
                cx,
            ))
            .child(self.nav_row(
                "Trash",
                LucideIcon::Trash,
                View::Trash,
                self.view == View::Trash,
                Some(count_trash),
                cx,
            ))
            .child(
                div()
                    .mt_2()
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .child(div().child("NOTEBOOKS"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.))
                            .child(
                                div()
                                    .id("sidebar-search-notebook")
                                    .size(px(20.))
                                    .rounded(px(4.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::Search, 13., theme.text_3()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_palette_with_query("b ", window, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("sidebar-new-notebook")
                                    .size(px(20.))
                                    .rounded(px(4.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::Plus, 13., theme.text_3()))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_dialog(
                                            DialogState::NewNotebook {
                                                parent_id: parent_for_new.clone(),
                                            },
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            );
        for (nb, depth, count) in self.visible_notebook_tree(&depths, &book_counts) {
            let active = matches!(&self.view, View::Notebook(id) if id == &nb.id);
            nav = nav.child(self.nb_row(nb, depth, active, count, cx));
        }
        nav = nav.child(
            div()
                .mt_2()
                .px_2()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_3())
                .child("STATUS"),
        );
        for (i, status) in STATUS_ORDER.iter().enumerate() {
            let active = matches!(&self.view, View::Status(s) if s == status);
            nav = nav.child(self.status_row(status, active, status_counts[i], cx));
        }
        nav = nav.child(
            div()
                .mt_2()
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_3())
                .child(div().child("TAGS"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(1.))
                        .child(
                            div()
                                .id("sidebar-search-tag")
                                .size(px(20.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(theme.text_3())
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                .child(icon_color(LucideIcon::Search, 13., theme.text_3()))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_palette_with_query("t ", window, cx);
                                })),
                        )
                        .child(
                            div()
                                .id("sidebar-new-tag")
                                .size(px(20.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(theme.text_3())
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                .child(icon_color(LucideIcon::Plus, 13., theme.text_3()))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_dialog(DialogState::NewTag, window, cx);
                                })),
                        ),
                ),
        );
        if self.data.tags.is_empty() {
            nav = nav.child(
                div()
                    .px_2()
                    .py(px(4.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child("No tags yet — add one from any note."),
            );
        } else {
            nav = nav.child(
                div().flex().flex_col().gap(px(2.)).children(
                    self.data.tags.iter().enumerate().map(|(i, t)| {
                        let active = matches!(&self.view, View::Tag(id) if id == &t.id);
                        self.tag_row(t, active, tag_counts[i], cx)
                    }),
                ),
            );
        }
        let footer = div()
            .flex_none()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(8.))
            .py(px(6.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .id("sidebar-save-status")
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(4.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child(lucide(LucideIcon::CircleCheck).size(px(13.)).text_color(theme.success()))
                    .child("Autosave on")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.persist();
                        this.push_toast("Workspace saved", ToastKind::Success, cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("sidebar-commands")
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .h(px(28.))
                            .px(px(8.))
                            .rounded(px(6.))
                            .text_size(px(11.5))
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(icon_color(LucideIcon::Command, 12., theme.text_3()))
                            .child("K")
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme.text_4())
                                    .child("Commands"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_palette_with_query("", window, cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                div()
                                    .id("sidebar-settings")
                                    .h(px(28.))
                                    .px(px(8.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::Settings, 16., theme.text_3()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_settings(window, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("sidebar-hide")
                                    .h(px(28.))
                                    .px(px(8.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::PanelLeftClose, 16., theme.text_3()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.data.settings.sidebarVisible = false;
                                        this.persist();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        let sidebar = div()
            .flex()
            .flex_col()
            .h_full()
            .min_h(px(0.))
            .overflow_hidden()
            .w(px(232.))
            .flex_shrink_0()
            .bg(theme.sidebar())
            .child(if window.is_fullscreen() || window.is_simple_fullscreen() {
                div()
            } else {
                self.chrome_strip(theme.sidebar(), cx)
            })
            .child(
                div()
                    .id("sidebar-brand")
                    .w_full()
                    .px(px(8.))
                    .py(px(7.))
                    .flex()
                    .items_center()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text())
                    .child("Inkwell"),
            )
            .child(nav)
            .child(footer);
        sidebar
    }

    pub(super) fn visible_notebook_tree<'a>(
        &'a self,
        depths: &HashMap<String, usize>,
        counts: &'a [usize],
    ) -> Vec<(&'a data::Notebook, usize, usize)> {
        let mut out: Vec<(&data::Notebook, usize, usize)> = Vec::new();
        fn walk<'a>(
            data: &'a PersistedData,
            parent: Option<&str>,
            counts: &[usize],
            out: &mut Vec<(&'a data::Notebook, usize, usize)>,
        ) {
            for (idx, nb) in data.notebooks.iter().enumerate() {
                if nb.parentId.as_deref() != parent {
                    continue;
                }
                out.push((nb, 0, counts.get(idx).copied().unwrap_or(0)));
                if !data
                    .settings
                    .collapsedBooks
                    .get(&nb.id)
                    .copied()
                    .unwrap_or(false)
                {
                    walk(data, Some(nb.id.as_str()), counts, out);
                }
            }
        }
        let mut flat: Vec<(&data::Notebook, usize, usize)> = Vec::new();
        walk(&self.data, None, counts, &mut flat);
        for (nb, _, count) in flat {
            let depth = depths.get(&nb.id).copied().unwrap_or(0);
            out.push((nb, depth, count));
        }
        out
    }

    pub(super) fn tag_row(
        &self,
        tag: &data::Tag,
        active: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("tag-{}", tag.id);
        let tag_menu_id = tag.id.clone();
        let view = View::Tag(tag.id.clone());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let dot_color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
        div()
            .id(id)
            .relative()
            .when(std::env::var_os("INKWELL_DEBUG_BOUNDS").is_some(), |el| {
                let label = format!("tag:{}", tag.id);
                el.child(
                    gpui::canvas(
                        move |bounds, _window, _cx| eprintln!("INK_BOUNDS {label} {bounds:?}"),
                        |_bounds, _state, _window, _cx| {},
                    )
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full(),
                )
            })
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.))
            .px(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(
                div()
                    .w(px(15.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().w(px(9.)).h(px(9.)).rounded_full().bg(dot_color)),
            )
            .child(div().flex_1().min_w(px(0.)).text_ellipsis().child(tag.name.clone()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button == MouseButton::Right {
                        this.open_tag_context_menu(&tag_menu_id, event.position, window, cx);
                    }
                }),
            )
    }
}
