#![allow(dead_code)]

//! Markdown → structured blocks for the native preview pane.
//!
//! The Electron app rendered Markdown to HTML with markdown-it + plugins and
//! displayed it in a webview. The native port uses `pulldown-cmark` (CommonMark
//! + GFM tables, task lists, strikethrough, math) and turns the event stream
//! into renderable blocks/inlines. Wiki links (`[[Note]]`) are resolved
//! against the workspace before parsing.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
pub use pulldown_cmark::Alignment;

/// A styled inline run inside a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inline {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
    pub image: Option<String>,
    pub math: bool,
    pub highlight: bool,
    /// Footnote reference label, rendered as a superscript when set.
    pub sup: Option<String>,
}

impl Inline {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            strike: false,
            code: false,
            link: None,
            image: None,
            math: false,
            highlight: false,
            sup: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    Code {
        lang: String,
        code: String,
    },
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<ListItem>,
    },
    Table {
        alignments: Vec<Alignment>,
        headers: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Rule,
    Html(String),
    Footnote {
        label: String,
        blocks: Vec<Block>,
    },
}

// ---- text preprocessing ----

pub fn normalize_newlines(src: &str) -> String {
    src.replace("\r\n", "\n").replace('\r', "\n")
}

/// Removes a leading YAML frontmatter block (`--- ... ---`) if present.
pub fn strip_frontmatter(src: &str) -> &str {
    let Some(rest) = src.strip_prefix("---") else {
        return src;
    };
    // Require the rest of the first line to be whitespace only.
    let Some(nl) = rest.find('\n') else {
        return src;
    };
    if !rest[..nl].trim().is_empty() {
        return src;
    }
    let after_first = &rest[nl + 1..];
    // Find a closing `---` line.
    let mut offset = 0usize;
    for line in after_first.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if trimmed == "---" || trimmed == "..." {
            return &after_first[offset + line.len()..];
        }
        offset += line.len();
    }
    src
}

/// Replaces `[[Note title]]` / `[[Note title|alias]]` with Markdown links when
/// the resolver knows the note. Skips fenced code blocks and inline code.
pub fn resolve_wiki_links(
    src: &str,
    resolve: &dyn Fn(&str) -> Option<(String, String)>,
) -> String {
    let mut fence: Option<char> = None;
    let mut out = String::with_capacity(src.len());

    let replace_in_text = |text: &str, out: &mut String| {
        let mut rest = text;
        while let Some(open) = rest.find("[[") {
            out.push_str(&rest[..open]);
            let after = &rest[open + 2..];
            if let Some(close) = after.find("]]") {
                let inner = &after[..close];
                let (raw_title, raw_alias) = match inner.split_once('|') {
                    Some((t, a)) => (t, a),
                    None => (inner, inner),
                };
                let title = raw_title.trim();
                let alias = raw_alias.trim();
                if let Some((id, _)) = resolve(title) {
                    out.push_str(&format!(
                        "[{}](inkwell://note/{})",
                        escape_link_text(alias),
                        id
                    ));
                } else {
                    out.push_str(&rest[open..open + 2 + close + 2]);
                }
                rest = &after[close + 2..];
            } else {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
        out.push_str(rest);
    };

    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let fence_match = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence_match {
            let ch = trimmed.chars().next().unwrap();
            if fence.is_none() {
                fence = Some(ch);
            } else if fence == Some(ch) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if fence.is_some() {
            out.push_str(line);
            continue;
        }
        // Keep inline code spans untouched.
        let mut rest = line;
        while let Some(tick) = rest.find('`') {
            let run = rest[tick..].chars().take_while(|&c| c == '`').count();
            let delim: String = std::iter::repeat_n('`', run).collect();
            if let Some(close_rel) = rest[tick + run..].find(&delim) {
                let end = tick + run + close_rel + run;
                replace_in_text(&rest[..tick], &mut out);
                out.push_str(&rest[tick..end]);
                rest = &rest[end..];
            } else {
                break;
            }
        }
        replace_in_text(rest, &mut out);
    }
    out
}

fn escape_link_text(s: &str) -> String {
    s.replace('[', "\\[").replace(']', "\\]")
}

// ---- event parsing ----

fn push_inline(out: &mut Vec<Inline>, mut inline: Inline) {
    if inline.text.is_empty() && inline.image.is_none() {
        return;
    }
    if let Some(last) = out.last_mut()
        && last.bold == inline.bold
        && last.italic == inline.italic
        && last.strike == inline.strike
        && last.code == inline.code
        && last.image.is_none() && inline.image.is_none()
        && last.link == inline.link
        && last.math == inline.math
        && last.highlight == inline.highlight
        && last.sup == inline.sup
    {
        last.text.push_str(&inline.text);
        return;
    }
    inline.text.shrink_to_fit();
    out.push(inline);
}

/// Skip an unknown Start tag and everything up to its matching End.
fn skip_tag(events: &[Event], pos: &mut usize) {
    let mut depth = 0usize;
    while *pos < events.len() {
        match &events[*pos] {
            Event::Start(_) => depth += 1,
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    *pos += 1;
                    return;
                }
            }
            _ => {}
        }
        *pos += 1;
    }
}

fn parse_inlines(events: &[Event], pos: &mut usize) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    let mut bold = 0usize;
    let mut italic = 0usize;
    let mut strike = 0usize;
    let mut link: Option<String> = None;

    while *pos < events.len() {
        match &events[*pos] {
            Event::End(TagEnd::Strong) => {
                bold = bold.saturating_sub(1);
                *pos += 1;
            }
            Event::End(TagEnd::Emphasis) => {
                italic = italic.saturating_sub(1);
                *pos += 1;
            }
            Event::End(TagEnd::Strikethrough) => {
                strike = strike.saturating_sub(1);
                *pos += 1;
            }
            Event::End(TagEnd::Link) => {
                link = None;
                *pos += 1;
            }
            Event::End(_) => break,
            Event::Start(Tag::Strong) => {
                bold += 1;
                *pos += 1;
            }
            Event::Start(Tag::Emphasis) => {
                italic += 1;
                *pos += 1;
            }
            Event::Start(Tag::Strikethrough) => {
                strike += 1;
                *pos += 1;
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                link = Some(dest_url.to_string());
                *pos += 1;
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let mut image = Inline::plain("");
                image.image = Some(dest_url.to_string());
                *pos += 1;
                while let Some(event) = events.get(*pos) {
                    *pos += 1;
                    match event {
                        Event::End(TagEnd::Image) => break,
                        Event::Text(text) | Event::Code(text) => image.text.push_str(text),
                        Event::SoftBreak | Event::HardBreak => image.text.push(' '),
                        _ => {}
                    }
                }
                push_inline(&mut out, image);
            }
            Event::Start(_) | Event::Rule => break,
            Event::Text(text) => {
                push_inline(
                    &mut out,
                    Inline {
                        text: text.to_string(),
                        bold: bold > 0,
                        italic: italic > 0,
                        strike: strike > 0,
                        code: false,
                        link: link.clone(),
                        image: None,
                        math: false,
            highlight: false,
                        sup: None,
                    },
                );
                *pos += 1;
            }
            Event::Code(code) => {
                push_inline(
                    &mut out,
                    Inline {
                        text: code.to_string(),
                        bold: bold > 0,
                        italic: italic > 0,
                        strike: strike > 0,
                        code: true,
                        link: link.clone(),
                        image: None,
                        math: false,
            highlight: false,
                        sup: None,
                    },
                );
                *pos += 1;
            }
            Event::InlineMath(m) | Event::DisplayMath(m) => {
                push_inline(
                    &mut out,
                    Inline {
                        text: m.to_string(),
                        bold: false,
                        italic: false,
                        strike: false,
                        code: true,
                        link: None,
                        image: None,
                        math: true,
            highlight: false,
                        sup: None,
                    },
                );
                *pos += 1;
            }
            Event::SoftBreak => {
                push_inline(
                    &mut out,
                    Inline {
                        text: " ".into(),
                        bold: bold > 0,
                        italic: italic > 0,
                        strike: strike > 0,
                        code: false,
                        link: link.clone(),
                        image: None,
                        math: false,
            highlight: false,
                        sup: None,
                    },
                );
                *pos += 1;
            }
            Event::HardBreak => {
                push_inline(
                    &mut out,
                    Inline {
                        text: "\n".into(),
                        bold: bold > 0,
                        italic: italic > 0,
                        strike: strike > 0,
                        code: false,
                        link: link.clone(),
                        image: None,
                        math: false,
            highlight: false,
                        sup: None,
                    },
                );
                *pos += 1;
            }
            Event::FootnoteReference(label) => {
                push_inline(
                    &mut out,
                    Inline {
                        text: label.to_string(),
                        bold: false,
                        italic: false,
                        strike: false,
                        code: false,
                        link: None,
                        image: None,
                        math: false,
            highlight: false,
                        sup: Some(label.to_string()),
                    },
                );
                *pos += 1;
            }
            Event::TaskListMarker(_) => {
                *pos += 1;
            }
            Event::Html(_) => {
                *pos += 1;
            }
            Event::InlineHtml(html) => {
                push_inline(&mut out, Inline::plain(html.to_string()));
                *pos += 1;
            }
        }
    }

    // Close style at the end of the inline container if needed (defensive).
    let _ = (bold, italic, strike, link);
    // Highlight can span bold and italic runs. Code and math remain literal.
    let marker_count: usize = out.iter()
        .filter(|i| !i.code && !i.math && i.sup.is_none())
        .map(|i| i.text.matches("==").count()).sum();
    let mut remaining_pairs = marker_count / 2;
    let mut active = false;
    let mut marked = Vec::new();
    for inline in out {
        if inline.code || inline.math || inline.sup.is_some() {
            push_inline(&mut marked, inline);
            continue;
        }
        let mut rest = inline.text.as_str();
        while let Some(pos) = rest.find("==") {
            if !active && remaining_pairs == 0 { break; }
            let mut part = inline.clone();
            part.text = rest[..pos].to_string();
            part.highlight = active;
            push_inline(&mut marked, part);
            if !active { remaining_pairs -= 1; }
            active = !active;
            rest = &rest[pos + 2..];
        }
        let mut part = inline.clone();
        part.text = rest.to_string();
        part.highlight = active;
        push_inline(&mut marked, part);
    }
    marked
}

fn parse_blocks(events: &[Event], pos: &mut usize) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut footnotes: Vec<(String, Vec<Block>)> = Vec::new();
    while *pos < events.len() {
        match &events[*pos] {
            Event::End(_) => break,
            Event::Rule => {
                blocks.push(Block::Rule);
                *pos += 1;
            }
            Event::Start(Tag::Paragraph) => {
                if let Some(Event::DisplayMath(math)) = events.get(*pos + 1) {
                    let code = math.to_string();
                    *pos += 2;
                    if *pos < events.len() {
                        *pos += 1; // End(Paragraph)
                    }
                    blocks.push(Block::Code {
                        lang: "math".into(),
                        code,
                    });
                    continue;
                }
                *pos += 1;
                let inlines = parse_inlines(events, pos);
                if *pos < events.len() {
                    *pos += 1; // End(Paragraph)
                }
                blocks.push(Block::Paragraph(inlines));
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let lvl = heading_level(*level);
                *pos += 1;
                let inlines = parse_inlines(events, pos);
                if *pos < events.len() {
                    *pos += 1; // End(Heading)
                }
                blocks.push(Block::Heading {
                    level: lvl,
                    inlines,
                });
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                *pos += 1;
                let mut code = String::new();
                while *pos < events.len() {
                    match &events[*pos] {
                        Event::End(TagEnd::CodeBlock) => {
                            *pos += 1;
                            break;
                        }
                        Event::Text(t) => {
                            code.push_str(t);
                            *pos += 1;
                        }
                        _ => *pos += 1,
                    }
                }
                blocks.push(Block::Code { lang, code });
            }
            Event::Start(Tag::BlockQuote(_)) => {
                *pos += 1;
                let inner = parse_blocks(events, pos);
                if *pos < events.len() {
                    *pos += 1; // End(BlockQuote)
                }
                blocks.push(Block::Quote(inner));
            }
            Event::Start(Tag::List(start)) => {
                let ordered = start.is_some();
                let start_num = start.unwrap_or(1);
                *pos += 1;
                let mut items: Vec<ListItem> = Vec::new();
                while *pos < events.len() {
                    match &events[*pos] {
                        Event::End(TagEnd::List(_)) => {
                            *pos += 1;
                            break;
                        }
                        Event::Start(Tag::Item) => {
                            *pos += 1;
                            let mut task = None;
                            if let Some(Event::TaskListMarker(checked)) = events.get(*pos) {
                                task = Some(*checked);
                                *pos += 1;
                            }
                            let mut item_blocks = Vec::new();
                            // In loose task lists the marker is inside the opening paragraph.
                            if let (Some(Event::Start(Tag::Paragraph)), Some(Event::TaskListMarker(checked))) =
                                (events.get(*pos), events.get(*pos + 1))
                            {
                                task = Some(*checked);
                                *pos += 2;
                                item_blocks.push(Block::Paragraph(parse_inlines(events, pos)));
                                if matches!(events.get(*pos), Some(Event::End(TagEnd::Paragraph))) {
                                    *pos += 1;
                                }
                            }
                            item_blocks.extend(parse_blocks(events, pos));
                            if *pos < events.len() {
                                *pos += 1; // End(Item)
                            }
                            items.push(ListItem {
                                task,
                                blocks: item_blocks,
                            });
                        }
                        _ => {
                            *pos += 1;
                        }
                    }
                }
                blocks.push(Block::List {
                    ordered,
                    start: start_num,
                    items,
                });
            }
            Event::Start(Tag::Table(alignments)) => {
                let alignments = alignments.clone();
                *pos += 1;
                let mut headers: Vec<Vec<Inline>> = Vec::new();
                let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
                while *pos < events.len() {
                    match &events[*pos] {
                        Event::End(TagEnd::Table) => {
                            *pos += 1;
                            break;
                        }
                        Event::Start(Tag::TableHead) => {
                            *pos += 1;
                            while *pos < events.len() {
                                match &events[*pos] {
                                    Event::End(TagEnd::TableHead) => {
                                        *pos += 1;
                                        break;
                                    }
                                    Event::Start(Tag::TableCell) => {
                                        *pos += 1;
                                        let cell = parse_inlines(events, pos);
                                        if *pos < events.len() {
                                            *pos += 1;
                                        }
                                        headers.push(cell);
                                    }
                                    _ => *pos += 1,
                                }
                            }
                        }
                        Event::Start(Tag::TableRow) => {
                            *pos += 1;
                            let mut row: Vec<Vec<Inline>> = Vec::new();
                            while *pos < events.len() {
                                match &events[*pos] {
                                    Event::End(TagEnd::TableRow) => {
                                        *pos += 1;
                                        break;
                                    }
                                    Event::Start(Tag::TableCell) => {
                                        *pos += 1;
                                        let cell = parse_inlines(events, pos);
                                        if *pos < events.len() {
                                            *pos += 1; // End(TableCell)
                                        }
                                        row.push(cell);
                                    }
                                    _ => *pos += 1,
                                }
                            }
                            rows.push(row);
                        }
                        _ => *pos += 1,
                    }
                }
                blocks.push(Block::Table {
                    alignments,
                    headers,
                    rows,
                });
            }
            Event::Start(Tag::HtmlBlock) => {
                *pos += 1;
                let mut html = String::new();
                while *pos < events.len() {
                    match &events[*pos] {
                        Event::End(TagEnd::HtmlBlock) => {
                            *pos += 1;
                            break;
                        }
                        Event::Html(t) | Event::Text(t) => {
                            html.push_str(t);
                            *pos += 1;
                        }
                        _ => *pos += 1,
                    }
                }
                blocks.push(Block::Html(html));
            }
            Event::Html(html) => {
                blocks.push(Block::Html(html.to_string()));
                *pos += 1;
            }
            Event::DisplayMath(math) => {
                blocks.push(Block::Code {
                    lang: "math".into(),
                    code: math.to_string(),
                });
                *pos += 1;
            }
            Event::Start(Tag::FootnoteDefinition(_)) => {
                let label = match &events[*pos] {
                    Event::Start(Tag::FootnoteDefinition(label)) => label.to_string(),
                    _ => String::new(),
                };
                *pos += 1;
                let inner = parse_blocks(events, pos);
                if *pos < events.len() {
                    *pos += 1;
                }
                footnotes.push((label, inner));
            }
            // Tight list items emit inline events directly, without paragraph tags.
            Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::InlineHtml(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::FootnoteReference(_)
            | Event::Start(
                Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. },
            ) => {
                let inlines = parse_inlines(events, pos);
                blocks.push(Block::Paragraph(inlines));
            }
            Event::Start(_) => {
                skip_tag(events, pos);
            }
            _ => {
                *pos += 1;
            }
        }
    }
    if !footnotes.is_empty() {
        blocks.push(Block::Heading {
            level: 3,
            inlines: vec![Inline::plain("Footnotes")],
        });
        for (label, inner) in footnotes {
            blocks.push(Block::Footnote { label, blocks: inner });
        }
    }
    blocks
}

fn heading_level(level: pulldown_cmark::HeadingLevel) -> u8 {
    use pulldown_cmark::HeadingLevel::*;
    match level {
        H1 => 1,
        H2 => 2,
        H3 => 3,
        H4 => 4,
        H5 => 5,
        H6 => 6,
    }
}

/// Parse a Markdown document into blocks.
pub fn parse_markdown(
    body: &str,
    resolve_wiki: &dyn Fn(&str) -> Option<(String, String)>,
) -> Vec<Block> {
    let normalized = normalize_newlines(body);
    let without_fm = strip_frontmatter(&normalized);
    let prepared = resolve_wiki_links(without_fm, resolve_wiki);
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH
        | Options::ENABLE_FOOTNOTES;
    let events: Vec<Event> = Parser::new_ext(&prepared, options).collect();
    let mut pos = 0usize;
    parse_blocks(&events, &mut pos)
}

// ---- plain text helpers used by note list snippets ----

/// Rough Markdown → plain text, used for list snippets and excerpts.
pub fn strip_markdown(src: &str) -> String {
    let normalized = normalize_newlines(src);
    let s = strip_frontmatter(&normalized);
    let mut out = String::with_capacity(s.len());
    let mut in_fence: Option<char> = None;
    for line in s.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap();
            if in_fence.is_none() {
                in_fence = Some(ch);
            } else if in_fence == Some(ch) {
                in_fence = None;
            }
            out.push(' ');
            continue;
        }
        if in_fence.is_some() {
            continue;
        }
        let mut line = line.to_string();
        // Strip block markers.
        let t = line.trim_start();
        if t.starts_with('#') || t.starts_with('>') {
            let stripped = t.trim_start_matches('#').trim_start_matches('>').trim_start();
            line = stripped.to_string();
        } else if let Some(rest) = strip_list_prefix(&line) {
            line = rest.to_string();
        }
        // Inline markers.
        for marker in ["**", "__", "~~", "`", "*", "_"] {
            line = line.replace(marker, "");
        }
        // Links: [text](url) → text, [[wiki]] → wiki
        line = strip_links(&line);
        out.push_str(&line);
        out.push(' ');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_list_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    if matches!(bytes[0], b'-' | b'*' | b'+') && bytes.get(1) == Some(&b' ') {
        let rest = &trimmed[2..];
        // Task list marker
        for prefix in ["[ ] ", "[x] ", "[X] "] {
            if let Some(_r) = rest.strip_prefix(prefix) {
                return Some(&line[indent_len + 2 + prefix.len()..]);
            }
        }
        return Some(&line[indent_len + 2..]);
    }
    if bytes[0].is_ascii_digit() {
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if matches!(bytes.get(digits), Some(b'.') | Some(b')'))
            && bytes.get(digits + 1) == Some(&b' ')
        {
            return Some(&line[indent_len + digits + 2..]);
        }
    }
    None
}

fn strip_links(line: &str) -> String {
    // Replace [[a|b]] / [[a]] first.
    let mut out = String::new();
    let mut rest = line;
    loop {
        let wiki = rest.find("[[");
        let md = rest.find('[');
        let pos = match (wiki, md) {
            (Some(w), Some(m)) if w == m => w,
            (Some(w), Some(m)) => w.min(m),
            (Some(w), None) => w,
            (None, Some(m)) => m,
            (None, None) => break,
        };
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        if tail.starts_with("[[") {
            if let Some(close) = tail[2..].find("]]") {
                let inner = &tail[2..2 + close];
                let label = inner.split_once('|').map(|(_, a)| a).unwrap_or(inner);
                out.push_str(label.trim());
                rest = &tail[2 + close + 2..];
                continue;
            }
        } else if let Some(close) = tail.find(']') {
            let label = &tail[1..close];
            let after = &tail[close + 1..];
            if after.starts_with('(') {
                if let Some(rel) = after.find(')') {
                    out.push_str(label);
                    rest = &after[rel + 1..];
                    continue;
                }
            }
        }
        // Not a link; emit the bracket and continue.
        let ch_len = tail.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        out.push_str(&tail[..ch_len]);
        rest = &tail[ch_len..];
    }
    out.push_str(rest);
    out
}

/// Find the byte offset of a `[ ]` / `[x]` task marker at `task_index` (0-based),
/// skipping fenced code blocks. Returns the byte offset of the marker's inner char.
pub fn task_marker_offset(body: &str, task_index: usize) -> Option<usize> {
    let mut fence: Option<char> = None;
    let mut count = 0usize;
    let mut line_start = 0usize;
    for raw_line in body.split_inclusive('\n') {
        let line = raw_line.trim_end_matches(['\n', '\r']);
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap();
            if fence.is_none() {
                fence = Some(ch);
            } else if fence == Some(ch) {
                fence = None;
            }
            line_start += raw_line.len();
            continue;
        }
        if fence.is_some() {
            line_start += raw_line.len();
            continue;
        }
        let mut i = 0usize;
        let bytes = line.as_bytes();
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        let ok = if i < bytes.len() && matches!(bytes[i], b'-' | b'*' | b'+') {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b' ' {
                j += 1;
                j + 3 <= bytes.len()
                    && bytes[j] == b'['
                    && matches!(bytes[j + 1], b' ' | b'x' | b'X')
                    && bytes[j + 2] == b']'
                    && bytes.get(j + 3) == Some(&b' ')
            } else {
                false
            }
        } else {
            false
        };
        if ok {
            let marker_inner = line_start + (0..0).len() + {
                let mut k = 0usize;
                while k < bytes.len() && (bytes[k] == b' ' || bytes[k] == b'\t') {
                    k += 1;
                }
                let mut j = k + 1;
                if bytes.get(j) == Some(&b' ') {
                    j += 1;
                }
                j + 1
            };
            if count == task_index {
                return Some(marker_inner);
            }
            count += 1;
        }
        line_start += raw_line.len();
    }
    None
}

/// Flips the n-th (0-based) task checkbox marker in a Markdown document,
/// skipping fenced code blocks. Mirrors the Electron `toggleTaskAtIndex`.
pub fn toggle_task_at(body: &str, task_index: usize) -> Option<String> {
    let offset = task_marker_offset(body, task_index)?;
    let bytes = body.as_bytes();
    let current = *bytes.get(offset)?;
    let replacement = if current == b' ' { b'x' } else { b' ' };
    if !matches!(current, b' ' | b'x' | b'X') {
        return None;
    }
    let mut out = body.as_bytes().to_vec();
    out[offset] = replacement;
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_wiki(_: &str) -> Option<(String, String)> {
        None
    }

    #[test]
    fn paragraph_with_inline_styles() {
        let blocks = parse_markdown("hello **bold** and `code`", &no_wiki);
        let Block::Paragraph(inlines) = &blocks[0] else {
            panic!("expected paragraph, got {blocks:?}");
        };
        assert!(inlines.iter().any(|i| i.text == "bold" && i.bold));
        assert!(inlines.iter().any(|i| i.text == "code" && i.code));
    }

    #[test]
    fn headings_and_lists() {
        let blocks = parse_markdown("# Title\n\n- one\n- two\n", &no_wiki);
        assert!(matches!(&blocks[0], Block::Heading { level: 1, .. }));
        let Block::List { ordered, items, .. } = &blocks[1] else {
            panic!("expected list, got {blocks:?}");
        };
        assert!(!ordered);
        assert_eq!(items.len(), 2);
        for (item, label) in items.iter().zip(["one", "two"]) {
            assert!(matches!(item.blocks.as_slice(), [Block::Paragraph(inlines)]
                if inlines.len() == 1 && inlines[0].text == label));
        }
    }

    #[test]
    fn nested_and_loose_lists_keep_inline_text() {
        let body = "- **outer**
  - inner

- [x] done

  More details.
";
        let blocks = parse_markdown(body, &no_wiki);
        let [Block::List { items, .. }] = blocks.as_slice() else {
            panic!("expected a list: {blocks:?}");
        };
        assert!(matches!(items[0].blocks.as_slice(),
            [Block::Paragraph(outer), Block::List { items: nested, .. }]
                if outer[0].text == "outer" && outer[0].bold
                    && matches!(nested[0].blocks.as_slice(), [Block::Paragraph(inner)]
                        if inner[0].text == "inner")));
        assert_eq!(items[1].task, Some(true));
        assert!(matches!(items[1].blocks.as_slice(),
            [Block::Paragraph(done), Block::Paragraph(details)]
                if done[0].text == "done" && details[0].text == "More details."));
    }

    #[test]
    fn task_lists_and_toggling() {
        let body = "- [ ] one\n- [x] two\n";
        let blocks = parse_markdown(body, &no_wiki);
        let Block::List { items, .. } = &blocks[0] else {
            panic!("expected list");
        };
        assert_eq!(items[0].task, Some(false));
        assert_eq!(items[1].task, Some(true));
        assert!(matches!(items[1].blocks.as_slice(), [Block::Paragraph(inlines)]
            if inlines[0].text == "two"));
        let flipped = toggle_task_at(body, 0).unwrap();
        assert_eq!(flipped, "- [x] one\n- [x] two\n");
        let flipped = toggle_task_at(&flipped, 1).unwrap();
        assert_eq!(flipped, "- [x] one\n- [ ] two\n");
    }

    #[test]
    fn toggle_task_skips_code_fences() {
        let body = "```\n- [ ] nope\n```\n- [ ] yes\n";
        let flipped = toggle_task_at(body, 0).unwrap();
        assert!(flipped.contains("- [ ] nope"));
        assert!(flipped.contains("- [x] yes"));
        assert!(toggle_task_at(body, 1).is_none());
    }

    #[test]
    fn footnotes_are_collected_at_the_end() {
        let body = "Text with a note.[^1]\n\n[^1]: The footnote text.\n";
        let blocks = parse_markdown(body, &no_wiki);
        let Block::Paragraph(inlines) = &blocks[0] else {
            panic!("expected paragraph, got {blocks:?}");
        };
        assert!(
            inlines.iter().any(|i| i.sup.as_deref() == Some("1")),
            "footnote reference should be superscript: {inlines:?}"
        );
        assert!(
            matches!(
                &blocks[blocks.len() - 2],
                Block::Heading { level: 3, inlines }
                    if inlines.iter().any(|i| i.text == "Footnotes")
            ),
            "expected a Footnotes heading: {blocks:?}"
        );
        match blocks.last() {
            Some(Block::Footnote { label, blocks: inner }) => {
                assert_eq!(label, "1");
                assert!(
                    inner
                        .iter()
                        .any(|b| matches!(b, Block::Paragraph(inlines) if inlines.iter().any(|i| i.text.contains("footnote text"))))
                );
            }
            other => panic!("expected footnote, got {other:?}"),
        }
    }

    #[test]
    fn display_math_becomes_math_block() {
        let blocks = parse_markdown("$$\nx = 1\n$$\n", &no_wiki);
        match &blocks[0] {
            Block::Code { lang, code } => {
                assert_eq!(lang, "math");
                assert!(code.contains("x = 1"));
            }
            other => panic!("expected math code block, got {other:?}"),
        }
    }

    #[test]
    fn inline_math_is_marked() {
        let blocks = parse_markdown("The value is $x^2$ here.", &no_wiki);
        let Block::Paragraph(inlines) = &blocks[0] else {
            panic!("expected paragraph");
        };
        assert!(inlines.iter().any(|i| i.math && i.text.contains("x^2")));
    }

    #[test]
    fn tables_parse() {
        let body = "| A | B |\n| - | - |\n| 1 | 2 |\n";
        let blocks = parse_markdown(body, &no_wiki);
        let Block::Table { headers, rows, .. } = &blocks[0] else {
            panic!("expected table, got {blocks:?}");
        };
        assert_eq!(headers.len(), 2);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0][1][0].text, "2");
    }

    #[test]
    fn code_block_language() {
        let blocks = parse_markdown("```rust\nfn main() {}\n```", &no_wiki);
        let Block::Code { lang, code } = &blocks[0] else {
            panic!("expected code");
        };
        assert_eq!(lang, "rust");
        assert!(code.contains("fn main"));
    }

    #[test]
    fn wiki_links_resolve() {
        let resolved = resolve_wiki_links("See [[Welcome|the intro]].", &|title| {
            (title == "Welcome").then(|| ("note-1".to_string(), "Welcome".to_string()))
        });
        assert_eq!(resolved, "See [the intro](inkwell://note/note-1).");
    }

    #[test]
    fn wiki_links_skip_inline_code() {
        let resolved = resolve_wiki_links("`[[Welcome]]` and [[Welcome]]", &|_| {
            Some(("note-1".to_string(), "Welcome".to_string()))
        });
        assert!(resolved.contains("`[[Welcome]]`"));
        assert!(resolved.contains("[Welcome](inkwell://note/note-1)"));
    }

    #[test]
    fn frontmatter_is_stripped() {
        let body = "---\ntitle: x\n---\n# Hi";
        let blocks = parse_markdown(body, &no_wiki);
        assert!(matches!(&blocks[0], Block::Heading { level: 1, .. }));
    }

    #[test]
    fn quote_blocks() {
        let blocks = parse_markdown("> quoted **text**", &no_wiki);
        let Block::Quote(inner) = &blocks[0] else {
            panic!("expected quote, got {blocks:?}");
        };
        assert!(matches!(&inner[0], Block::Paragraph(_)));
    }

    #[test]
    fn strip_markdown_plain() {
        let plain = strip_markdown("# Title\n\nSome **bold** [link](http://x) and `code`");
        assert!(plain.contains("Title"));
        assert!(plain.contains("Some bold link and code"));
        assert!(!plain.contains('#'));
    }
}

#[cfg(test)]
mod highlight_tests {
    use super::*;

    #[test]
    fn highlight_is_rendered_but_code_is_preserved() {
        let blocks = parse_markdown("A ==bright mark== and `==code==`.", &|_| None);
        let Block::Paragraph(inlines) = &blocks[0] else { panic!("paragraph"); };
        assert!(inlines.iter().any(|i| i.highlight && i.text == "bright mark"));
        assert!(inlines.iter().any(|i| i.code && !i.highlight && i.text == "==code=="));
        let blocks = parse_markdown("==one **two** three==", &|_| None);
        let Block::Paragraph(inlines) = &blocks[0] else { panic!("paragraph"); };
        assert!(inlines.iter().any(|i| i.bold && i.highlight && i.text == "two"));
        assert!(inlines.iter().all(|i| i.highlight));
    }
}
