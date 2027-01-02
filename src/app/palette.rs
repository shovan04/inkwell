use super::*;

#[derive(Clone)]
pub(super) enum PaletteAction {
    View(View),
    Note(String),
    Shortcut(ShortcutId),
}

pub(super) struct PaletteItem<'a> {
    pub label: String,
    pub hint: &'static str,
    pub keys: Option<String>,
    pub icon: LucideIcon,
    pub action: PaletteAction,
    pub body: Option<&'a str>,
    pub matched_keys: bool,
}

fn query_parts(query: &str) -> (Option<&'static str>, &str) {
    match query.trim_start().split_once(' ') {
        Some(("n" | "#", rest)) => (Some("Note"), rest),
        Some(("b", rest)) => (Some("Notebook"), rest),
        Some(("t", rest)) => (Some("Tag"), rest),
        Some(("k", rest)) => (Some("Shortcut"), rest),
        Some((">", rest)) => (Some("Command"), rest),
        _ => (None, query),
    }
}

pub(super) fn result_highlight_terms(query: &str, text: &str) -> Vec<String> {
    let (_, query) = query_parts(query);
    if query.trim().is_empty() {
        return Vec::new();
    }
    let text = text.to_lowercase();
    let mut highlights = Vec::new();
    for term in query.split_whitespace().map(str::to_lowercase) {
        highlights.push(term.clone());
        let word = term.trim_matches(|ch: char| !ch.is_alphanumeric());
        if word.is_empty() {
            continue;
        }
        if text.contains(word) {
            if word != term {
                highlights.push(word.to_owned());
            }
        } else {
            highlights.extend(
                text.split(|ch: char| !ch.is_alphanumeric())
                    .filter(|candidate| match_word(word, candidate).is_some())
                    .map(str::to_owned),
            );
        }
    }
    highlights.sort_unstable();
    highlights.dedup();
    highlights
}

pub(super) fn note_highlight_terms(query: &str, title: &str, body: &str) -> Vec<String> {
    let mut highlights = result_highlight_terms(query, title);
    highlights.extend(result_highlight_terms(query, body));
    highlights.sort_unstable();
    highlights.dedup();
    highlights
}

pub(super) fn result_excerpt(query: &str, body: &str) -> Option<(String, Vec<String>)> {
    const CONTEXT_RADIUS: usize = 100;

    if body.trim().is_empty() {
        return None;
    }
    let plain = preview::strip_markdown(body);
    let terms = result_highlight_terms(query, &plain);
    if !search::highlight_ranges(&plain, &terms).is_empty() {
        return Some((
            search::excerpt_around(&plain, &terms, CONTEXT_RADIUS),
            terms,
        ));
    }

    // A match in Markdown source may be absent from the rendered text.
    if !terms.is_empty() || plain.is_empty() {
        let source = body.split_whitespace().collect::<Vec<_>>().join(" ");
        let source_terms = result_highlight_terms(query, &source);
        if plain.is_empty() || !search::highlight_ranges(&source, &source_terms).is_empty() {
            return Some((
                search::excerpt_around(&source, &source_terms, CONTEXT_RADIUS),
                source_terms,
            ));
        }
    }

    Some((
        search::excerpt_around(&plain, &[], CONTEXT_RADIUS),
        Vec::new(),
    ))
}

pub(super) fn filtered_items<'a>(data: &'a PersistedData, query: &str) -> Vec<PaletteItem<'a>> {
    let (scope, query) = query_parts(query);
    let query = query.trim().to_lowercase();
    let terms: Vec<_> = query.split_whitespace().collect();
    let key_query = normalize_shortcut(&query);
    let mut results = Vec::new();
    let mut push = |mut item: PaletteItem<'a>, key: Option<&str>| {
        let key_score = key.and_then(|key| match_shortcut(&key_query, key));
        let score = if query.is_empty() {
            Some((0, 0))
        } else if let Some(score) = key_score {
            Some((0, score))
        } else if let Some(score) = match_label(&query, &terms, &item.label) {
            Some((1, score))
        } else {
            item.body.and_then(|body| {
                let body = body.to_lowercase();
                if body.contains(&query) {
                    Some((2, 0))
                } else {
                    match_words(&terms, &body).map(|score| (2, score + 1))
                }
            })
        };
        if let Some(score) = score {
            item.matched_keys = key_score.is_some();
            results.push((score, item));
        }
    };

    if matches!(scope, None | Some("Command")) {
        push(
            PaletteItem {
                label: "Show pinned notes".into(),
                hint: "View",
                keys: None,
                icon: LucideIcon::Star,
                action: PaletteAction::View(View::Pinned),
                body: None,
                matched_keys: false,
            },
            None,
        );
    }
    if matches!(scope, None | Some("Notebook")) {
        for notebook in &data.notebooks {
            push(
                PaletteItem {
                    label: notebook.name.clone(),
                    hint: "Notebook",
                    keys: None,
                    icon: nb_icon(notebook),
                    action: PaletteAction::View(View::Notebook(notebook.id.clone())),
                    body: None,
                    matched_keys: false,
                },
                None,
            );
        }
    }
    if matches!(scope, None | Some("Tag")) {
        for tag in &data.tags {
            push(
                PaletteItem {
                    label: format!("#{}", tag.name),
                    hint: "Tag",
                    keys: None,
                    icon: LucideIcon::Tag,
                    action: PaletteAction::View(View::Tag(tag.id.clone())),
                    body: None,
                    matched_keys: false,
                },
                None,
            );
        }
    }
    if matches!(scope, None | Some("Shortcut" | "Command")) {
        for shortcut in SHORTCUT_GROUPS.iter().flat_map(|(_, group)| *group) {
            push(
                PaletteItem {
                    label: shortcut.label.into(),
                    hint: "Command",
                    keys: Some(shortcut.display_key()),
                    icon: LucideIcon::Command,
                    action: PaletteAction::Shortcut(shortcut.id),
                    body: None,
                    matched_keys: false,
                },
                Some(shortcut.key),
            );
        }
    }
    if matches!(scope, None | Some("Note")) {
        for note in &data.notes {
            if note.deletedAt.is_some() || note.isTemplate {
                continue;
            }
            push(
                PaletteItem {
                    label: if note.title.trim().is_empty() {
                        "Untitled".into()
                    } else {
                        note.title.clone()
                    },
                    hint: "Note",
                    keys: None,
                    icon: LucideIcon::FileText,
                    action: PaletteAction::Note(note.id.clone()),
                    body: Some(note.body.as_str()),
                    matched_keys: false,
                },
                None,
            );
        }
    }

    results.sort_by_key(|(score, _)| *score);
    results.into_iter().map(|(_, item)| item).collect()
}

fn normalize_shortcut(text: &str) -> Vec<String> {
    let mut parts: Vec<_> = text
        .replace('⌘', " cmd ")
        .replace('⌃', " ctrl ")
        .replace('⌥', " alt ")
        .replace('⇧', " shift ")
        .replace('⌫', " backspace ")
        .replace("++", "+plus")
        .split(|ch: char| ch.is_whitespace() || ch == '-' || ch == '+')
        .filter(|part| !part.is_empty())
        .map(|part| match part {
            "command" | "meta" => "cmd",
            "control" => "ctrl",
            "option" => "alt",
            "." => "period",
            _ => part,
        })
        .map(str::to_owned)
        .collect();
    parts.sort_unstable();
    parts
}

fn match_shortcut(query: &[String], key: &str) -> Option<usize> {
    if query.is_empty() {
        return None;
    }
    let key = normalize_shortcut(key);
    if key == query {
        Some(0)
    } else if query
        .iter()
        .any(|part| matches!(part.as_str(), "cmd" | "ctrl" | "shift" | "alt"))
        && query.iter().all(|part| key.contains(part))
    {
        Some(1)
    } else {
        None
    }
}

fn match_label(query: &str, terms: &[&str], label: &str) -> Option<usize> {
    let label = label.trim_start_matches('#').to_lowercase();
    if label == query {
        Some(0)
    } else if label.starts_with(query) {
        Some(1)
    } else if label.contains(query) {
        Some(2)
    } else {
        match_words(terms, &label).map(|score| 3 + score)
    }
}

/// Match each query term against a separate word, in order. Words between
/// terms can be skipped, including in long note bodies.
fn match_words(terms: &[&str], text: &str) -> Option<usize> {
    let mut words = text
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty());
    let mut score = 0;
    for term in terms {
        let term = term.trim_matches(|ch: char| !ch.is_alphanumeric());
        if term.is_empty() {
            return None;
        }
        score += words.find_map(|word| match_word(term, word))?;
    }
    Some(score)
}

fn match_word(term: &str, word: &str) -> Option<usize> {
    if term == word {
        return Some(0);
    }
    if word.starts_with(term) {
        return Some(1);
    }
    if term.chars().count() < 2 {
        return None;
    }
    if word.contains(term) {
        return Some(2);
    }

    let mut chars = word.chars();
    if term
        .chars()
        .all(|ch| chars.any(|candidate| candidate == ch))
    {
        return Some(3);
    }

    // Allow one mistyped character or one adjacent transposition in longer words.
    let term: Vec<_> = term.chars().collect();
    if term.len() < 4 || term.len() != word.chars().count() {
        return None;
    }
    let word: Vec<_> = word.chars().collect();
    let mut differences = (0..term.len()).filter(|&i| term[i] != word[i]);
    let first = differences.next()?;
    match differences.next() {
        None => Some(4),
        Some(second)
            if second == first + 1
                && term[first] == word[second]
                && term[second] == word[first]
                && differences.next().is_none() =>
        {
            Some(4)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_fuzzy_note_titles_and_contents_across_notebooks() {
        let mut data = data::seed_data();
        data.notes[0].title = "Release planning".into();
        data.notes[1].body = "Release schedule and planning checklist".into();
        let results = filtered_items(&data, "relse plannig");
        assert!(matches!(&results[0].action, PaletteAction::Note(id) if id == &data.notes[0].id));
        assert!(results.iter().any(|item| {
            matches!(&item.action, PaletteAction::Note(id) if id == &data.notes[1].id)
        }));
    }

    #[test]
    fn highlights_actual_fuzzy_matches_and_ignores_the_scope_prefix() {
        let title = "Release planning";
        let body = "The release schedule is ready for planning.";
        let terms = note_highlight_terms("n relse plannig", title, body);
        let ranges = search::highlight_ranges(body, &terms);
        let matches: Vec<_> = ranges
            .into_iter()
            .map(|(start, end)| &body[start..end])
            .collect();
        assert_eq!(matches, ["release", "planning"]);
    }

    #[test]
    fn palette_rows_highlight_fuzzy_titles_and_show_an_excerpt_for_body_matches() {
        let mut data = data::seed_data();
        data.notes[0].title = "Planning".into();
        data.notes[1].title = "Team notes".into();
        data.notes[1].body = format!("{} **Planning** starts Monday.", "İstanbul ".repeat(40));

        let query = "n plannig";
        let results = filtered_items(&data, query);
        let title = &results[0].label;
        assert_eq!(title, "Planning");
        let terms = result_highlight_terms(query, title);
        assert_eq!(search::highlight_ranges(title, &terms), [(0, title.len())]);

        let body = results
            .iter()
            .find(|item| item.label == "Team notes")
            .unwrap();
        let (excerpt, terms) = result_excerpt(query, body.body.unwrap()).unwrap();
        assert!(excerpt.starts_with('…'));
        assert!(!excerpt.contains("**"));
        let matches: Vec<_> = search::highlight_ranges(&excerpt, &terms)
            .into_iter()
            .map(|(start, end)| &excerpt[start..end])
            .collect();
        assert_eq!(matches, ["Planning"]);
    }

    #[test]
    fn title_matches_keep_the_note_body_and_show_context() {
        let data = data::seed_data();
        let results = filtered_items(&data, "thinking");
        let note = results
            .iter()
            .find(|item| item.label == "Reading notes — Thinking in Systems")
            .unwrap();
        let (excerpt, terms) = result_excerpt("thinking", note.body.unwrap()).unwrap();
        assert!(excerpt.contains("Source: Thinking in Systems"));
        let matches: Vec<_> = search::highlight_ranges(&excerpt, &terms)
            .into_iter()
            .map(|(start, end)| &excerpt[start..end])
            .collect();
        assert_eq!(matches, ["Thinking"]);
    }

    #[test]
    fn excerpt_keeps_context_on_both_sides_of_a_fuzzy_match() {
        let filler = "ordinary context ".repeat(20);
        let body = format!(
            "{filler}The team outlined risks before the planning meeting, then assigned owners for follow-up work. {filler}"
        );
        let (excerpt, terms) = result_excerpt("plannig", &body).unwrap();
        assert!(excerpt.contains("The team outlined risks before the planning"));
        assert!(excerpt.contains("assigned owners for follow-up work"));
        assert!(
            search::highlight_ranges(&excerpt, &terms)
                .iter()
                .any(|&(start, end)| &excerpt[start..end] == "planning")
        );
    }

    #[test]
    fn title_only_matches_show_opening_text_without_a_false_highlight() {
        let mut data = data::seed_data();
        data.notes[0].title = "Uruguay".into();
        data.notes[0].body = "**Opening paragraph** with enough context for an excerpt.".into();
        let results = filtered_items(&data, "n uruguay");
        let (excerpt, terms) = result_excerpt("n uruguay", results[0].body.unwrap()).unwrap();
        assert!(excerpt.starts_with("Opening paragraph"));
        assert!(terms.is_empty());
        assert!(result_excerpt("n uruguay", "   ").is_none());
    }

    #[test]
    fn move_to_trash_is_the_first_result_for_its_command_name() {
        let data = data::seed_data();
        for query in ["move to trash", "> move to trash"] {
            let results = filtered_items(&data, query);
            assert!(matches!(
                results[0].action,
                PaletteAction::Shortcut(ShortcutId::Trash)
            ));
        }
    }

    #[test]
    fn searches_key_combinations_and_keeps_scopes_separate() {
        let data = data::seed_data();
        let (query, key) = if cfg!(target_os = "macos") {
            ("command+k", "Cmd+K")
        } else {
            ("control+k", "Ctrl+K")
        };
        let results = filtered_items(&data, query);
        assert!(matches!(
            results[0].action,
            PaletteAction::Shortcut(ShortcutId::Pin)
        ));
        assert_eq!(results[0].keys.as_deref(), Some(key));
        assert!(results[0].matched_keys);
        assert!(
            filtered_items(&data, "b ")
                .iter()
                .all(|item| item.hint == "Notebook")
        );
        assert!(
            filtered_items(&data, "t ")
                .iter()
                .all(|item| item.hint == "Tag")
        );
        assert!(
            filtered_items(&data, "k ")
                .iter()
                .all(|item| item.keys.is_some())
        );
    }

    #[test]
    fn excludes_trashed_notes_and_templates_from_note_search() {
        let mut data = data::seed_data();
        data.notes[0].title = "Quartz Crater".into();
        data.notes[0].deletedAt = Some(1);
        data.notes[1].title = "Quartz Crater".into();
        data.notes[1].isTemplate = true;
        assert!(filtered_items(&data, "n quartz crater").is_empty());
    }
}
