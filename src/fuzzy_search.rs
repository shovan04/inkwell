//! Word-level fuzzy matching for the in-editor find bar.
//!
//! A query is split on whitespace. Each query word must appear as a
//! case-insensitive subsequence of a body word, in order, without skipping
//! whole words. The selected range spans the first and last matched words.
//! If no word sequence matches, an exact case-insensitive substring search is
//! used as a fallback for unusual punctuation/phrase queries.

use std::ops::Range;

struct Word {
    start: usize,
    end: usize,
    lower: Vec<char>,
}

fn lowercase_chars(text: &str) -> Vec<char> {
    text.chars().flat_map(|c| c.to_lowercase()).collect()
}

fn tokenize(content: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut start: Option<usize> = None;
    for (idx, ch) in content.char_indices() {
        if ch.is_whitespace() {
            if let Some(start_idx) = start.take() {
                words.push(Word {
                    start: start_idx,
                    end: idx,
                    lower: lowercase_chars(&content[start_idx..idx]),
                });
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(start_idx) = start {
        words.push(Word {
            start: start_idx,
            end: content.len(),
            lower: lowercase_chars(&content[start_idx..]),
        });
    }
    words
}

fn query_words(query: &str) -> Option<Vec<Vec<char>>> {
    let words: Vec<Vec<char>> = query.split_whitespace().map(lowercase_chars).collect();
    if words.is_empty() || words.iter().any(|word| word.is_empty()) {
        None
    } else {
        Some(words)
    }
}

fn word_matches(query: &[char], word: &[char]) -> bool {
    if query.is_empty() || query.len() > word.len() {
        return false;
    }
    // Don't treat a very short query as a fuzzy match for a much longer word.
    if word.len() - query.len() > query.len() + 2 {
        return false;
    }
    let mut qi = 0;
    for &wc in word {
        if qi < query.len() && wc == query[qi] {
            qi += 1;
        }
    }
    qi == query.len()
}

/// Minimal last-word index for matching query words `qi..` using body words
/// at `wi` or later. Used to find the tightest sequence in order.
fn best_last(
    qi: usize,
    wi: usize,
    query: &[Vec<char>],
    words: &[Word],
    memo: &mut [Vec<Option<usize>>],
) -> Option<usize> {
    if qi == query.len() {
        return Some(wi.saturating_sub(1));
    }
    if let Some(value) = memo[qi][wi] {
        return Some(value);
    }
    let mut best: Option<usize> = None;
    for j in wi..words.len() {
        if !word_matches(&query[qi], &words[j].lower) {
            continue;
        }
        let last = if qi + 1 == query.len() {
            j
        } else {
            match best_last(qi + 1, j + 1, query, words, memo) {
                Some(value) => value,
                None => continue,
            }
        };
        if best.map_or(true, |current| last < current) {
            best = Some(last);
        }
    }
    memo[qi][wi] = best;
    best
}

fn find_sequence(words: &[Word], query: &[Vec<char>], start_word: usize) -> Option<(usize, usize)> {
    let len = query.len();
    if len == 0 || words.is_empty() {
        return None;
    }
    let start_word = start_word.min(words.len());
    let mut memo = vec![vec![None; words.len() + 1]; len + 1];

    // Choose the first word that yields the earliest ending sequence, then the
    // leftmost such first word.
    let mut best: Option<(usize, usize)> = None; // (last word, first word)
    for j in start_word..words.len() {
        if !word_matches(&query[0], &words[j].lower) {
            continue;
        }
        let last = if len == 1 {
            j
        } else {
            best_last(1, j + 1, query, words, &mut memo)?
        };
        if best.map_or(true, |(best_last, best_first)| {
            (last, j) < (best_last, best_first)
        }) {
            best = Some((last, j));
        }
    }
    let (last, first) = best?;
    let mut sequence = vec![first];
    let mut prev = first;
    for qi in 1..len {
        let mut chosen = None;
        for j in (prev + 1)..words.len() {
            if !word_matches(&query[qi], &words[j].lower) {
                continue;
            }
            let ok = if qi + 1 == len {
                j == last
            } else {
                best_last(qi + 1, j + 1, query, words, &mut memo) == Some(last)
            };
            if ok {
                chosen = Some(j);
                break;
            }
        }
        let j = chosen?;
        sequence.push(j);
        prev = j;
    }
    let last_word = *sequence.last()?;
    Some((first, last_word))
}

/// Find the next match at or after `from`, without wrapping.
fn find_after(content: &str, query: &str, from: usize) -> Option<Range<usize>> {
    let terms = query_words(query)?;
    let words = tokenize(content);
    if words.is_empty() {
        return None;
    }
    let mut start_word = words.partition_point(|word| word.start < from);
    // If the cursor is in the middle of a word, don't match that word from an
    // offset before the cursor; continue with the following word.
    if start_word < words.len() && words[start_word].start < from {
        start_word += 1;
    }
    if let Some((first, last)) = find_sequence(&words, &terms, start_word) {
        return Some(words[first].start..words[last].end);
    }

    // Exact fallback for queries where per-word fuzzy matching is too strict
    // (for example, punctuation attached to every word).
    let lower = content.to_lowercase();
    let needle = query.to_lowercase();
    let rest = lower.get(from..)?;
    let offset = rest.find(&needle)?;
    let start = from + offset;
    Some(start..start + needle.len())
}

/// Find the next match, wrapping to the beginning when needed.
pub fn find_next(content: &str, query: &str, from: usize) -> Option<Range<usize>> {
    let from = from.min(content.len());
    find_after(content, query, from).or_else(|| {
        if from == 0 {
            None
        } else {
            find_after(content, query, 0)
        }
    })
}

/// Count non-overlapping matches and the 1-based index containing `offset`.
pub fn count_and_current(content: &str, query: &str, offset: usize) -> (usize, usize) {
    if query_words(query).is_none() {
        return (0, 0);
    }
    let mut total = 0;
    let mut ended_before = 0;
    let mut cursor = 0usize;
    while let Some(range) = find_after(content, query, cursor) {
        total += 1;
        if range.end <= offset {
            ended_before += 1;
        }
        if range.end <= cursor {
            break;
        }
        cursor = range.end;
        if cursor >= content.len() {
            break;
        }
    }
    let current = if total == 0 {
        0
    } else {
        ended_before.min(total - 1) + 1
    };
    (total, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_matches_single_word_typo() {
        let range = find_next("hello world", "helo", 0).unwrap();
        assert_eq!(&"hello world"[range], "hello");
    }

    #[test]
    fn fuzzy_matches_multiple_words_in_order() {
        let range = find_next("hello world", "helo wrld", 0).unwrap();
        assert_eq!(&"hello world"[range], "hello world");
    }

    #[test]
    fn fuzzy_requires_word_order() {
        assert!(find_next("hello world", "world helo", 0).is_none());
    }

    #[test]
    fn fuzzy_skips_word_containing_midword_cursor() {
        let range = find_next("helo hello world", "helo", 2).unwrap();
        assert_eq!(&"helo hello world"[range], "hello");
    }

    #[test]
    fn fuzzy_matches_word_at_cursor_start() {
        let range = find_next("helo hello", "helo", 0).unwrap();
        assert_eq!(&"helo hello"[range], "helo");
    }

    #[test]
    fn fuzzy_is_case_insensitive() {
        let range = find_next("HELLO WORLD", "helo wrld", 0).unwrap();
        assert_eq!(&"HELLO WORLD"[range], "HELLO WORLD");
    }

    #[test]
    fn fuzzy_wraps_to_the_beginning() {
        let range = find_next("foo bar", "foo", 5).unwrap();
        assert_eq!(&"foo bar"[range], "foo");
    }

    #[test]
    fn fuzzy_rejects_impossible_matches() {
        assert!(find_next("hello world", "xyz", 0).is_none());
    }

    #[test]
    fn fuzzy_counts_and_current() {
        assert_eq!(count_and_current("foo foo bar", "fo", 0), (2, 1));
        assert_eq!(count_and_current("foo foo bar", "fo", 4), (2, 2));
        assert_eq!(count_and_current("foo foo bar", "fo", 100), (2, 2));
        assert_eq!(count_and_current("foo foo", "fo", 1), (2, 1));
        assert_eq!(count_and_current("foo foo", "fo", 2), (2, 1));
        assert_eq!(count_and_current("foo foo bar", "zzz", 0), (0, 0));
    }

    #[test]
    fn fuzzy_uses_whole_words_not_across_spaces() {
        // "foobar" is one word; "fo o" must not match across the boundary.
        assert!(find_next("foobar", "fo o", 0).is_none());
    }
}
