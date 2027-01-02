use super::*;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub(super) struct SearchCursor {
    // Zero keeps the caret at the end when the query is replaced elsewhere.
    bytes_from_end: usize,
}

impl SearchCursor {
    fn offset(&self, text: &str) -> usize {
        text.floor_char_boundary(text.len().saturating_sub(self.bytes_from_end))
    }

    pub fn insert(&mut self, text: &mut String, value: &str) {
        let offset = self.offset(text);
        self.bytes_from_end = text.len() - offset;
        text.insert_str(offset, value);
    }

    /// Returns whether the text changed, or None for keys owned by the parent.
    pub fn handle(
        &mut self,
        text: &mut String,
        key: &gpui::Keystroke,
        read_clipboard: impl FnOnce() -> Option<String>,
    ) -> Option<bool> {
        let cursor = self.offset(text);
        let command = key.modifiers.platform || key.modifiers.control;
        let line = if cfg!(target_os = "macos") {
            key.modifiers.platform
        } else {
            false
        };
        let word = key.modifiers.alt || (!cfg!(target_os = "macos") && key.modifiers.control);
        let left = || {
            if line {
                0
            } else if word {
                let prefix = text[..cursor].trim_end();
                prefix
                    .char_indices()
                    .rev()
                    .find(|(_, ch)| ch.is_whitespace())
                    .map_or(0, |(offset, ch)| offset + ch.len_utf8())
            } else {
                text[..cursor]
                    .grapheme_indices(true)
                    .next_back()
                    .map_or(0, |(offset, _)| offset)
            }
        };
        let right = || {
            if line {
                text.len()
            } else if word {
                let suffix = text[cursor..].trim_start();
                let end = suffix.find(char::is_whitespace).unwrap_or(suffix.len());
                text.len() - suffix.len() + end
            } else {
                cursor + text[cursor..].graphemes(true).next().map_or(0, str::len)
            }
        };

        let next = match key.key.as_str() {
            "left" => left(),
            "right" => right(),
            "home" => 0,
            "end" => text.len(),
            "backspace" | "delete" => {
                let range = if key.key == "backspace" {
                    left()..cursor
                } else {
                    cursor..right()
                };
                let changed = !range.is_empty();
                let next = range.start;
                text.replace_range(range, "");
                self.bytes_from_end = text.len() - next;
                return Some(changed);
            }
            "v" if command => {
                let Some(value) = read_clipboard() else {
                    return Some(false);
                };
                self.insert(text, &value.replace(['\n', '\r'], " "));
                return Some(!value.is_empty());
            }
            _ if !command && !key.modifiers.alt => {
                let value = key
                    .key_char
                    .as_deref()
                    .filter(|value| !value.chars().any(char::is_control))?;
                self.insert(text, value);
                return Some(!value.is_empty());
            }
            _ => return None,
        };
        self.bytes_from_end = text.len() - next;
        Some(false)
    }

    pub fn render(
        &self,
        query: &str,
        placeholder: &str,
        focused: bool,
        font_size: Pixels,
        theme: &Theme,
    ) -> Div {
        let (before, after) = query.split_at(self.offset(query));
        div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .text_size(font_size)
            .text_color(if query.is_empty() {
                theme.text_3()
            } else {
                theme.text()
            })
            .child(before.to_owned())
            .when(focused, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .w(px(1.5))
                        .h(font_size + px(2.))
                        .bg(theme.text()),
                )
            })
            .child(if query.is_empty() {
                placeholder.to_owned()
            } else {
                after.to_owned()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_move_over_graphemes_and_allow_edits_in_the_middle() {
        let mut cursor = SearchCursor::default();
        let mut query = "ab👩‍💻c".to_string();
        let left = gpui::Keystroke::parse("left").unwrap();
        let right = gpui::Keystroke::parse("right").unwrap();
        let delete = gpui::Keystroke::parse("delete").unwrap();

        assert_eq!(cursor.handle(&mut query, &left, || None), Some(false));
        assert_eq!(cursor.handle(&mut query, &left, || None), Some(false));
        assert_eq!(cursor.offset(&query), 2);
        cursor.insert(&mut query, "x");
        assert_eq!(query, "abx👩‍💻c");
        assert_eq!(cursor.handle(&mut query, &delete, || None), Some(true));
        assert_eq!(query, "abxc");
        assert_eq!(cursor.handle(&mut query, &right, || None), Some(false));
        assert_eq!(cursor.offset(&query), query.len());
    }

    #[test]
    fn clearing_a_query_does_not_leave_a_stale_caret() {
        let mut cursor = SearchCursor::default();
        let mut query = "first query".to_string();
        let home = gpui::Keystroke::parse("home").unwrap();
        cursor.handle(&mut query, &home, || None);
        query.clear();
        cursor.insert(&mut query, "next");
        cursor.insert(&mut query, " word");
        assert_eq!(query, "next word");
    }
}
