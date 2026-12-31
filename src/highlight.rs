#![allow(dead_code)]

//! Syntax highlighting spans for the Markdown editor and the preview.
//!
//! - Markdown is highlighted with a lightweight line scanner that mirrors the
//!   CodeMirror Markdown highlight style (headings, quotes, list markers,
//!   emphasis, inline code, links, wiki links).
//! - Fenced code blocks (and preview code blocks) are highlighted with
//!   `syntect` and mapped back onto the app's own syntax color tokens.

use std::ops::Range;
use std::sync::OnceLock;

use gpui::Rgba;
use syntect::easy::ScopeRegionIterator;
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxKind {
    Default,
    Heading,
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Variable,
    Type,
    Tag,
    Attr,
    Operator,
    Punctuation,
    Link,
    Url,
    Meta,
    Property,
    Literal,
    Inserted,
    Deleted,
    Invalid,
    Quote,
    Code,
    Highlight,
}

impl SyntaxKind {
    pub fn color(self, theme: &Theme) -> Rgba {
        match self {
            SyntaxKind::Default => theme.text(),
            SyntaxKind::Heading => theme.syntax.heading,
            SyntaxKind::Keyword => theme.syntax.keyword,
            SyntaxKind::String => theme.syntax.string,
            SyntaxKind::Number => theme.syntax.number,
            SyntaxKind::Comment => theme.syntax.comment,
            SyntaxKind::Function => theme.syntax.function,
            SyntaxKind::Variable => theme.syntax.variable,
            SyntaxKind::Type => theme.syntax.r#type,
            SyntaxKind::Tag => theme.syntax.tag,
            SyntaxKind::Attr => theme.syntax.attr,
            SyntaxKind::Operator => theme.syntax.operator,
            SyntaxKind::Punctuation => theme.syntax.punctuation,
            SyntaxKind::Link => theme.syntax.link,
            SyntaxKind::Url => theme.syntax.url,
            SyntaxKind::Meta => theme.syntax.meta,
            SyntaxKind::Property => theme.syntax.property,
            SyntaxKind::Literal => theme.syntax.literal,
            SyntaxKind::Inserted => theme.syntax.inserted,
            SyntaxKind::Deleted => theme.syntax.deleted,
            SyntaxKind::Invalid => theme.syntax.invalid,
            SyntaxKind::Quote => theme.text_2(),
            SyntaxKind::Code => theme.syntax.variable,
            SyntaxKind::Highlight => theme.text(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub kind: SyntaxKind,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub mono: bool,
}

impl Span {
    fn new(range: Range<usize>, kind: SyntaxKind) -> Self {
        Self {
            range,
            kind,
            bold: false,
            italic: false,
            strike: false,
            mono: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Flags {
    kind: Option<SyntaxKind>,
    bold: bool,
    italic: bool,
    strike: bool,
    mono: bool,
}

fn syntax_set() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(two_face::syntax::extra_newlines)
}

fn kind_for_stack(stack: &ScopeStack) -> SyntaxKind {
    for scope in stack.as_slice().iter().rev() {
        let name = scope.build_string();
        let n = name.as_str();
        if n.starts_with("keyword.operator") {
            return SyntaxKind::Operator;
        }
        if n.starts_with("keyword")
            || n.starts_with("storage.modifier")
            || n.starts_with("storage.type.function")
        {
            return SyntaxKind::Keyword;
        }
        if n.starts_with("storage.type") {
            return SyntaxKind::Type;
        }
        if n.starts_with("string") {
            return SyntaxKind::String;
        }
        if n.starts_with("comment") {
            return SyntaxKind::Comment;
        }
        if n.starts_with("constant.numeric") {
            return SyntaxKind::Number;
        }
        if n.starts_with("constant.character.escape") {
            return SyntaxKind::String;
        }
        if n.starts_with("constant") {
            return SyntaxKind::Literal;
        }
        if n.starts_with("entity.name.function") || n.starts_with("support.function") {
            return SyntaxKind::Function;
        }
        if n.starts_with("entity.name.type")
            || n.starts_with("entity.name.class")
            || n.starts_with("entity.name.struct")
            || n.starts_with("entity.name.enum")
            || n.starts_with("entity.name.trait")
            || n.starts_with("support.type")
        {
            return SyntaxKind::Type;
        }
        if n.starts_with("entity.name.tag") {
            return SyntaxKind::Tag;
        }
        if n.starts_with("entity.other.attribute-name")
            || n.starts_with("support.type.property-name")
        {
            return SyntaxKind::Attr;
        }
        if n.starts_with("variable.other.property")
            || n.starts_with("variable.other.member")
            || n.starts_with("variable.other.object")
        {
            return SyntaxKind::Property;
        }
        if n.starts_with("variable") {
            return SyntaxKind::Variable;
        }
        if n.starts_with("punctuation") || n.starts_with("meta.brace") {
            return SyntaxKind::Punctuation;
        }
        if n.starts_with("markup.heading") {
            return SyntaxKind::Heading;
        }
        if n.starts_with("markup.inserted") {
            return SyntaxKind::Inserted;
        }
        if n.starts_with("markup.deleted") {
            return SyntaxKind::Deleted;
        }
        if n.starts_with("markup.underline.link") || n.starts_with("markup.raw") {
            return SyntaxKind::Link;
        }
        if n.starts_with("invalid") {
            return SyntaxKind::Invalid;
        }
        if n.starts_with("support.constant") {
            return SyntaxKind::Literal;
        }
    }
    SyntaxKind::Default
}

/// Highlight a block of code (possibly multi-line). Ranges are relative to the
/// start of `code`.
pub fn highlight_code_spans(code: &str, lang: &str) -> Vec<Span> {
    let ss = syntax_set();
    let lang = lang.trim().to_ascii_lowercase();
    let lang = match lang.as_str() {
        "typescript" | "ts" => "ts",
        "typescriptreact" | "tsx" => "tsx",
        "javascript" | "js" => "js",
        other => other,
    };
    let syntax = if lang.is_empty() {
        ss.find_syntax_plain_text()
    } else {
        ss.find_syntax_by_token(lang)
            .or_else(|| ss.find_syntax_by_extension(lang))
            .unwrap_or_else(|| ss.find_syntax_plain_text())
    };
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out: Vec<Span> = Vec::new();
    let mut offset = 0usize;

    for line in code.split_inclusive('\n') {
        let ops = match state.parse_line(line, ss) {
            Ok(ops) => ops,
            Err(_) => {
                offset += line.len();
                continue;
            }
        };
        for (slice, op) in ScopeRegionIterator::new(&ops, line) {
            stack.apply(op).ok();
            if slice.is_empty() {
                continue;
            }
            let kind = kind_for_stack(&stack);
            let len = slice.len();
            let start = offset;
            offset += len;
            // Don't emit trailing-newline spans; editor/preview handle line breaks.
            if slice == "\n" {
                continue;
            }
            let range = start..start + len;
            if let Some(last) = out.last_mut()
                && last.kind == kind
                && last.range.end == range.start
            {
                last.range.end = range.end;
            } else {
                out.push(Span::new(range, kind));
            }
        }
    }
    out
}

fn push_span(out: &mut Vec<Span>, range: Range<usize>, kind: SyntaxKind, flags: Flags) {
    if range.is_empty() {
        return;
    }
    let span = Span {
        range,
        kind: flags.kind.unwrap_or(kind),
        bold: flags.bold,
        italic: flags.italic,
        strike: flags.strike,
        mono: flags.mono,
    };
    out.push(span);
}

fn flush_plain(
    _s: &str,
    start: usize,
    end: usize,
    base: usize,
    flags: Flags,
    out: &mut Vec<Span>,
) {
    if start >= end {
        return;
    }
    let kind = flags.kind.unwrap_or(SyntaxKind::Default);
    push_span(out, base + start..base + end, kind, flags);
}

fn find_closing(hay: &str, marker: &str) -> Option<usize> {
    hay.find(marker)
}

fn inline_scan(s: &str, base: usize, flags: Flags, out: &mut Vec<Span>) {
    let mut i = 0usize;
    let mut plain_start = 0usize;
    let bytes = s.as_bytes();
    while i < s.len() {
        let rest = &s[i..];
        let b = bytes[i];

        if b == b'\\' && i + 1 < s.len() {
            let next_len = rest[1..].chars().next().map(|c| c.len_utf8()).unwrap_or(0);
            i += 1 + next_len;
            continue;
        }

        // Highlight markers remain visible in the editor, with a background
        // only on the enclosed text, matching the preview.
        if rest.starts_with("==") && let Some(end) = rest[2..].find("==") {
            flush_plain(s, plain_start, i, base, flags, out);
            let mut marker = flags;
            marker.kind = Some(SyntaxKind::Punctuation);
            push_span(out, base + i..base + i + 2, SyntaxKind::Punctuation, marker);
            let mut marked = flags;
            marked.kind = Some(SyntaxKind::Highlight);
            push_span(out, base + i + 2..base + i + 2 + end, SyntaxKind::Highlight, marked);
            push_span(out, base + i + 2 + end..base + i + 4 + end, SyntaxKind::Punctuation, marker);
            i += end + 4;
            plain_start = i;
            continue;
        }

        // Inline code: `code`
        if b == b'`' {
            let run = rest.bytes().take_while(|&c| c == b'`').count();
            let marker = &rest[..run];
            if let Some(rel) = rest[run..].find(marker) {
                let inner_start = i + run;
                let inner_end = inner_start + rel;
                flush_plain(s, plain_start, i, base, flags, out);
                // The tick markers themselves are punctuation.
                let mut punct = flags;
                punct.kind = Some(SyntaxKind::Punctuation);
                punct.mono = true;
                push_span(out, base + i..base + inner_start, SyntaxKind::Punctuation, punct);
                let mut code = flags;
                code.kind = Some(SyntaxKind::Code);
                code.mono = true;
                code.bold = false;
                code.italic = false;
                code.strike = false;
                push_span(out, base + inner_start..base + inner_end, SyntaxKind::Code, code);
                push_span(
                    out,
                    base + inner_end..base + inner_end + run,
                    SyntaxKind::Punctuation,
                    punct,
                );
                i = inner_end + run;
                plain_start = i;
                continue;
            }
        }

        // Bold: **text** / __text__
        if rest.starts_with("**") || rest.starts_with("__") {
            let marker = &rest[..2];
            if let Some(rel) = find_closing(&rest[2..], marker) {
                let inner_start = i + 2;
                let inner_end = inner_start + rel;
                if inner_end > inner_start {
                    flush_plain(s, plain_start, i, base, flags, out);
                    let mut f = flags;
                    f.bold = true;
                    inline_scan(&s[inner_start..inner_end], base + inner_start, f, out);
                    // markers get bold styling
                    let mut mf = flags;
                    mf.bold = true;
                    flush_plain(s, inner_start - 2, inner_start, base, mf, out);
                    flush_plain(s, inner_end, inner_end + 2, base, mf, out);
                    i = inner_end + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Strikethrough: ~~text~~
        if rest.starts_with("~~") {
            if let Some(rel) = find_closing(&rest[2..], "~~") {
                let inner_start = i + 2;
                let inner_end = inner_start + rel;
                if inner_end > inner_start {
                    flush_plain(s, plain_start, i, base, flags, out);
                    let mut f = flags;
                    f.strike = true;
                    inline_scan(&s[inner_start..inner_end], base + inner_start, f, out);
                    let mut mf = flags;
                    mf.strike = true;
                    flush_plain(s, inner_start - 2, inner_start, base, mf, out);
                    flush_plain(s, inner_end, inner_end + 2, base, mf, out);
                    i = inner_end + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Italic: *text* / _text_
        if (b == b'*' || b == b'_') && !rest.starts_with("**") && !rest.starts_with("__") {
            let marker = &rest[..1];
            // A bullet marker at the start of the line followed by a space is not emphasis.
            let after_is_space = rest[1..].starts_with(' ');
            if !(i == 0 && after_is_space) && !after_is_space {
                if let Some(rel) = find_closing(&rest[1..], marker) {
                    let inner_start = i + 1;
                    let inner_end = inner_start + rel;
                    if inner_end > inner_start {
                        flush_plain(s, plain_start, i, base, flags, out);
                        let mut f = flags;
                        f.italic = true;
                        inline_scan(&s[inner_start..inner_end], base + inner_start, f, out);
                        let mut mf = flags;
                        mf.italic = true;
                        flush_plain(s, inner_start - 1, inner_start, base, mf, out);
                        flush_plain(s, inner_end, inner_end + 1, base, mf, out);
                        i = inner_end + 1;
                        plain_start = i;
                        continue;
                    }
                }
            }
        }

        // Wiki link: [[Title]] or [[Title|alias]]
        if rest.starts_with("[[") {
            if let Some(rel) = rest[2..].find("]]") {
                let end = i + 2 + rel;
                flush_plain(s, plain_start, i, base, flags, out);
                let mut f = flags;
                f.kind = Some(SyntaxKind::Link);
                push_span(out, base + i..base + end + 2, SyntaxKind::Link, f);
                // alias / pipe part gets punctuation color
                if let Some(pipe_rel) = s[i + 2..end].find('|') {
                    let pipe = i + 2 + pipe_rel;
                    let mut p = flags;
                    p.kind = Some(SyntaxKind::Punctuation);
                    push_span(out, base + pipe..base + pipe + 1, SyntaxKind::Punctuation, p);
                    let mut a = flags;
                    a.kind = Some(SyntaxKind::Link);
                    push_span(out, base + pipe + 1..base + end, SyntaxKind::Link, a);
                }
                i = end + 2;
                plain_start = i;
                continue;
            }
        }

        // Image ![alt](url) / link [text](url)
        if b == b'!' && rest.starts_with("![") || b == b'[' {
            let open = if b == b'!' { i + 1 } else { i };
            if let Some(close_rel) = s[open + 1..].find(']') {
                let close = open + 1 + close_rel;
                if s[close + 1..].starts_with('(') {
                    if let Some(paren_rel) = s[close + 2..].find(')') {
                        let paren_end = close + 2 + paren_rel;
                        flush_plain(s, plain_start, i, base, flags, out);
                        let mut p = flags;
                        p.kind = Some(SyntaxKind::Punctuation);
                        let start_punct = if b == b'!' { i } else { open };
                        push_span(out, base + start_punct..base + open + 1, SyntaxKind::Punctuation, p);
                        let mut l = flags;
                        l.kind = Some(SyntaxKind::Link);
                        push_span(out, base + open + 1..base + close, SyntaxKind::Link, l);
                        push_span(out, base + close..base + close + 2, SyntaxKind::Punctuation, p);
                        let mut u = flags;
                        u.kind = Some(SyntaxKind::Url);
                        push_span(out, base + close + 2..base + paren_end, SyntaxKind::Url, u);
                        push_span(out, base + paren_end..base + paren_end + 1, SyntaxKind::Punctuation, p);
                        i = paren_end + 1;
                        plain_start = i;
                        continue;
                    }
                }
            }
        }

        // Inline math: $...$
        if b == b'$' {
            if let Some(rel) = rest[1..].find('$') {
                let inner_end = i + 1 + rel;
                if inner_end > i + 1 {
                    flush_plain(s, plain_start, i, base, flags, out);
                    let mut m = flags;
                    m.kind = Some(SyntaxKind::Meta);
                    m.mono = true;
                    push_span(out, base + i..base + inner_end + 1, SyntaxKind::Meta, m);
                    i = inner_end + 1;
                    plain_start = i;
                    continue;
                }
            }
        }

        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }
    flush_plain(s, plain_start, s.len(), base, flags, out);
}

/// Parse inline Markdown of a single block of text. Ranges are relative to `text`.
pub fn inline_spans(text: &str) -> Vec<Span> {
    let mut out = Vec::new();
    inline_scan(text, 0, Flags::default(), &mut out);
    out
}

/// Strip a list marker from the start of `line`. Returns the byte length of the
/// marker including its trailing space.
fn list_marker_len(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    let start = i;
    if i >= bytes.len() {
        return None;
    }
    // Task list: - [ ] / - [x]
    if matches!(bytes[i], b'-' | b'*' | b'+') {
        if i + 1 < bytes.len() && bytes[i + 1] == b' ' {
            let j = i + 2;
            if j + 4 <= bytes.len()
                && bytes[j] == b'['
                && matches!(bytes[j + 1], b' ' | b'x' | b'X')
                && bytes[j + 2] == b']'
                && bytes[j + 3] == b' '
            {
                return Some(j + 4);
            }
            return Some(i + 2);
        }
        let _ = start;
        return None;
    }
    // Ordered list: 1. / 1)
    if bytes[i].is_ascii_digit() {
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j < bytes.len() && (bytes[j] == b'.' || bytes[j] == b')') {
            j += 1;
            if j < bytes.len() && bytes[j] == b' ' {
                return Some(j + 1);
            }
        }
    }
    None
}

fn fence_info(line: &str) -> Option<(char, usize, String)> {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars();
    let first = chars.next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|&c| c == first).count();
    if len < 3 {
        return None;
    }
    let info = trimmed[len..].trim();
    let lang = info.split_whitespace().next().unwrap_or("").to_string();
    Some((first, len, lang))
}

/// Highlight a Markdown document for the editor. Ranges are absolute byte offsets.
pub fn highlight_markdown(text: &str) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let lines: Vec<(usize, &str)> = {
        let mut v = Vec::new();
        let mut off = 0usize;
        for line in text.split('\n') {
            v.push((off, line));
            off += line.len() + 1;
        }
        v
    };

    let mut i = 0usize;
    while i < lines.len() {
        let (line_off, line) = lines[i];
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();

        if let Some((fence_ch, fence_len, lang)) = fence_info(line) {
            // Marker line.
            let mut marker = Flags::default();
            marker.kind = Some(SyntaxKind::Punctuation);
            push_span(
                &mut out,
                line_off..line_off + line.len(),
                SyntaxKind::Punctuation,
                marker,
            );

            let closing_marker: String = std::iter::repeat_n(fence_ch, fence_len).collect();
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].1.trim_start();
                if t.starts_with(&closing_marker) {
                    break;
                }
                j += 1;
            }
            let block_end = j.min(lines.len());
            if i + 1 < block_end {
                let content_start = lines[i + 1].0;
                let mut content_end = if block_end < lines.len() {
                    lines[block_end].0
                } else {
                    text.len()
                };
                if content_end > content_start && text.as_bytes()[content_end - 1] == b'\n' {
                    content_end -= 1;
                }
                if content_end > content_start {
                    let block = &text[content_start..content_end];
                    let spans = highlight_code_spans(block, &lang);
                    for sp in spans {
                        out.push(Span {
                            range: content_start + sp.range.start..content_start + sp.range.end,
                            kind: sp.kind,
                            bold: sp.bold,
                            italic: sp.italic,
                            strike: sp.strike,
                            mono: sp.mono,
                        });
                    }
                }
            }
            if block_end < lines.len() {
                let (coff, cline) = lines[block_end];
                let mut marker = Flags::default();
                marker.kind = Some(SyntaxKind::Punctuation);
                push_span(
                    &mut out,
                    coff..coff + cline.len(),
                    SyntaxKind::Punctuation,
                    marker,
                );
                i = block_end + 1;
            } else {
                i = lines.len();
            }
            continue;
        }

        // Headings
        if trimmed.starts_with('#') {
            let level = trimmed.bytes().take_while(|&b| b == b'#').count();
            let after = &trimmed[level..];
            if (1..=6).contains(&level) && (after.is_empty() || after.starts_with(' ')) {
                let mut f = Flags::default();
                f.kind = Some(SyntaxKind::Heading);
                f.bold = true;
                push_span(
                    &mut out,
                    line_off + indent..line_off + line.len(),
                    SyntaxKind::Heading,
                    f,
                );
                i += 1;
                continue;
            }
        }

        // Horizontal rule
        {
            let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
            if compact.len() >= 3 {
                let first = compact.chars().next().unwrap();
                if matches!(first, '-' | '*' | '_') && compact.chars().all(|c| c == first) {
                    let mut f = Flags::default();
                    f.kind = Some(SyntaxKind::Punctuation);
                    push_span(
                        &mut out,
                        line_off + indent..line_off + line.len(),
                        SyntaxKind::Punctuation,
                        f,
                    );
                    i += 1;
                    continue;
                }
            }
        }

        // Block quote
        if trimmed.starts_with('>') {
            let marker_start = line_off + indent;
            let mut p = Flags::default();
            p.kind = Some(SyntaxKind::Punctuation);
            // `>` plus optional single space
            let mut mlen = 1;
            if trimmed[1..].starts_with(' ') {
                mlen = 2;
            }
            push_span(
                &mut out,
                marker_start..marker_start + mlen,
                SyntaxKind::Punctuation,
                p,
            );
            let content_start = marker_start + mlen;
            let content = &line[indent + mlen..];
            let mut f = Flags::default();
            f.kind = Some(SyntaxKind::Quote);
            f.italic = true;
            if content.is_empty() {
                // nothing
            } else {
                let _ = content;
                inline_scan(content, content_start, f, &mut out);
            }
            i += 1;
            continue;
        }

        // List markers
        if let Some(marker_len) = list_marker_len(line) {
            let marker_start = line_off;
            let marker_end = line_off + marker_len;
            let mut p = Flags::default();
            p.kind = Some(SyntaxKind::Punctuation);
            push_span(
                &mut out,
                marker_start..marker_end,
                SyntaxKind::Punctuation,
                p,
            );
            let content_start = marker_end;
            let content = &line[marker_len..];
            if !content.is_empty() {
                inline_scan(content, content_start, Flags::default(), &mut out);
            }
            i += 1;
            continue;
        }

        // Regular line: inline formatting
        if !line.is_empty() {
            inline_scan(line, line_off, Flags::default(), &mut out);
        }
        i += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(String, SyntaxKind)> {
        highlight_markdown(text)
            .into_iter()
            .map(|s| (text[s.range.clone()].to_string(), s.kind))
            .collect()
    }

    #[test]
    fn headings_are_highlighted() {
        let out = kinds("# Title");
        assert_eq!(out, vec![("# Title".to_string(), SyntaxKind::Heading)]);
    }

    #[test]
    fn bold_and_inline_code() {
        let out = kinds("a **b** `c`");
        assert!(out.iter().any(|(t, k)| t == "b" && *k == SyntaxKind::Default));
        assert!(out.iter().any(|(t, k)| t == "`" && *k == SyntaxKind::Punctuation));
        assert!(out.iter().any(|(t, k)| t == "c" && *k == SyntaxKind::Code));
    }

    #[test]
    fn fenced_code_uses_syntect() {
        let text = "```rust\nfn main() {}\n```";
        let spans = highlight_markdown(text);
        let fn_span = spans
            .iter()
            .find(|s| &text[s.range.clone()] == "fn")
            .expect("fn keyword span");
        assert_eq!(fn_span.kind, SyntaxKind::Keyword);
    }

    #[test]
    fn list_marker_and_link() {
        let out = kinds("- [link](https://example.com)");
        assert_eq!(out[0], ("- ".to_string(), SyntaxKind::Punctuation));
        assert!(out.iter().any(|(t, k)| t == "link" && *k == SyntaxKind::Link));
        assert!(out.iter().any(|(t, k)| t == "https://example.com" && *k == SyntaxKind::Url));
    }

    #[test]
    fn highlight_code_spans_never_panics_on_unknown_lang() {
        let spans = highlight_code_spans("let x = 1;\n", "not-a-language");
        assert!(!spans.is_empty());
    }
}

#[cfg(test)]
mod typescript_tests {
    use super::*;

    #[test]
    fn typescript_fences_use_typescript_scopes() {
        let code = "interface Note { title: string }\nconst count: number = 42;\n";
        for language in ["typescript", "ts", "TS"] {
            let spans = highlight_code_spans(code, language);
            assert!(spans.iter().any(|s| matches!(s.kind, SyntaxKind::Keyword | SyntaxKind::Type) && &code[s.range.clone()] == "interface"), "{language}: {spans:?}");
            assert!(spans.iter().any(|s| s.kind == SyntaxKind::Number && &code[s.range.clone()] == "42"), "{language}: {spans:?}");
        }
    }
}
