use super::*;

impl InkwellShell {
    pub(super) fn render_inlines(
        &self,
        inlines: &[Inline],
        theme: &Theme,
        base_color: Rgba,
        size: gpui::Pixels,
        weight: FontWeight,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .text_size(size)
            .font_weight(weight)
            .text_color(base_color);
        for (i, inline) in inlines.iter().enumerate() {
            let mut chunk = div()
                .id(SharedString::from(format!("inline-{i}")))
                .text_color(base_color);
            let mut click: Option<Box<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>> = None;
            if let Some(label) = &inline.sup {
                chunk = chunk
                    .text_size(px(9.5))
                    .text_color(theme.text_3())
                    .child(format!("[{label}]"));
            }
            if inline.code {
                chunk = chunk
                    .font_family("Menlo")
                    .text_size(px(f32::from(size) * 0.85))
                    .bg(theme.code())
                    .border_1()
                    .border_color(theme.border_subtle())
                    .rounded(px(5.))
                    .px(px(4.))
                    .py(px(1.))
                    .text_color(theme.text());
            } else if inline.math {
                chunk = chunk
                    .font_family("Menlo")
                    .italic()
                    .text_color(theme.preview.link);
            }
            if inline.bold {
                chunk = chunk.font_weight(FontWeight::BOLD);
            }
            if inline.italic {
                chunk = chunk.italic();
            }
            if inline.strike {
                chunk = chunk.line_through().text_color(theme.text_3());
            }
            if let Some(link) = &inline.link {
                chunk = chunk.text_color(theme.preview.link).underline();
                if let Some(note_id) = link.strip_prefix("inkwell://note/") {
                    let note_id = note_id.to_string();
                    click = Some(Box::new(move |this, window, cx| {
                        this.open_note_link(&note_id, window, cx);
                    }));
                } else if link.starts_with("http://")
                    || link.starts_with("https://")
                    || link.starts_with("mailto:")
                {
                    let url = link.clone();
                    click = Some(Box::new(move |_this, _window, cx| {
                        cx.open_url(&url);
                    }));
                }
            }
            if let Some(action) = click {
                chunk = chunk.cursor_pointer().on_click(cx.listener(
                    move |this, _, window, cx| {
                        action(this, window, cx);
                    },
                ));
            }
            chunk = chunk.child(inline.text.clone());
            row = row.child(chunk);
        }
        row
    }

    pub(super) fn render_code_block(
        &self,
        lang: &str,
        code: &str,
        idx: usize,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let spans = highlight::highlight_code_spans(code, lang);
        let lang_label = if lang.trim().is_empty() {
            "TEXT".to_string()
        } else {
            lang.trim().to_uppercase()
        };
        let copy_text = code.to_string();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(30.))
            .pl(px(12.))
            .pr(px(6.))
            .bg(theme.code_header())
            .border_b_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .font_family("Menlo")
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_3())
                    .child(lang_label),
            )
            .child(
                div()
                    .id(("copy-code", idx))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child("Copy")
                    .on_click(cx.listener(move |_this, _, _window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                    })),
            );

        let mut lines: Vec<(usize, &str)> = Vec::new();
        let mut offset = 0usize;
        for line in code.split('\n') {
            lines.push((offset, line));
            offset += line.len() + 1;
        }
        if code.ends_with('\n') || code.is_empty() {
            lines.pop();
        }
        let body = div()
            .id(("code-body", idx))
            .px(px(14.))
            .py(px(12.))
            .overflow_x_scroll()
            .flex()
            .flex_col()
            .children(lines.iter().map(|(start, line)| {
                code_line_element(line, *start, &spans, theme)
            }));
        if lines.is_empty() {
            // Keep an empty code block visually sized.
            let _ = body;
        }
        div()
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border_subtle())
            .bg(theme.code())
            .overflow_hidden()
            .child(header)
            .child(body)
    }

    pub(super) fn render_math_block(
        &self,
        code: &str,
        idx: usize,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let copy_text = code.to_string();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(30.))
            .pl(px(12.))
            .pr(px(6.))
            .bg(theme.code_header())
            .border_b_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .font_family("Menlo")
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_3())
                    .child("MATH"),
            )
            .child(
                div()
                    .id(("copy-math", idx))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child("Copy")
                    .on_click(cx.listener(move |_this, _, _window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                    })),
            );
        div()
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border_subtle())
            .bg(theme.code())
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .id(("math-body", idx))
                    .w_full()
                    .px(px(18.))
                    .py(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .font_family("Menlo")
                            .italic()
                            .text_size(px(19.))
                            .text_color(theme.text())
                            .child(code.to_string()),
                    ),
            )
    }

    pub(super) fn render_blocks(
        &self,
        blocks: &[Block],
        theme: &Theme,
        base_color: Rgba,
        interactive: bool,
        tight: bool,
        cx: &mut Context<Self>,
        tasks: &mut usize,
    ) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        for (idx, block) in blocks.iter().enumerate() {
            let first = idx == 0;
            match block {
                Block::Heading { level, inlines } => {
                    let (size, mt, mb): (f32, f32, f32) = match level {
                        1 => (27.75, if first { 0.0 } else { 43.0 }, 16.6),
                        2 => (21.3, if first { 0.0 } else { 33.0 }, 12.8),
                        3 => (18.0, if first { 0.0 } else { 28.0 }, 10.8),
                        4 => (15.75, if first { 0.0 } else { 24.0 }, 9.5),
                        5 => (14.25, if first { 0.0 } else { 22.0 }, 8.5),
                        _ => (13.2, if first { 0.0 } else { 20.0 }, 8.0),
                    };
                    let row = self
                        .render_inlines(
                            inlines,
                            theme,
                            theme.preview.heading,
                            px(size),
                            FontWeight::BOLD,
                            cx,
                        )
                        .mt(px(if tight { mt * 0.5 } else { mt }))
                        .mb(px(if tight { mb * 0.5 } else { mb }));
                    let mut el = div().flex().flex_col().child(row);
                    if *level <= 2 {
                        el = el
                            .pb(px(6.))
                            .mb(px(if tight { 6. } else { 12. }))
                            .border_b_1()
                            .border_color(theme.border_subtle());
                    }
                    out.push(el.into_any_element());
                }
                Block::Paragraph(inlines) => {
                    let row = self.render_inlines(
                        inlines,
                        theme,
                        base_color,
                        px(15.),
                        FontWeight::NORMAL,
                        cx,
                    );
                    let el = div().flex().flex_col().mb(px(if tight { 6. } else { 15. })).child(row);
                    out.push(el.into_any_element());
                }
                Block::Code { lang, code } => {
                    let is_math = lang.trim().eq_ignore_ascii_case("math");
                    let mut el = if is_math {
                        self.render_math_block(code, idx, theme, cx)
                    } else {
                        self.render_code_block(lang, code, idx, theme, cx)
                    };
                    el = el.mb(px(if tight { 8. } else { 18. }));
                    out.push(el.into_any_element());
                }
                Block::Footnote { label, blocks } => {
                    let content = self.render_blocks(
                        blocks,
                        theme,
                        theme.text_2(),
                        interactive,
                        true,
                        cx,
                        tasks,
                    );
                    out.push(
                        div()
                            .mb(px(if tight { 4. } else { 10. }))
                            .flex()
                            .flex_row()
                            .gap(px(8.))
                            .items_start()
                            .child(
                                div()
                                    .id(SharedString::from(format!("footnote-label-{label}")))
                                    .w(px(24.))
                                    .flex_shrink_0()
                                    .pt(px(1.))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child(label.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .text_size(px(13.))
                                    .line_height(relative(1.55))
                                    .text_color(theme.text_2())
                                    .children(content),
                            )
                            .into_any_element(),
                    );
                }
                Block::Quote(inner) => {
                    let content = self.render_blocks(
                        inner,
                        theme,
                        theme.text_2(),
                        interactive,
                        true,
                        cx,
                        tasks,
                    );
                    out.push(
                        div()
                            .mb(px(if tight { 8. } else { 15. }))
                            .flex()
                            .flex_row()
                            .items_stretch()
                            .child(
                                div()
                                    .w(px(3.))
                                    .flex_shrink_0()
                                    .rounded(px(1.5))
                                    .bg(theme.preview.quote_bar),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .pl(px(16.))
                                    .flex()
                                    .flex_col()
                                    .children(content),
                            )
                            .into_any_element(),
                    );
                }
                Block::List {
                    ordered,
                    start,
                    items,
                } => {
                    let mut rows: Vec<AnyElement> = Vec::new();
                    for (i, item) in items.iter().enumerate() {
                        let marker: AnyElement = if let Some(checked) = item.task {
                            let task_index = *tasks;
                            *tasks += 1;
                            let mut cb = div()
                                .id(("task-checkbox", task_index))
                                .mt(px(3.))
                                .w(px(16.))
                                .h(px(16.))
                                .flex_shrink_0()
                                .rounded(px(4.5))
                                .border_1()
                                .border_color(if checked {
                                    theme.accent()
                                } else {
                                    theme.border_strong()
                                })
                                .flex()
                                .items_center()
                                .justify_center();
                            if checked {
                                cb = cb.bg(theme.accent()).child(
                                    lucide(LucideIcon::Check)
                                        .size(px(11.))
                                        .text_color(theme.accent_contrast()),
                                );
                            } else {
                                cb = cb.bg(theme.input());
                            }
                            if interactive {
                                cb = cb.cursor_pointer().on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.toggle_task(task_index, window, cx);
                                    },
                                ));
                            }
                            cb.into_any_element()
                        } else {
                            let label = if *ordered {
                                format!("{}.", *start + i as u64)
                            } else {
                                "•".to_string()
                            };
                            div()
                                .w(px(22.))
                                .flex_shrink_0()
                                .text_size(px(15.))
                                .text_color(theme.text_3())
                                .child(label)
                                .into_any_element()
                        };
                        let content = div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .children(self.render_blocks(
                                &item.blocks,
                                theme,
                                base_color,
                                interactive,
                                true,
                                cx,
                                tasks,
                            ));
                        rows.push(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .mb(px(4.))
                                .child(marker)
                                .child(content)
                                .into_any_element(),
                        );
                    }
                    out.push(
                        div()
                            .mb(px(if tight { 4. } else { 15. }))
                            .flex()
                            .flex_col()
                            .children(rows)
                            .into_any_element(),
                    );
                }
                Block::Table {
                    alignments,
                    headers,
                    rows,
                } => {
                    let ncols = rows
                        .iter()
                        .map(|r| r.len())
                        .chain(std::iter::once(headers.len()))
                        .max()
                        .unwrap_or(0)
                        .max(1);
                    let cell_el = |cell: &Vec<Inline>,
                                   col: usize,
                                   is_header: bool,
                                   cx: &mut Context<Self>| {
                        let align = alignments.get(col).copied();
                        let mut inline_row = self.render_inlines(
                            cell,
                            theme,
                            if is_header { theme.text() } else { base_color },
                            px(13.95),
                            if is_header {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            },
                            cx,
                        );
                        if matches!(align, Some(preview::Alignment::Center)) {
                            inline_row = inline_row.justify_center();
                        } else if matches!(align, Some(preview::Alignment::Right)) {
                            inline_row = inline_row.justify_end();
                        }
                        let mut c = div()
                            .flex_1()
                            .min_w(px(0.))
                            .px(px(12.))
                            .py(px(8.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(inline_row);
                        if col > 0 {
                            c = c
                                .border_l_1()
                                .border_color(theme.border_subtle());
                        }
                        if is_header {
                            c = c.bg(theme.code_header());
                        }
                        c
                    };
                    let header_row = div().flex().items_stretch().children(
                        (0..ncols).map(|col| {
                            let cell = headers.get(col).cloned().unwrap_or_default();
                            cell_el(&cell, col, true, cx)
                        }),
                    );
                    let body_rows = rows.iter().map(|row| {
                        div().flex().items_stretch().children((0..ncols).map(|col| {
                            let cell = row.get(col).cloned().unwrap_or_default();
                            cell_el(&cell, col, false, cx)
                        }))
                    });
                    out.push(
                        div()
                            .mb(px(18.))
                            .rounded(px(9.))
                            .border_1()
                            .border_color(theme.border_subtle())
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(header_row)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .children(body_rows),
                            )
                            .into_any_element(),
                    );
                }
                Block::Rule => {
                    out.push(
                        div()
                            .h(px(1.))
                            .bg(theme.preview.hr)
                            .my(px(27.))
                            .into_any_element(),
                    );
                }
                Block::Html(html) => {
                    out.push(
                        div()
                            .mb(px(15.))
                            .font_family("Menlo")
                            .text_size(px(12.5))
                            .text_color(theme.text_3())
                            .child(html.trim().to_string())
                            .into_any_element(),
                    );
                }
            }
        }
        out
    }

    pub(super) fn preview_blocks_for(&mut self, body: &str) -> Vec<Block> {
        if let Some((cached, blocks)) = &self.preview_cache
            && cached == body
        {
            return blocks.clone();
        }
        let blocks = parse_preview_body(&self.data, body);
        self.preview_cache = Some((body.to_string(), blocks.clone()));
        blocks
    }

    // ---- editor pane ----
}
