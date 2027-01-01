use super::*;

const MENU_LABEL_SIZE: f32 = 12.5;
const MENU_HINT_SIZE: f32 = 11.;
const MENU_LINE_HEIGHT: f32 = 17.;

fn menu_text_width(window: &Window, text: &str, font_size: f32) -> Pixels {
    let style = window.text_style();
    text.split('\n')
        .map(|line| {
            window.text_system()
                .shape_line(line.to_owned().into(), px(font_size), &[style.to_run(line.len())], None)
                .width()
        })
        .max()
        .unwrap_or_default()
}

// Horizontal card padding and border, row padding, and the fixed icon column.
fn menu_label_insets(window: &Window, hint: Option<&str>, checked: bool) -> Pixels {
    px(12. + 12. + 15. + 8.)
        + hint.map_or(px(0.), |hint| px(8.) + menu_text_width(window, hint, MENU_HINT_SIZE))
        + if checked { px(22.) } else { px(0.) }
}

fn custom_menu_width(window: &Window, entries: &[MenuEntry]) -> f32 {
    let mut width = px(190.);
    for entry in entries {
        if let MenuEntry::Item { label, hint, checked, .. } = entry {
            width = width.max(
                menu_label_insets(window, hint.as_deref(), *checked)
                    + menu_text_width(window, label, MENU_LABEL_SIZE)
                    + px(2.),
            );
        }
    }
    width.min(px(380.)).as_f32()
}

fn menu_item_height(window: &Window, label: &str, label_width: Pixels) -> Pixels {
    let run = window.text_style().to_run(label.len());
    let line_height = px(MENU_LINE_HEIGHT);
    let text_height = window.text_system()
        .shape_text(label.to_owned().into(), px(MENU_LABEL_SIZE), &[run], Some(label_width), None)
        .map(|lines| lines.iter().map(|line| line.size(line_height).height).sum::<Pixels>())
        .unwrap_or(line_height);
    px(28.).max(text_height + px(8.))
}

struct PlacedMenu {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// Places a context menu beside its anchor, flipping above the pointer when it
/// would overflow the bottom, shifting horizontally, and constraining the
/// height (with scrolling) when neither side fits.
fn place_menu(
    anchor_x: f32,
    anchor_y: f32,
    width: f32,
    height: f32,
    window_w: f32,
    window_h: f32,
) -> PlacedMenu {
    const GAP: f32 = 4.0;
    const MARGIN: f32 = 8.0;
    let width = width.clamp(MARGIN * 2.0, (window_w - MARGIN * 2.0).max(MARGIN * 2.0));
    let mut height = height.clamp(0.0, (window_h - MARGIN * 2.0).max(0.0));
    let mut x = anchor_x;
    let mut y = anchor_y + GAP;
    if y + height > window_h - MARGIN {
        let above = anchor_y - height - GAP;
        y = if above >= MARGIN { above } else { MARGIN };
    }
    if y + height > window_h - MARGIN {
        height = (window_h - MARGIN * 2.0).max(0.0);
        y = MARGIN;
    }
    if x + width > window_w - MARGIN {
        x = window_w - MARGIN - width;
    }
    if x < MARGIN {
        x = MARGIN;
    }
    PlacedMenu {
        x,
        y,
        width,
        height,
    }
}

impl InkwellShell {
    pub(super) fn render_palette(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let items = filtered_items(&self.data, &self.palette_query);
        let selected = self.palette_selected.min(items.len().saturating_sub(1));
        let query_display = if self.palette_query.is_empty() {
            "Search commands, notebooks, tags, notes…".to_string()
        } else {
            self.palette_query.clone()
        };
        let empty = items.is_empty();
        let mut list = div()
            .id("palette-list")
            .max_h(px(420.))
            .overflow_y_scroll()
            .track_scroll(&self.palette_scroll)
            .p(px(4.))
            .flex()
            .flex_col()
            .gap(px(2.));
        if empty {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(5.))
                    .px(px(20.))
                    .py(px(28.))
                    .text_center()
                    .text_size(px(12.5))
                    .text_color(theme.text_3())
                    .child(icon_color(LucideIcon::Search, 20., theme.text_3()))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text())
                            .child("No results"),
                    )
                    .child(if self.palette_query.trim().is_empty() {
                        "Type to search commands, notebooks, tags, and notes.".to_string()
                    } else {
                        format!(
                            "Nothing matches “{}”. Try fewer characters.",
                            self.palette_query.trim()
                        )
                    }),
            );
        }
        for (i, item) in items.iter().enumerate() {
            let is_selected = i == selected;
            let bg = if is_selected {
                theme.accent_soft()
            } else {
                rgba(0x00000000)
            };
            let group = match item.hint.as_str() {
                "view" => "Views",
                "notebook" => "Notebooks",
                "tag" => "Tags",
                _ => "Notes",
            };
            let show_group = i.checked_sub(1).map(|j| items[j].hint.as_str()) != Some(item.hint.as_str());
            list = list.child(
                div().flex().flex_col()
                    .when(show_group, |el| el.child(div().px(px(10.)).pt(px(10.)).pb(px(4.))
                        .text_size(px(10.)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_3()).child(group)))
                    .child(div()
                    .id(("palette-item", i))
                    .h(px(42.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(bg)
                    .hover(|s| s.bg(theme.hover()))
                    .child(
                        lucide(item.icon)
                            .size(px(16.))
                            .text_color(theme.text_2()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child(item.label.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_3())
                            .child(item.hint.clone()),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_item(i, window, cx);
                    }))),
            );
        }
        // Search row: fixed above the scrollable results.
        let search_row = div()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_3()
            .child(
                lucide(LucideIcon::Search)
                    .size(px(16.))
                    .text_color(theme.text_2()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .when(query_display == "Search commands, notebooks, tags, notes…", |el| {
                        el.child(
                            div()
                                .w(px(1.5))
                                .h(px(17.))
                                .bg(theme.text()),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(15.))
                            .text_color(if self.palette_query.is_empty() {
                                theme.text_3()
                            } else {
                                theme.text()
                            })
                            .child(query_display),
                    )
                    .when(!self.palette_query.is_empty(), |el| {
                        el.child(
                            div()
                                .w(px(1.5))
                                .h(px(17.))
                                .bg(theme.text()),
                        )
                    }),
            );
        // Keyboard hints footer.
        let hints = div()
            .flex_none()
            .border_t_1()
            .border_color(theme.border_subtle())
            .bg(theme.list())
            .px(px(14.))
            .py(px(10.))
            .text_size(px(11.))
            .text_color(theme.text_3())
            .child("↑↓ navigate · Enter select · Esc close · type to filter");
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .pt(px(72.))
                    .child(
                        div()
                            .id("telescope")
                            .track_focus(&self.palette_focus)
                            .on_key_down(cx.listener(Self::palette_key_down))
                            .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                                this.close_palette(window, cx);
                            }))
                            .w(px(600.))
                            .max_w_full()
                            .flex()
                            .flex_col()
                            .rounded(px(15.))
                            .bg(theme.elevated())
                            .border_1()
                            .border_color(theme.border())
                            .shadow_lg()
                            .overflow_hidden()
                            .child(search_row)
                            .child(
                                div()
                                    .border_t_1()
                                    .border_color(theme.border_subtle())
                                    .child(list),
                            )
                            .child(hints),
                    ),
            )
    }

    pub(super) fn render_menu(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(menu) = &self.menu else {
            return div().into_any_element();
        };
        let theme = self.current_theme();
        let viewport = window.viewport_size();
        let width = custom_menu_width(window, &menu.entries)
            .min((viewport.width.as_f32() - 16.).max(16.));
        let mut height = 12.; // Card padding and border.
        let mut items: Vec<AnyElement> = Vec::new();
        for (index, entry) in menu.entries.iter().enumerate() {
            match entry {
                MenuEntry::Separator => {
                    height += 9.;
                    items.push(
                        div()
                            .h(px(1.))
                            .flex_shrink_0()
                            .mx(px(6.))
                            .my(px(4.))
                            .bg(theme.border_subtle())
                            .into_any_element(),
                    );
                }
                MenuEntry::Swatches { tag_id, active } => {
                    let columns = (((width - 12. - 18.) + 7.) / 29.).floor().max(1.) as usize;
                    let rows = TAG_COLORS.len().div_ceil(columns) as f32;
                    height += 12. + rows * 22. + (rows - 1.) * 7.;
                    let tag_id = tag_id.clone();
                    let active = active.clone();
                    let mut row = div()
                        .id("menu-swatches")
                        .flex_shrink_0()
                        .flex()
                        .flex_wrap()
                        .gap(px(7.))
                        .px(px(9.))
                        .py(px(6.));
                    for (_, value) in TAG_COLORS {
                        let value = value.to_string();
                        let is_active = active == value;
                        let tid = tag_id.clone();
                        let color = value.clone();
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("menu-swatch-{value}")))
                                .size(px(22.))
                                .rounded_full()
                                .bg(parse_hex_color(&value).unwrap_or(theme.accent()))
                                .border_1()
                                .border_color(if is_active {
                                    theme.text()
                                } else {
                                    theme.border_subtle()
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(if is_active {
                                    lucide(LucideIcon::Check)
                                        .size(px(12.))
                                        .text_color(rgba(0xFFFFFFFF))
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_tag_color(&tid, &color, cx);
                                    this.close_menu(cx);
                                })),
                        );
                    }
                    items.push(row.into_any_element());
                }
                MenuEntry::Item {
                    label,
                    icon,
                    dot_color,
                    hint,
                    checked,
                    disabled,
                    danger,
                    action,
                } => {
                    let action = action.clone();
                    let disabled = *disabled;
                    let danger = *danger;
                    let checked = *checked;
                    let label = label.clone();
                    let hint = hint.clone();
                    let icon = *icon;
                    let dot = *dot_color;
                    let active = self.menu_active == Some(index);
                    let label_width = (px(width) - menu_label_insets(window, hint.as_deref(), checked)).max(px(1.));
                    let row_height = menu_item_height(window, &label, label_width);
                    height += row_height.as_f32();
                    items.push(
                        div()
                            .id(SharedString::from(format!("menu-item-{index}")))
                            .w_full()
                            .h(row_height)
                            .flex_shrink_0()
                            .px(px(6.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .bg(if active {
                                theme.hover()
                            } else {
                                rgba(0x00000000)
                            })
                            .text_color(if disabled {
                                theme.text_4()
                            } else if danger {
                                theme.danger_text()
                            } else {
                                theme.text()
                            })
                            .cursor_pointer()
                            .on_mouse_move(cx.listener(move |this, _, _, cx| {
                                if !disabled && this.menu_active != Some(index) {
                                    this.menu_active = Some(index);
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if disabled {
                                    return;
                                }
                                this.close_menu(cx);
                                if let Some(action) = action.clone() {
                                    this.run_menu_action(action, window, cx);
                                }
                            }))
                            .child(
                                div().w(px(15.)).flex_shrink_0().flex().justify_center()
                                    .when_some(icon, |el, icon| el.child(
                                        lucide(icon).size(px(15.)).text_color(if danger {
                                            theme.danger_text()
                                        } else {
                                            theme.text_2()
                                        }),
                                    ))
                                    .when_some(dot, |el, color| el.child(
                                        div().size(px(8.)).rounded_full().bg(color),
                                    )),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(MENU_LABEL_SIZE))
                                    .line_height(px(MENU_LINE_HEIGHT))
                                    .whitespace_normal()
                                    .child(label),
                            )
                            .when_some(hint, |el, hint| el.child(
                                div()
                                    .flex_shrink_0()
                                    .whitespace_nowrap()
                                    .text_size(px(MENU_HINT_SIZE))
                                    .text_color(theme.text_3())
                                    .child(hint),
                            ))
                            .when(checked, |el| el.child(
                                lucide(LucideIcon::Check)
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .text_color(theme.text_2()),
                            ))
                            .into_any_element(),
                    );
                }
            }
        }
        let placed = place_menu(
            menu.x,
            menu.y,
            width,
            height,
            viewport.width.as_f32(),
            viewport.height.as_f32(),
        );
        let card = div()
            .id("context-menu")
            .max_h(px(placed.height))
            .overflow_y_scroll()
            .w(px(placed.width))
            .flex()
            .flex_col()
            .p(px(5.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border())
            .shadow_lg()
            .rounded(px(10.))
            .track_focus(&self.menu_focus)
            .on_key_down(cx.listener(Self::menu_key_down))
            .children(items);
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .bg(rgba(0x00000000))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_menu(cx))),
            )
            .child(div().absolute().left(px(placed.x)).top(px(placed.y)).child(card))
            .into_any_element()
    }

    pub(super) fn render_template_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.template_picker_open {
            return div();
        }
        let theme = self.current_theme();
        let entries = self.picker_entries();
        let selected_index = self.template_picker_active.min(entries.len().saturating_sub(1));
        let selected = entries.get(selected_index).map(|(_, entry)| entry.clone());
        let target_title = self
            .template_picker_target
            .as_ref()
            .and_then(|id| self.note_by_id(id))
            .map(|note| {
                if note.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    note.title.trim().to_string()
                }
            })
            .unwrap_or_default();
        let mut list_rows: Vec<AnyElement> = Vec::new();
        let mut last_category = String::new();
        let mut row_index = 0usize;
        for (index, (group, entry)) in entries.iter().enumerate() {
            if *group != last_category {
                list_rows.push(
                    div()
                        .w_full()
                        .px(px(6.))
                        .py(px(8.))
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_3())
                        .child(group.to_uppercase())
                        .into_any_element(),
                );
                last_category = group.clone();
                row_index += 1;
            }
            let active = index == selected_index;
            let name = entry.name.clone();
            let description = entry.description.clone();
            let mut meta_parts = vec![entry.category.clone()];
            let status = status_label(&entry.status);
            if status != "No status" {
                meta_parts.push(status.to_string());
            }
            if entry.tags.is_empty() {
                meta_parts.push("No tags".to_string());
            } else {
                meta_parts.push(entry.tags.join(", "));
            }
            let meta = meta_parts.join(" · ");
            let this_row = row_index;
            list_rows.push(
                div()
                    .id(SharedString::from(format!("template-picker-row-{index}")))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(7.))
                    .bg(if active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.template_picker_active = index;
                        this.template_picker_scroll.scroll_to_item(this_row);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme.accent_text())
                                    .child(if entry.kind == "custom" { "Custom" } else { "Built-in" }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_3())
                            .child(meta),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(relative(1.35))
                            .text_color(theme.text_2())
                            .child(
                                if description.chars().count() > 160 {
                                    format!("{}…", description.chars().take(160).collect::<String>())
                                } else {
                                    description
                                },
                            ),
                    )
                    .into_any_element(),
            );
            row_index += 1;
        }
        if entries.is_empty() {
            list_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .px(px(20.))
                    .py(px(40.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child(icon_color(LucideIcon::Search, 20., theme.text_3()))
                    .child(if self.template_picker_query.trim().is_empty() {
                        "No templates yet — create one with the + button or fork a built-in.".to_string()
                    } else {
                        format!("No templates match “{}”", self.template_picker_query)
                    })
                    .into_any_element(),
            );
        }
        let preview = match &selected {
            Some(entry) => {
                let blocks = parse_preview_body(&self.data, &entry.body);
                let mut tasks = 0usize;
                let children =
                    self.render_blocks(&blocks, &theme, theme.text_2(), false, false, cx, &mut tasks);
                let body = div()
                    .id("template-picker-preview-body")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(16.))
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .children(children);
                let badges = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_3())
                            .child(if entry.kind == "custom" { "Custom" } else { "Built-in" }),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .text_color(theme.text_3())
                            .child(entry.category.clone()),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .text_color(theme.text_3())
                            .child(status_label(&entry.status)),
                    );
                div()
                    .flex()
                    .flex_col()
                    .h_full()
                    .border_l_1()
                    .border_color(theme.border_subtle())
                    .bg(theme.list())
                    .child(
                        div()
                            .flex_none()
                            .px(px(16.))
                            .py(px(14.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child(entry.name.clone()),
                            )
                            .child(badges)
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(relative(1.45))
                                    .text_color(theme.text_3())
                                    .child(entry.description.clone()),
                            ),
                    )
                    .child(body)
                    .into_any_element()
            }
            None => div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .text_color(theme.text_3())
                .child(icon_color(LucideIcon::LayoutTemplate, 26., theme.text_3()))
                .child("Select a template to preview it")
                .into_any_element(),
        };
        let create_key = selected.as_ref().map(|entry| entry.key.clone());
        let apply_key = selected.as_ref().map(|entry| entry.key.clone());
        let apply_target = self.template_picker_target.clone();
        let target_is_some = apply_target.is_some();
        let create_button = div()
            .id(SharedString::from("template-picker-create-button"))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(7.))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.accent_contrast())
            .bg(theme.accent())
            .hover(|s| s.bg(theme.accent()))
            .on_click(cx.listener(move |this, _event, window, cx| {
                let Some(key) = create_key.clone() else {
                    return;
                };
                this.close_template_picker(cx);
                this.create_note_from_template_key(&key, window, cx);
            }))
            .child("Create New Note");
        let mut actions = vec![
            div()
                .id(SharedString::from("template-picker-cancel-button"))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(7.))
                .text_size(px(12.))
                .text_color(theme.text_2())
                .hover(|s| s.bg(theme.hover()))
                .on_click(cx.listener(|this, _event, _, cx| this.close_template_picker(cx)))
                .child("Cancel")
                .into_any_element(),
        ];
        if let (Some(key), Some(note_id)) = (apply_key, apply_target) {
            actions.push(
                div()
                    .id(SharedString::from("template-picker-apply-button"))
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(7.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text())
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _event, window, cx| {
                        this.close_template_picker(cx);
                        this.apply_template_to_note(&note_id, &key, window, cx);
                    }))
                    .child("Apply to This Note")
                    .into_any_element(),
            );
        }
        actions.push(create_button.into_any_element());
        let footer = div()
            .flex_none()
            .h(px(50.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(16.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(11.5))
                    .line_height(relative(1.4))
                    .text_color(theme.text_3())
                    .child(if target_is_some {
                        format!(
                            "Applying to “{}” — Enter applies, Mod+Enter creates a new note.",
                            target_title
                        )
                    } else {
                        "A new note will be created from the template — Mod+Enter always creates a new note.".to_string()
                    }),
            )
            .child(div().flex().items_center().gap(px(8.)).children(actions));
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
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}))
            .child(
                div()
                    .id("template-picker-card")
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_template_picker(cx)))
                    .w(px(900.))
                    .max_w_full()
                    .h(px(580.))
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(13.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        lucide(LucideIcon::LayoutTemplate)
                                            .size(px(17.))
                                            .text_color(theme.accent_text()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text())
                                            .child("Use Template"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("template-picker-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::X, 15., theme.text_3()))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_template_picker(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(9.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                lucide(LucideIcon::Search)
                                    .size(px(14.))
                                    .text_color(theme.text_3()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .gap(px(1.))
                                    .text_size(px(13.))
                                    .text_color(if self.template_picker_query.is_empty() {
                                        theme.text_3()
                                    } else {
                                        theme.text()
                                    })
                                    .child(if self.template_picker_query.is_empty() {
                                        "Search templates…".to_string()
                                    } else {
                                        self.template_picker_query.clone()
                                    })
                                    .child(div().w(px(1.5)).h(px(15.)).bg(theme.text())),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme.text_3())
                                    .child("Esc to close"),
                            ),
                    )
                    .child(
                        div()
                            .id("template-picker-body")
                            .flex_1()
                            .min_h(px(0.))
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .id("template-picker-list")
                                    .w(px(400.))
                                    .flex_shrink_0()
                                    .h_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.template_picker_scroll)
                                    .px(px(8.))
                                    .py(px(6.))
                                    .track_focus(&self.template_picker_focus)
                                    .on_key_down(cx.listener(Self::template_picker_key_down))
                                    .children(list_rows),
                            )
                            .child(preview),
                    )
                    .child(footer),
            )
    }

    pub(super) fn render_link_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.link_picker_open {
            return div();
        }
        let theme = self.current_theme();
        let notes = self.filtered_link_notes();
        let active = self.link_picker_active.min(notes.len().saturating_sub(1));
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, note) in notes.iter().enumerate() {
            let is_active = index == active;
            let id = note.id.clone();
            let title = note.title.clone();
            let book = self
                .data
                .notebooks
                .iter()
                .find(|b| b.id == note.bookId)
                .map(|b| b.name.clone())
                .unwrap_or_default();
            rows.push(
                div()
                    .id(SharedString::from(format!("link-picker-row-{index}")))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(7.))
                    .bg(if is_active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.close_link_picker(cx);
                        this.insert_note_link(&id, window, cx);
                    }))
                    .child(
                        lucide(LucideIcon::FileText)
                            .size(px(14.))
                            .text_color(theme.text_3()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(theme.text())
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme.text_3())
                                    .child(book),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if notes.is_empty() {
            rows.push(
                div()
                    .px(px(16.))
                    .py(px(28.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child("No notes match")
                    .into_any_element(),
            );
        }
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
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}))
            .child(
                div()
                    .id("link-picker-card")
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_link_picker(cx)))
                    .w(px(520.))
                    .max_w_full()
                    .h(px(420.))
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(13.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child("Link to note"),
                            )
                            .child(
                                div()
                                    .id("link-picker-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::X, 15., theme.text_3()))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_link_picker(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(9.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                lucide(LucideIcon::Search)
                                    .size(px(14.))
                                    .text_color(theme.text_3()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .gap(px(1.))
                                    .text_size(px(13.))
                                    .text_color(if self.link_picker_query.is_empty() {
                                        theme.text_3()
                                    } else {
                                        theme.text()
                                    })
                                    .child(if self.link_picker_query.is_empty() {
                                        "Search notes…".to_string()
                                    } else {
                                        self.link_picker_query.clone()
                                    })
                                    .child(div().w(px(1.5)).h(px(15.)).bg(theme.text())),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme.text_3())
                                    .child("Esc to close"),
                            ),
                    )
                    .child(
                        div()
                            .id("link-picker-list")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .track_scroll(&self.link_picker_scroll)
                            .px(px(8.))
                            .py(px(6.))
                            .track_focus(&self.link_picker_focus)
                            .on_key_down(cx.listener(Self::link_picker_key_down))
                            .children(rows),
                    ),
            )
    }

    pub(super) fn render_dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.current_theme();
        let Some(dialog) = self.dialog.clone() else {
            return div();
        };
        let (heading, subtitle, icon, submit_label, danger, enabled) =
            self.dialog_meta(&dialog);
        let disabled = !enabled;
        let body = self.dialog_body(&dialog, &theme, window, cx);
        let cancel_id = "dialog-cancel";
        let submit_id = "dialog-submit";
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
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}))
            .child(
                div()
                    .id("dialog-card")
                    .track_focus(&self.dialog_focus)
                    .capture_key_down(cx.listener(Self::dialog_key_down))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.close_dialog(cx);
                    }))
                    .w(px(460.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_start()
                            .gap(px(11.))
                            .px(px(20.))
                            .py(px(16.))
                            .child(
                                div()
                                    .size(px(30.))
                                    .rounded(px(8.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme.hover())
                                    .text_color(if danger {
                                        theme.danger_text()
                                    } else {
                                        theme.text_2()
                                    })
                                    .child(icon_color(icon, 17., if danger { theme.danger_text() } else { theme.text_2() })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(px(15.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .line_height(relative(1.35))
                                                    .text_color(theme.text())
                                                    .child(heading),
                                            )
                                            .child(if subtitle.is_empty() {
                                                div()
                                            } else {
                                                div()
                                                    .text_size(px(12.))
                                                    .line_height(relative(1.45))
                                                    .text_color(theme.text_3())
                                                    .child(subtitle)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("dialog-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(icon_color(LucideIcon::X, 15., theme.text_3()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close_dialog(cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("dialog-body")
                            .flex_none()
                            .max_h(px(420.))
                            .overflow_y_scroll()
                            .px(px(20.))
                            .py(px(4.))
                            .child(body),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_end()
                            .flex_wrap()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(16.))
                            .child(
                                div()
                                    .id(cancel_id)
                                    .h(px(32.))
                                    .px(px(13.))
                                    .rounded(px(7.))
                                    .bg(theme.hover())
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text())
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover_strong()))
                                    .child("Cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close_dialog(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id(submit_id)
                                    .h(px(32.))
                                    .px(px(13.))
                                    .rounded(px(7.))
                                    .bg(if danger { theme.danger() } else { theme.accent() })
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if danger { rgba(0xFFFFFFFF) } else { theme.accent_contrast() })
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .opacity(if disabled { 0.5 } else { 1.0 })
                                    .hover(|s| {
                                        if !disabled {
                                            if danger {
                                                s.bg(theme.danger())
                                            } else {
                                                s.bg(theme.accent())
                                            }
                                        } else {
                                            s
                                        }
                                    })
                                    .child(submit_label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if !disabled {
                                            this.submit_dialog(window, cx);
                                        }
                                    })),
                            ),
                    ),
            )
    }

    pub(super) fn render_toasts(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        if self.toasts.is_empty() {
            return div().into_any_element();
        }
        let mut stack = div()
            .absolute()
            .right(px(16.))
            .bottom(px(16.))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(8.))
            .max_w(px(380.));
        for toast in &self.toasts {
            let id = toast.id;
            let message = toast.message.clone();
            let icon = match toast.kind {
                ToastKind::Success => LucideIcon::CircleCheck,
                ToastKind::Error => LucideIcon::TriangleAlert,
                ToastKind::Info => LucideIcon::Info,
            };
            let color = match toast.kind {
                ToastKind::Success => theme.success(),
                ToastKind::Error => theme.danger_text(),
                ToastKind::Info => theme.text_2(),
            };
            let mut toast_element = div()
                .id(format!("toast-{id}"))
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(10.))
                .bg(theme.elevated())
                .border_1()
                .border_color(theme.border())
                .shadow_md()
                .child(lucide(icon).size(px(16.)).flex_shrink_0().text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(12.5))
                        .line_height(relative(1.4))
                        .text_color(theme.text())
                        .child(message),
                )
                .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                    this.dismiss_toast(id, cx);
                }));
            let toast_action: Option<(String, ToastAction)> = toast.action.clone();
            if let Some((label, action)) = toast_action {
                let id_action = id;
                let payload = action;
                toast_element = toast_element.child(
                    div()
                        .id("toast-action")
                        .h(px(24.))
                        .px(px(9.))
                        .rounded(px(6.))
                        .bg(theme.accent_soft())
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.accent_text())
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.hover_strong()))
                        .child(label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.dismiss_toast(id_action, cx);
                            this.run_toast_action(payload.clone(), window, cx);
                        })),
                );
            }
            toast_element = toast_element.child(
                div()
                    .id("toast-close")
                    .size(px(20.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.text_3())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(icon_color(LucideIcon::X, 13., theme.text_3()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dismiss_toast(id, cx);
                    })),
            );
            stack = stack.child(toast_element);
        }
        stack.into_any_element()
    }
}

#[cfg(test)]
mod menu_placement_tests {
    use super::place_menu;

    #[test]
    fn opens_below_when_there_is_room() {
        let placed = place_menu(100.0, 100.0, 220.0, 300.0, 1000.0, 800.0);
        assert_eq!(placed.x, 100.0);
        assert_eq!(placed.y, 104.0);
        assert_eq!(placed.width, 220.0);
        assert_eq!(placed.height, 300.0);
    }

    #[test]
    fn flips_above_when_bottom_would_overflow() {
        let placed = place_menu(100.0, 700.0, 220.0, 300.0, 1000.0, 800.0);
        assert_eq!(placed.y, 396.0);
        assert!(placed.y + placed.height <= 800.0 - 8.0);
    }

    #[test]
    fn shifts_left_near_the_right_edge() {
        let placed = place_menu(900.0, 100.0, 220.0, 200.0, 1000.0, 800.0);
        assert_eq!(placed.x, 772.0);
        assert!(placed.x + placed.width <= 1000.0 - 8.0);
    }

    #[test]
    fn clamps_height_when_neither_side_fits() {
        let placed = place_menu(100.0, 700.0, 220.0, 790.0, 1000.0, 800.0);
        assert_eq!(placed.height, 784.0);
        assert_eq!(placed.y, 8.0);
        assert!(placed.y + placed.height <= 800.0);
    }

    #[test]
    fn keeps_inside_the_left_edge() {
        let placed = place_menu(-50.0, 100.0, 220.0, 200.0, 1000.0, 800.0);
        assert_eq!(placed.x, 8.0);
    }
}
