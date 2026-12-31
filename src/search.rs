//! Note list search: Inkdrop-style qualifiers, quoted phrases, exclusions,
//! relevance scoring, and `mark` highlighting ranges.

use std::collections::HashSet;

use crate::data::{Note, Notebook, Tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualifierKey {
    Book,
    Tag,
    Status,
    Title,
    Body,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Qualifier {
    pub key: QualifierKey,
    pub value: String,
    pub negated: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedQuery {
    /// Positive free terms (single words or quoted phrases). Every one must match.
    pub terms: Vec<String>,
    pub negated_terms: Vec<String>,
    pub qualifiers: Vec<Qualifier>,
    /// True when the query has no searchable content.
    pub empty: bool,
}

pub struct QueryContext<'a> {
    pub notebooks: &'a [Notebook],
    pub tags: &'a [Tag],
}

const QUALIFIER_KEYS: [&str; 5] = ["book", "tag", "status", "title", "body"];

struct RawToken {
    text: String,
    negated: bool,
}

fn tokenize(input: &str) -> Vec<RawToken> {
    let mut tokens: Vec<RawToken> = Vec::new();
    let mut text = String::new();
    let mut negated = false;
    let mut has_content = false;
    let mut quote: Option<char> = None;

    let flush = |tokens: &mut Vec<RawToken>, text: &mut String, negated: &mut bool, has_content: &mut bool| {
        if *has_content || !text.is_empty() {
            tokens.push(RawToken {
                text: std::mem::take(text),
                negated: *negated,
            });
        }
        *negated = false;
        *has_content = false;
    };

    for ch in input.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                text.push(ch);
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            has_content = true;
            continue;
        }
        if ch.is_whitespace() {
            flush(&mut tokens, &mut text, &mut negated, &mut has_content);
            continue;
        }
        if ch == '-' && text.is_empty() && !has_content {
            negated = true;
            has_content = true;
            continue;
        }
        text.push(ch);
        has_content = true;
    }
    flush(&mut tokens, &mut text, &mut negated, &mut has_content);
    tokens
}

fn split_qualifier(text: &str) -> Option<(&str, &str)> {
    let colon = text.find(':')?;
    let key = &text[..colon];
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((key, &text[colon + 1..]))
}

pub fn parse_query(query: &str) -> ParsedQuery {
    let raw = tokenize(query.trim());
    let mut terms: Vec<String> = Vec::new();
    let mut negated_terms: Vec<String> = Vec::new();
    let mut qualifiers: Vec<Qualifier> = Vec::new();

    for tok in &raw {
        if let Some((key_raw, rest)) = split_qualifier(&tok.text) {
            let key = key_raw.to_ascii_lowercase();
            let value = rest.trim().to_string();
            let parsed_key = match key.as_str() {
                "book" => Some(QualifierKey::Book),
                "tag" => Some(QualifierKey::Tag),
                "status" => Some(QualifierKey::Status),
                "title" => Some(QualifierKey::Title),
                "body" => Some(QualifierKey::Body),
                _ => None,
            };
            if let Some(k) = parsed_key
                && !value.is_empty()
            {
                qualifiers.push(Qualifier {
                    key: k,
                    value,
                    negated: tok.negated,
                });
                continue;
            }
        }
        if tok.text.trim().is_empty() {
            continue;
        }
        if tok.negated {
            negated_terms.push(tok.text.clone());
        } else {
            terms.push(tok.text.clone());
        }
    }

    let has_positive = !terms.is_empty() || qualifiers.iter().any(|q| !q.negated);
    let empty = raw.is_empty()
        || (!has_positive && negated_terms.is_empty() && qualifiers.is_empty());
    ParsedQuery {
        terms,
        negated_terms,
        qualifiers,
        empty,
    }
}

pub fn normalise_status_value(v: &str) -> String {
    v.to_lowercase()
        .chars()
        .filter(|c| *c != ' ' && *c != '_' && *c != '-')
        .collect()
}

fn resolve_status(value: &str) -> Option<&'static str> {
    let v = normalise_status_value(value);
    ["none", "active", "onHold", "completed", "dropped"]
        .into_iter()
        .find(|s| normalise_status_value(s) == v)
}

/// The id of `root` and every notebook nested underneath it.
pub fn notebook_tree_ids(notebooks: &[Notebook], root: &str) -> HashSet<String> {
    let mut ids: HashSet<String> = HashSet::new();
    if !notebooks.iter().any(|b| b.id == root) {
        return ids;
    }
    let mut stack: Vec<String> = vec![root.to_string()];
    while let Some(id) = stack.pop() {
        if !ids.insert(id.clone()) {
            continue;
        }
        for child in notebooks.iter().filter(|b| b.parentId.as_deref() == Some(id.as_str())) {
            if !ids.contains(&child.id) {
                stack.push(child.id.clone());
            }
        }
    }
    ids
}

pub fn notebook_path_label(notebooks: &[Notebook], book_id: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current = Some(book_id.to_string());
    let mut guard = 0;
    while let Some(id) = current {
        if guard > 16 {
            break;
        }
        guard += 1;
        let Some(nb) = notebooks.iter().find(|n| n.id == id) else {
            break;
        };
        parts.push(nb.name.clone());
        current = nb.parentId.clone();
    }
    parts.reverse();
    if parts.is_empty() {
        "Notebook".into()
    } else {
        parts.join(" / ")
    }
}

fn match_qualifier(note: &Note, q: &Qualifier, ctx: &QueryContext) -> bool {
    let value = q.value.to_lowercase();
    match q.key {
        QualifierKey::Book => {
            let targets: Vec<&Notebook> = ctx
                .notebooks
                .iter()
                .filter(|b| {
                    b.id.to_lowercase() == value
                        || b.name.to_lowercase() == value
                        || notebook_path_label(ctx.notebooks, &b.id).to_lowercase() == value
                })
                .collect();
            if targets.is_empty() {
                return false;
            }
            let mut ids: HashSet<String> = HashSet::new();
            for t in targets {
                ids.extend(notebook_tree_ids(ctx.notebooks, &t.id));
            }
            ids.contains(&note.bookId)
        }
        QualifierKey::Tag => {
            let described = value.strip_prefix("tag:").unwrap_or(&value).to_string();
            let matching: Vec<&str> = ctx
                .tags
                .iter()
                .filter(|t| {
                    t.id.to_lowercase() == described || t.name.to_lowercase() == described
                })
                .map(|t| t.id.as_str())
                .collect();
            note.tags
                .iter()
                .any(|id| matching.iter().any(|m| *m == id.as_str()))
        }
        QualifierKey::Status => match resolve_status(&q.value) {
            Some(s) => note.status == s,
            None => false,
        },
        QualifierKey::Title => note.title.to_lowercase().contains(&value),
        QualifierKey::Body => note.body.to_lowercase().contains(&value),
    }
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    let mut idx = 0usize;
    while count < 40 {
        match haystack[idx..].find(needle) {
            Some(found) => {
                count += 1;
                idx += found + needle.len();
                if idx >= haystack.len() {
                    break;
                }
            }
            None => break,
        }
    }
    count
}

/// Returns true when the note satisfies every positive condition and none of the exclusions.
pub fn matches_query(note: &Note, parsed: &ParsedQuery, ctx: &QueryContext) -> bool {
    if parsed.empty {
        return true;
    }
    let has_positive =
        !parsed.terms.is_empty() || parsed.qualifiers.iter().any(|q| !q.negated);
    if !has_positive {
        return false;
    }

    let title = note.title.to_lowercase();
    let body = note.body.to_lowercase();
    let haystack = format!("{title}\n{body}");

    for term in &parsed.terms {
        if !haystack.contains(&term.to_lowercase()) {
            return false;
        }
    }
    for term in &parsed.negated_terms {
        if haystack.contains(&term.to_lowercase()) {
            return false;
        }
    }
    for q in &parsed.qualifiers {
        let ok = match_qualifier(note, q, ctx);
        if q.negated == ok {
            return false;
        }
    }
    true
}

/// Relevance score used only for ordering search results.
pub fn score_note(note: &Note, parsed: &ParsedQuery) -> i64 {
    if parsed.empty {
        return 0;
    }
    let title = note.title.to_lowercase();
    let body = note.body.to_lowercase();
    let mut score = 0i64;
    for term in &parsed.terms {
        let t = term.to_lowercase();
        if title.contains(&t) {
            score += 10;
        }
        score += (count_occurrences(&body, &t).min(6) as i64) * 2;
    }
    for q in &parsed.qualifiers {
        if q.negated {
            continue;
        }
        let v = q.value.to_lowercase();
        match q.key {
            QualifierKey::Title => {
                if title.contains(&v) {
                    score += 6;
                }
            }
            QualifierKey::Body => {
                score += (count_occurrences(&body, &v).min(6) as i64) * 2;
            }
            _ => {}
        }
        score += 1;
    }
    score
}

/// Strings to highlight in the note list. Positive conditions only.
pub fn highlight_terms(parsed: &ParsedQuery) -> Vec<String> {
    let mut out: Vec<String> = parsed.terms.clone();
    for q in &parsed.qualifiers {
        if q.negated {
            continue;
        }
        if matches!(q.key, QualifierKey::Title | QualifierKey::Body) {
            out.push(q.value.clone());
        }
    }
    let mut seen = HashSet::new();
    out.into_iter()
        .filter(|s| !s.is_empty() && seen.insert(s.clone()))
        .collect()
}

pub fn excerpt_around(text: &str, terms: &[String], radius: usize) -> String {
    if text.is_empty() {
        return String::new();
    }
    let lower = text.to_lowercase();
    let mut idx: Option<usize> = None;
    for t in terms {
        if t.is_empty() {
            continue;
        }
        if let Some(i) = lower.find(&t.to_lowercase())
            && idx.map(|cur| i < cur).unwrap_or(true)
        {
            idx = Some(i);
        }
    }
    let char_len = text.chars().count();
    let limit = radius * 2 + 30;
    let Some(idx) = idx else {
        if char_len > limit {
            let cut = char_at(text, radius * 2 + 20);
            return format!("{}…", cut.trim_end());
        }
        return text.to_string();
    };
    if char_len <= limit {
        return text.to_string();
    }
    let idx_chars = text[..idx].chars().count();
    let term_chars = terms.first().map(|t| t.chars().count()).unwrap_or(0);
    let start = idx_chars.saturating_sub(radius);
    let end = (idx_chars + radius + term_chars).min(char_len);
    let slice: String = text.chars().skip(start).take(end - start).collect();
    let mut out = String::new();
    if start > 0 {
        out.push('…');
    }
    out.push_str(slice.trim());
    if end < char_len {
        out.push('…');
    }
    out
}

/// `s.chars().take(n)` helper.
fn char_at(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn char_lowercase_eq(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// Byte ranges of case-insensitive matches for the given terms (longest terms win,
/// matches never overlap). Ranges are sorted by start and align to char boundaries.
pub fn highlight_ranges(text: &str, terms: &[String]) -> Vec<(usize, usize)> {
    let mut clean: Vec<&str> = terms
        .iter()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .collect();
    clean.sort_by_key(|t| std::cmp::Reverse(t.chars().count()));
    clean.dedup();
    if clean.is_empty() || text.is_empty() {
        return Vec::new();
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let mut matched: Option<usize> = None;
        for term in &clean {
            let term_chars: Vec<char> = term.chars().collect();
            if i + term_chars.len() > chars.len() {
                continue;
            }
            if term_chars
                .iter()
                .enumerate()
                .all(|(j, tc)| char_lowercase_eq(chars[i + j].1, *tc))
            {
                let start_byte = chars[i].0;
                let end_idx = i + term_chars.len();
                let end_byte = if end_idx < chars.len() {
                    chars[end_idx].0
                } else {
                    text.len()
                };
                matched = Some(end_idx);
                ranges.push((start_byte, end_byte));
                break;
            }
        }
        if let Some(next) = matched {
            i = next;
        } else {
            i += 1;
        }
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::seed_data;

    fn ctx_from(data: &crate::data::PersistedData) -> QueryContext<'_> {
        QueryContext {
            notebooks: &data.notebooks,
            tags: &data.tags,
        }
    }

    #[test]
    fn parses_terms_quotes_exclusions_and_qualifiers() {
        let q = parse_query("rust \"hello world\" -draft book:Work tag:rust status:\"on hold\" title:abc body:xyz");
        assert_eq!(q.terms, vec!["rust", "hello world"]);
        assert_eq!(q.negated_terms, vec!["draft"]);
        assert_eq!(q.qualifiers.len(), 5);
        assert_eq!(q.qualifiers[0].key, QualifierKey::Book);
        assert_eq!(q.qualifiers[0].value, "Work");
        assert_eq!(q.qualifiers[2].value, "on hold");
        assert!(!q.empty);
    }

    #[test]
    fn blank_and_invalid_queries_are_empty() {
        assert!(parse_query("   ").empty);
        // A query made only of exclusions is non-empty but matches nothing.
        let parsed = parse_query("-tag:rust");
        assert!(!parsed.empty);
        let parsed_neg = parse_query("-foo");
        assert!(!parsed_neg.empty);
        let data = seed_data();
        let ctx = ctx_from(&data);
        assert!(!matches_query(&data.notes[0], &parsed_neg, &ctx));
        assert!(!matches_query(&data.notes[0], &parsed, &ctx));
    }

    #[test]
    fn matches_seed_notes_with_qualifiers() {
        let data = seed_data();
        let ctx = ctx_from(&data);
        let book = parse_query("book:Inkwell");
        let matching: Vec<&Note> = data
            .notes
            .iter()
            .filter(|n| matches_query(n, &book, &ctx))
            .collect();
        assert!(!matching.is_empty());
        assert!(matching
            .iter()
            .all(|n| data
                .notebooks
                .iter()
                .any(|b| b.id == n.bookId && b.name == "Inkwell")));

        let status = parse_query("status:on_hold");
        let matching: Vec<&Note> = data
            .notes
            .iter()
            .filter(|n| matches_query(n, &status, &ctx))
            .collect();
        assert!(matching.iter().all(|n| n.status == "onHold"));

        let tag = parse_query("tag:project");
        let matching: Vec<&Note> = data
            .notes
            .iter()
            .filter(|n| matches_query(n, &tag, &ctx))
            .collect();
        assert!(!matching.is_empty());
        assert!(matching
            .iter()
            .all(|n| n.tags.iter().any(|id| data
                .tags
                .iter()
                .any(|t| &t.id == id && t.name.eq_ignore_ascii_case("project")))));
    }

    #[test]
    fn scoring_prefers_title_hits() {
        let data = seed_data();
        let parsed = parse_query("inkwell");
        let mut notes: Vec<&Note> = data.notes.iter().collect();
        notes.sort_by_key(|n| std::cmp::Reverse(score_note(n, &parsed)));
        assert!(score_note(notes[0], &parsed) > 0);
    }

    #[test]
    fn highlight_ranges_are_case_insensitive_and_longest_first() {
        let ranges = highlight_ranges("Hello Rust rustacean", &["rust".into(), "rustacean".into()]);
        assert_eq!(ranges.len(), 2);
        assert_eq!(&"Hello Rust rustacean"[ranges[0].0..ranges[0].1], "Rust");
        assert_eq!(&"Hello Rust rustacean"[ranges[1].0..ranges[1].1], "rustacean");
    }

    #[test]
    fn excerpt_centers_around_first_term() {
        let text = "a".repeat(200) + " needle " + &"b".repeat(200);
        let out = excerpt_around(&text, &["needle".into()], 20);
        assert!(out.contains("needle"));
        assert!(out.starts_with('…'));
        assert!(out.ends_with('…'));
    }
}
