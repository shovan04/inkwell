use super::*;

impl InkwellShell {
    pub(super) fn jump_to_preview_heading(&mut self, anchor: &str, cx: &mut Context<Self>) {
        let Some((_, blocks)) = &self.preview_cache else { return; };
        let mut seen = HashMap::<String, usize>::new();
        for (index, block) in blocks.iter().enumerate() {
            if let Block::Heading { inlines, .. } = block {
                let title: String = inlines.iter().map(|i| i.text.as_str()).collect();
                let mut slug = String::new();
                for ch in title.trim().to_lowercase().chars() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                        slug.push(ch);
                    } else if ch.is_whitespace() {
                        slug.push('-');
                    }
                }
                let count = seen.entry(slug.clone()).or_default();
                let id = if *count == 0 { slug } else { format!("{slug}-{count}") };
                *count += 1;
                if id.eq_ignore_ascii_case(anchor) {
                    self.preview_scroll.scroll_to_top_of_item(index);
                    cx.notify();
                    return;
                }
            }
        }
    }

    fn render_inlines(
        &self,
        inlines: &[Inline],
        theme: &Theme,
        base_color: Rgba,
        size: Pixels,
        weight: FontWeight,
        cx: &mut Context<Self>,
        paragraph_ids: &std::cell::Cell<usize>,
    ) -> Div {
        if inlines.iter().any(|inline| inline.image.is_some()) {
            let mut row = div().w_full().flex().flex_col().gap(px(6.));
            for group in inlines.chunk_by(|a, b| a.image.is_none() && b.image.is_none()) {
                let inline = &group[0];
                if let Some(url) = &inline.image {
                    let alt = if inline.text.is_empty() { "Image" } else { &inline.text };
                    let image = crate::attachments::preview_image(url, &self.data.attachments);
                    if image.is_none() && ["https://", "http://"].iter().any(|prefix| url.starts_with(prefix)) {
                        let mut link = inline.clone();
                        link.link = link.image.take();
                        row = row.child(self.render_inlines(&[link], theme, base_color, size, weight, cx, paragraph_ids));
                        continue;
                    }
                    let id = paragraph_ids.get();
                    paragraph_ids.set(id + 1);
                    row = row.child(
                        div()
                            .id(("preview-image", id))
                            .min_w(px(0.))
                            .role(gpui::Role::Image)
                            .aria_label(alt.to_owned())
                            .child(if let Some(image) = image {
                                let fallback = format!("Image unavailable: {alt}");
                                gpui::img(image)
                                    .id(("preview-image-data", id))
                                    .max_w_full()
                                    .max_h(px(520.))
                                    .object_fit(gpui::ObjectFit::Contain)
                                    .with_fallback(move || div().child(fallback.clone()).into_any_element())
                                    .into_any_element()
                            } else {
                                div().text_color(theme.text_3()).child(alt.to_owned()).into_any_element()
                            }),
                    );
                } else {
                    row = row.child(self.render_inlines(group, theme, base_color, size, weight, cx, paragraph_ids));
                }
            }
            return row;
        }
        // GPUI text runs cannot contain inline images. Wrap individual words and
        // typeset math images together so formulas can flow with surrounding text.
        if inlines.iter().any(|inline| inline.math) {
            let mut row = div().w_full().flex().flex_wrap().items_baseline().text_size(size);
            for inline in inlines {
                if inline.math {
                    let element = self.rich_content("math-inline", &inline.text, theme, cx)
                        .unwrap_or_else(|| div().child(inline.text.clone()));
                    row = row.child(element);
                } else {
                    for word in inline.text.split_inclusive(' ') {
                        let mut part = inline.clone();
                        part.text = word.to_string();
                        row = row.child(self.render_inlines(
                            &[part], theme, base_color, size, weight, cx, paragraph_ids
                        ).w_auto().flex_shrink_0());
                    }
                }
            }
            return row;
        }
        let mut text = String::new();
        let mut runs = Vec::new();
        let mut link_ranges = Vec::new();
        let mut links = Vec::new();
        for inline in inlines {
            let start = text.len();
            if let Some(label) = &inline.sup {
                text.push('[');
                text.push_str(label);
                text.push(']');
            } else if inline.math {
                text.push_str(&inline.text);
            } else {
                text.push_str(&inline.text);
            }
            let len = text.len() - start;
            if len == 0 {
                continue;
            }
            let family = if inline.math { "Times New Roman" } else if inline.code { "Menlo" } else { ".SystemUIFont" };
            let mut font = gpui::font(family);
            font.weight = if inline.bold { FontWeight::BOLD } else { weight };
            if inline.italic || inline.math {
                font.style = gpui::FontStyle::Italic;
            }
            let color = if inline.link.is_some() {
                theme.preview.link
            } else if inline.code && !inline.math {
                theme.syntax.variable
            } else if inline.strike || inline.sup.is_some() {
                theme.text_3()
            } else {
                base_color
            };
            if let Some(link) = &inline.link {
                if ["inkwell://note/", "https://", "http://", "mailto:", "#"]
                    .iter()
                    .any(|prefix| link.starts_with(prefix))
                {
                    link_ranges.push(start..text.len());
                    links.push(link.clone());
                }
            }
            runs.push(gpui::TextRun {
                len,
                font,
                color: color.into(),
                background_color: if inline.highlight {
                    Some(theme.highlight_background().into())
                } else {
                    None
                },
                underline: inline.link.as_ref().map(|_| gpui::UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                }),
                strikethrough: inline.strike.then(|| gpui::StrikethroughStyle {
                    thickness: px(1.),
                    ..Default::default()
                }),
            });
        }

        let ranges = search::highlight_ranges(&text, &self.palette_note_highlights);
        let runs = editor::highlight_search_runs(runs, &ranges, 0, theme.highlight_background());
        let styled = StyledText::new(text).with_runs(runs);
        let row = div().w_full().min_w(px(0.)).text_size(size).line_height(relative(1.5));
        if links.is_empty() {
            return row.child(styled);
        }
        let id = paragraph_ids.get();
        paragraph_ids.set(id + 1);
        let shell = cx.weak_entity();
        row.child(gpui::InteractiveText::new(("markdown-paragraph", id), styled).on_click(
            link_ranges,
            move |index, window, cx| {
                if let Some(note_id) = links[index].strip_prefix("inkwell://note/") {
                    let _ = shell.update(cx, |this, cx| this.open_note_link(note_id, window, cx));
                } else if let Some(anchor) = links[index].strip_prefix('#') {
                    let _ = shell.update(cx, |this, cx| this.jump_to_preview_heading(anchor, cx));
                } else {
                    cx.open_url(&links[index]);
                }
            },
        ))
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
                code_line_element(line, *start, &spans, theme, &self.palette_note_highlights)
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
            .child(self.rich_content("math", code, theme, cx).unwrap_or_else(|| div().p(px(14.)).font_family("Menlo").text_color(theme.text()).child(code.to_string())))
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
        self.render_blocks_inner(blocks, theme, base_color, interactive, tight, cx, tasks, &Default::default())
    }

    fn render_blocks_inner(
        &self,
        blocks: &[Block],
        theme: &Theme,
        base_color: Rgba,
        interactive: bool,
        tight: bool,
        cx: &mut Context<Self>,
        tasks: &mut usize,
        paragraph_ids: &std::cell::Cell<usize>,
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
                            paragraph_ids,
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
                            paragraph_ids,
                    );
                    let el = div().flex().flex_col().mb(px(if tight { 6. } else { 15. })).child(row);
                    out.push(el.into_any_element());
                }
                Block::Code { lang, code } => {
                    let is_math = lang.trim().eq_ignore_ascii_case("math");
                    let mut el = if is_math {
                        self.render_math_block(code, idx, theme, cx)
                    } else if lang.trim().eq_ignore_ascii_case("mermaid") {
                        self.rich_content("mermaid", code, theme, cx).unwrap_or_else(|| self.render_code_block(lang, code, idx, theme, cx))
                    } else {
                        self.render_code_block(lang, code, idx, theme, cx)
                    };
                    el = el.mb(px(if tight { 8. } else { 18. }));
                    out.push(el.into_any_element());
                }
                Block::Footnote { label, blocks } => {
                    let content = self.render_blocks_inner(
                        blocks,
                        theme,
                        theme.text_2(),
                        interactive,
                        true,
                        cx,
                        tasks,
                        paragraph_ids,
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
                    let content = self.render_blocks_inner(
                        inner,
                        theme,
                        theme.text_2(),
                        interactive,
                        true,
                        cx,
                        tasks,
                        paragraph_ids,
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
                            .children(self.render_blocks_inner(
                                &item.blocks,
                                theme,
                                base_color,
                                interactive,
                                true,
                                cx,
                                tasks,
                                paragraph_ids,
                            ));
                        rows.push(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .gap(px(if item.task.is_some() { 8. } else { 0. }))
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
                    // Preserve readable cell widths in split view. Wide tables
                    // scroll horizontally as a unit instead of breaking shortcuts.
                    let widths: Vec<f32> = (0..ncols).map(|col| {
                        headers.get(col).into_iter().chain(rows.iter().filter_map(|r| r.get(col)))
                            .map(|cell| cell.iter().map(|i| i.text.chars().count() as f32
                                * if i.code { 8.5 } else { 7.6 }).sum::<f32>())
                            .chain(headers.get(col).map(|cell| cell.iter()
                                .map(|i| i.text.chars().count() as f32 * 8.0).sum::<f32>()))
                            .fold(64.0_f32, f32::max).min(260.0) + 24.0
                    }).collect();
                    let table_min: f32 = widths.iter().sum();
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
                            paragraph_ids,
                        );
                        if matches!(align, Some(preview::Alignment::Center)) {
                            inline_row = inline_row.text_center();
                        } else if matches!(align, Some(preview::Alignment::Right)) {
                            inline_row = inline_row.text_right();
                        }
                        let mut c = div()
                            .flex_1()
                            .min_w(px(widths[col]))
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
                        div().id(("preview-table-scroll", idx)).mb(px(18.)).w_full().overflow_x_scroll().child(
                        div()
                            .w_full().min_w(px(table_min))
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
                        ).into_any_element(),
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
