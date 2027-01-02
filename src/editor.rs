#![allow(dead_code)]

//! Native text editor built on GPUI primitives.
//!
//! Implements a CodeMirror-like editor surface for Markdown notes:
//! - multi-line editing with soft wrapping and line numbers
//! - keyboard navigation (arrows, home/end, word movement), selection
//! - copy / cut / paste, undo / redo
//! - IME / dead-key support through `EntityInputHandler`
//! - Markdown syntax highlighting (headings, quotes, lists, emphasis, links,
//!   fenced code blocks via syntect)
//! - formatting commands (bold, italic, strike, code, links, headings, lists,
//!   quotes, code blocks, horizontal rules) ported from `editorBridge.ts`.

use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Focusable, Font, FontStyle, FontWeight,
    GlobalElementId, InspectorElementId, IntoElement, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render,
    SharedString, ShapedLine, Style, Styled, TextAlign, TextRun, UTF16Selection,
    Window, WrappedLine, actions, div, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::data::Settings;
use crate::fuzzy_search;
use crate::highlight::{Span, SyntaxKind, highlight_markdown};
use crate::theme::Theme;

actions!(
    editor,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordBackward,
        DeleteWordForward,
        DeleteLineBackward,
        DeleteLineForward,
        Newline,
        InsertTab,
        Paste,
        Cut,
        Copy,
        Undo,
        Redo,
        Submit,
    ]
);

/// Key bindings for the editor. Context `Editor` limits them to focused editors.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(key_bindings());
}

pub(crate) fn key_bindings() -> impl IntoIterator<Item = KeyBinding> {
    let ctx = Some("Editor");
    [
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("alt-backspace", DeleteWordBackward, ctx),
        KeyBinding::new("alt-delete", DeleteWordForward, ctx),
        KeyBinding::new("ctrl-backspace", DeleteWordBackward, Some(if cfg!(target_os = "macos") { "Editor" } else { "Editor && !NoteEditor" })),
        KeyBinding::new("ctrl-delete", DeleteWordForward, ctx),
        KeyBinding::new("cmd-backspace", DeleteLineBackward, Some("Editor && !NoteEditor")),
        KeyBinding::new("cmd-delete", DeleteLineForward, ctx),
        KeyBinding::new("cmd-alt-backspace", DeleteWordBackward, ctx),
        KeyBinding::new("cmd-alt-delete", DeleteWordForward, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("shift-left", SelectLeft, ctx),
        KeyBinding::new("shift-right", SelectRight, ctx),
        KeyBinding::new("alt-left", WordLeft, ctx),
        KeyBinding::new("alt-right", WordRight, ctx),
        KeyBinding::new("alt-shift-left", SelectWordLeft, ctx),
        KeyBinding::new("alt-shift-right", SelectWordRight, ctx),
        KeyBinding::new("up", Up, Some("Editor && !TagPicker")),
        KeyBinding::new("down", Down, Some("Editor && !TagPicker")),
        KeyBinding::new("shift-up", SelectUp, ctx),
        KeyBinding::new("shift-down", SelectDown, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("shift-home", SelectHome, ctx),
        KeyBinding::new("shift-end", SelectEnd, ctx),
        KeyBinding::new("cmd-left", Home, ctx),
        KeyBinding::new("cmd-right", End, ctx),
        KeyBinding::new("cmd-shift-left", SelectHome, ctx),
        KeyBinding::new("cmd-shift-right", SelectEnd, ctx),
        KeyBinding::new("cmd-a", SelectAll, ctx),
        KeyBinding::new("ctrl-a", SelectAll, ctx),
        KeyBinding::new("cmd-c", Copy, ctx),
        KeyBinding::new("cmd-x", Cut, ctx),
        KeyBinding::new(if cfg!(target_os = "macos") { "cmd-v" } else { "ctrl-v" }, Paste, ctx),
        KeyBinding::new("cmd-z", Undo, ctx),
        KeyBinding::new("shift-cmd-z", Redo, ctx),
        KeyBinding::new("ctrl-z", Undo, ctx),
        KeyBinding::new("shift-ctrl-z", Redo, ctx),
        KeyBinding::new("ctrl-y", Redo, ctx),
        KeyBinding::new("enter", Newline, Some("Editor && !TagPicker && !Dialog")),
        KeyBinding::new("tab", InsertTab, ctx),
    ]
}

#[derive(Clone)]
pub struct EditorConfig {
    pub multiline: bool,
    pub read_only: bool,
    pub show_line_numbers: bool,
    pub line_wrapping: bool,
    pub placeholder: SharedString,
    pub font_family: SharedString,
    pub font_weight: FontWeight,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub theme: Theme,
    pub next_focus: Option<FocusHandle>,
}

impl EditorConfig {
    pub fn title(theme: Theme, next_focus: Option<FocusHandle>) -> Self {
        Self {
            multiline: false,
            read_only: false,
            show_line_numbers: false,
            line_wrapping: false,
            placeholder: "Untitled".into(),
            font_family: ".SystemUIFont".into(),
            font_weight: FontWeight::BOLD,
            font_size: px(21.),
            line_height: px(32.),
            theme,
            next_focus,
        }
    }

    pub fn body(theme: Theme, settings: &Settings) -> Self {
        let family: SharedString = match settings.editorFont.as_str() {
            "sans" => ".SystemUIFont".into(),
            "serif" => "Georgia".into(),
            _ => "Menlo".into(),
        };
        let font_size = px(settings.editorFontSize as f32);
        let line_height = px(settings.editorFontSize as f32 * settings.editorLineHeight as f32);
        Self {
            multiline: true,
            read_only: false,
            show_line_numbers: settings.showLineNumbers,
            line_wrapping: settings.lineWrapping,
            placeholder: "Start writing…".into(),
            font_family: family,
            font_weight: FontWeight::NORMAL,
            font_size,
            line_height,
            theme,
            next_focus: None,
        }
    }
}

#[derive(Clone, Debug)]
struct Snapshot {
    content: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    Bold,
    Italic,
    Strike,
    Code,
    CodeBlock,
    Link,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
    Ul,
    Ol,
    Task,
    Quote,
    Hr,
}

impl FormatKind {
    fn line_kind(self) -> Option<LineKind> {
        match self {
            FormatKind::H1 => Some(LineKind::Heading(1)),
            FormatKind::H2 => Some(LineKind::Heading(2)),
            FormatKind::H3 => Some(LineKind::Heading(3)),
            FormatKind::H4 => Some(LineKind::Heading(4)),
            FormatKind::H5 => Some(LineKind::Heading(5)),
            FormatKind::H6 => Some(LineKind::Heading(6)),
            FormatKind::Ul => Some(LineKind::Ul),
            FormatKind::Ol => Some(LineKind::Ol),
            FormatKind::Task => Some(LineKind::Task),
            FormatKind::Quote => Some(LineKind::Quote),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineKind {
    Heading(usize),
    Ul,
    Ol,
    Task,
    Quote,
}

struct LayoutLine {
    start: usize,
    text_len: usize,
    y: Pixels,
    height: Pixels,
    wrapped: WrappedLine,
}

struct LayoutSnapshot {
    lines: Vec<LayoutLine>,
    content_len: usize,
    text_x: Pixels,
    wrap_width: Option<Pixels>,
    bounds: Bounds<Pixels>,
}

fn point_for_index_in(
    lines: &[LayoutLine],
    content_len: usize,
    text_x: Pixels,
    index: usize,
    line_height: Pixels,
) -> Point<Pixels> {
    if lines.is_empty() {
        return point(text_x, px(0.));
    }
    let idx = index.min(content_len);
    let line_index = lines
        .partition_point(|l| l.start <= idx)
        .saturating_sub(1);
    let line = &lines[line_index];
    let local = (idx.saturating_sub(line.start)).min(line.text_len);
    let pos = line
        .wrapped
        .position_for_index(local, line_height)
        .unwrap_or(point(px(0.), px(0.)));
    point(text_x + pos.x, line.y + pos.y)
}

fn index_for_point_in(
    lines: &[LayoutLine],
    bounds: Bounds<Pixels>,
    text_x: Pixels,
    position: Point<Pixels>,
    line_height: Pixels,
) -> usize {
    if lines.is_empty() {
        return 0;
    }
    let local = position - bounds.origin;
    let y = local.y;
    let x = local.x - text_x;
    let mut chosen = lines.last().unwrap();
    for line in lines {
        if y < line.y + line.height {
            chosen = line;
            break;
        }
    }
    let local_y = (y - chosen.y).max(px(0.));
    let local_point = point(x, local_y);
    let idx = chosen
        .wrapped
        .closest_index_for_position(local_point, line_height)
        .unwrap_or_else(|e| e);
    chosen.start + idx.min(chosen.text_len)
}

impl LayoutSnapshot {
    fn point_for_index(&self, index: usize, line_height: Pixels) -> Point<Pixels> {
        point_for_index_in(
            &self.lines,
            self.content_len,
            self.text_x,
            index,
            line_height,
        )
    }

    fn index_for_point(&self, position: Point<Pixels>, line_height: Pixels) -> usize {
        index_for_point_in(&self.lines, self.bounds, self.text_x, position, line_height)
    }
}

// Select the Unicode word under the pointer. At a word boundary, prefer
// the preceding word when the caret is immediately after it.
fn word_range_at(text: &str, index: usize) -> Range<usize> {
    use unicode_segmentation::UnicodeSegmentation;
    let index = text.floor_char_boundary(index.min(text.len()));
    let mut previous = 0..0;
    for (start, word) in text.split_word_bound_indices() {
        let end = start + word.len();
        if start == index && word.chars().all(char::is_whitespace) && previous.end == index {
            return previous;
        }
        if index < end { return start..end; }
        previous = start..end;
    }
    previous
}

pub struct TextEditor {
    note_editor: bool,
    pasted_images: crate::attachments::Attachments,
    paste_error: Option<String>,
    search_highlights: Vec<String>,
    search_ranges: Vec<(usize, usize)>,
    cursor_visible: bool,
    blink_task: Option<gpui::Task<()>>,
    focus_handle: FocusHandle,
    config: EditorConfig,
    content: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    last_layout: Option<LayoutSnapshot>,
    last_bounds: Option<Bounds<Pixels>>,
    cached_height: Option<Pixels>,
    is_selecting: bool,
    desired_col: Option<usize>,
    horizontal_scroll: Pixels,
    revision: u64,
}

impl TextEditor {
    pub fn new(config: EditorConfig, initial: impl Into<String>, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let content = normalize_newlines(&initial.into());
        Self {
            focus_handle,
            note_editor: false,
            pasted_images: Default::default(),
            paste_error: None,
            search_highlights: Vec::new(),
            search_ranges: Vec::new(),
            cursor_visible: true,
            blink_task: None,
            config,
            content,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_layout: None,
            last_bounds: None,
            cached_height: None,
            is_selecting: false,
            desired_col: None,
            horizontal_scroll: px(0.),
            revision: 0,
        }
    }

    fn reset_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                if this.update(cx, |editor, cx| {
                    editor.cursor_visible = !editor.cursor_visible;
                    cx.notify();
                }).is_err() { break; }
            }
        }));
    }

    pub fn focus_handle_ref(&self) -> &FocusHandle {
        &self.focus_handle
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn config(&self) -> &EditorConfig {
        &self.config
    }

    /// Replace the content programmatically (note switch). Resets history and cursor.
    pub fn set_content(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = normalize_newlines(text);
        if self.content == text {
            return;
        }
        self.content = text;
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_layout = None;
        self.cached_height = None;
        self.desired_col = None;
        self.horizontal_scroll = px(0.);
        self.refresh_search_ranges();
        self.revision = self.revision.wrapping_add(1);
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    /// Update configuration (theme, read-only, line numbers, wrapping, font).
    /// When `keep_content` is false the editor's content is preserved regardless;
    /// this flag exists for clarity at call sites.
    pub fn set_config(&mut self, config: EditorConfig, cx: &mut Context<Self>) {
        let changed = config.read_only != self.config.read_only
            || config.show_line_numbers != self.config.show_line_numbers
            || config.line_wrapping != self.config.line_wrapping
            || config.font_size != self.config.font_size
            || config.line_height != self.config.line_height
            || config.font_family != self.config.font_family
            || config.font_weight != self.config.font_weight
            || config.theme.id != self.config.theme.id
            || config.read_only != self.config.read_only;
        self.config = config;
        if changed {
            self.cached_height = None;
            cx.notify();
        }
    }

    pub fn set_read_only(&mut self, read_only: bool, cx: &mut Context<Self>) {
        if self.config.read_only != read_only {
            self.config.read_only = read_only;
            cx.notify();
        }
    }

    pub fn set_placeholder(&mut self, placeholder: SharedString, cx: &mut Context<Self>) {
        self.config.placeholder = placeholder;
        cx.notify();
    }

    pub fn set_next_focus(&mut self, next: Option<FocusHandle>) {
        self.config.next_focus = next;
    }

    pub fn enable_note_shortcuts(&mut self) {
        self.note_editor = true;
    }

    pub fn set_search_highlights(
        &mut self,
        terms: &[String],
        reveal_first: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_highlights == terms && !reveal_first {
            return;
        }
        self.search_highlights = terms.to_vec();
        self.refresh_search_ranges();
        if reveal_first && let Some(&(start, _)) = self.search_ranges.first() {
            self.move_to(start, window, cx);
        } else {
            cx.notify();
        }
    }

    fn refresh_search_ranges(&mut self) {
        self.search_ranges = crate::search::highlight_ranges(&self.content, &self.search_highlights);
    }

    pub fn find_next(&mut self, query: &str, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(range) = fuzzy_search::find_next(&self.content, query, self.cursor_offset()) else {
            return false;
        };
        self.selected_range = range;
        self.selection_reversed = false;
        self.desired_col = None;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
        true
    }

    pub fn selection(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    /// (line, col) 1-based, selected char count.
    pub fn cursor_info(&self) -> (usize, usize, usize) {
        let cursor = self.cursor_offset();
        let before = &self.content[..cursor];
        let line = 1 + before.bytes().filter(|&b| b == b'\n').count();
        let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col = 1 + self.content[line_start..cursor].chars().count();
        let selected = self.content[self.selected_range.clone()].chars().count();
        (line, col, selected)
    }

    /// Caret position in window coordinates plus the line height, using the
    /// layout captured by the last paint. Used to keep the caret in view.
    pub fn caret_geometry(&self) -> Option<(Point<Pixels>, Pixels)> {
        let layout = self.last_layout.as_ref()?;
        let point_in_text = layout.point_for_index(self.cursor_offset(), self.config.line_height);
        Some((
            point(
                layout.bounds.left() + point_in_text.x,
                layout.bounds.top() + point_in_text.y,
            ),
            self.config.line_height,
        ))
    }

    // ---- editing primitives ----

    fn push_undo(&mut self) {
        self.undo_stack.push(Snapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        if self.undo_stack.len() > 500 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn after_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_blink(cx);
        self.marked_range = None;
        self.desired_col = None;
        // Keep the last measured wrapped height until the next paint. Clearing it
        // collapses the scroll content to the logical line count on every edit.
        self.refresh_search_ranges();
        self.revision = self.revision.wrapping_add(1);
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    /// Replace `range` with `text` and set the selection. When `push_undo` is
    /// true the current state is recorded first.
    fn replace_range(
        &mut self,
        range: Range<usize>,
        text: &str,
        new_selection: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len());
        let (start, end) = if start <= end { (start, end) } else { (end, start) };
        let mut next = String::with_capacity(self.content.len() - (end - start) + text.len());
        next.push_str(&self.content[..start]);
        next.push_str(text);
        next.push_str(&self.content[end..]);
        self.content = next;
        self.selected_range = new_selection;
        self.selection_reversed = false;
        self.after_change(window, cx);
    }

    fn edit_with_undo(
        &mut self,
        range: Range<usize>,
        text: &str,
        new_selection: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.push_undo();
        self.replace_range(range, text, new_selection, window, cx);
    }

    fn delete_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only || self.selected_range.is_empty() {
            return;
        }
        let range = self.selected_range.clone();
        self.push_undo();
        let at = range.start;
        self.replace_range(range, "", at..at, window, cx);
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let offset = offset.min(self.content.len());
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.desired_col = None;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let offset = offset.min(self.content.len());
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.desired_col = None;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn prev_word_boundary(&self, offset: usize) -> usize {
        let mut chars = self.content[..offset].char_indices().rev().peekable();
        let Some((mut start, first)) = chars.next() else { return 0; };
        if first == '\n' { return start; }
        let class = |c: char| if c.is_whitespace() { 0 } else if c.is_alphanumeric() || c == '_' { 1 } else { 2 };
        if class(first) == 0 {
            while let Some(&(i, c)) = chars.peek() {
                if c == '\n' || class(c) != 0 { break; }
                start = i;
                chars.next();
            }
            if let Some((i, c)) = chars.next() {
                if c == '\n' { return start; }
                start = i;
                let kind = class(c);
                while let Some(&(i, c)) = chars.peek() {
                    if class(c) != kind || c == '\n' { break; }
                    start = i;
                    chars.next();
                }
            }
        } else {
            let kind = class(first);
            while let Some(&(i, c)) = chars.peek() {
                if class(c) != kind || c == '\n' { break; }
                start = i;
                chars.next();
            }
        }
        start
    }

    fn next_word_boundary(&self, offset: usize) -> usize {
        let mut chars = self.content[offset..].char_indices().peekable();
        let Some((_, first)) = chars.next() else { return self.content.len(); };
        let class = |c: char| if c.is_whitespace() { 0 } else if c.is_alphanumeric() || c == '_' { 1 } else { 2 };
        let mut end = offset + first.len_utf8();
        if first == '\n' { return end; }
        let mut kind = class(first);
        if kind == 0 {
            while let Some(&(i, c)) = chars.peek() {
                if c == '\n' || class(c) != 0 { break; }
                end = offset + i + c.len_utf8();
                chars.next();
            }
            if let Some((i, c)) = chars.next() {
                if c == '\n' { return end; }
                end = offset + i + c.len_utf8();
                kind = class(c);
            }
        }
        while let Some(&(i, c)) = chars.peek() {
            if class(c) != kind || c == '\n' { break; }
            end = offset + i + c.len_utf8();
            chars.next();
        }
        end
    }

    fn line_start_of(&self, offset: usize) -> usize {
        self.content[..offset.min(self.content.len())]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0)
    }

    fn line_end_of(&self, offset: usize) -> usize {
        let offset = offset.min(self.content.len());
        self.content[offset..]
            .find('\n')
            .map(|i| offset + i)
            .unwrap_or(self.content.len())
    }

    /// Character column (0-based) within the logical line containing `offset`.
    fn char_col(&self, offset: usize) -> usize {
        let start = self.line_start_of(offset);
        self.content[start..offset].chars().count()
    }

    /// Byte offset in the line starting at `line_start`, clamped to the line end.
    fn offset_for_col(&self, line_start: usize, col: usize) -> usize {
        let line_end = self.line_end_of(line_start);
        let mut count = 0;
        for (idx, _) in self.content[line_start..line_end].char_indices() {
            if count == col {
                return line_start + idx;
            }
            count += 1;
        }
        line_end
    }

    fn move_vertical(&mut self, delta: isize, extend: bool, window: &Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let col = self.desired_col.unwrap_or_else(|| self.char_col(cursor));
        let line_start = self.line_start_of(cursor);
        let target_start = if delta < 0 {
            if line_start == 0 {
                0
            } else {
                self.line_start_of(line_start - 1)
            }
        } else {
            let line_end = self.line_end_of(cursor);
            if line_end >= self.content.len() {
                let end = self.content.len();
                if extend {
                    self.select_to(end, window, cx);
                } else {
                    self.move_to(end, window, cx);
                }
                self.desired_col = Some(col);
                return;
            }
            line_end + 1
        };
        let target = self.offset_for_col(target_start, col);
        if extend {
            self.select_to(target, window, cx);
        } else {
            self.move_to(target, window, cx);
        }
        self.desired_col = Some(col);
    }

    // ---- actions ----

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        if self.selected_range.is_empty() {
            let cur = self.cursor_offset();
            let prev = self.previous_boundary(cur);
            if prev == cur {
                window.play_system_bell();
                return;
            }
            self.push_undo();
            self.replace_range(prev..cur, "", prev..prev, window, cx);
        } else {
            self.delete_selection(window, cx);
        }
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        if self.selected_range.is_empty() {
            let cur = self.cursor_offset();
            let next = self.next_boundary(cur);
            if next == cur {
                window.play_system_bell();
                return;
            }
            self.push_undo();
            self.replace_range(cur..next, "", cur..cur, window, cx);
        } else {
            self.delete_selection(window, cx);
        }
    }

    fn delete_line_backward(&mut self, _: &DeleteLineBackward, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only { return; }
        if !self.selected_range.is_empty() { self.delete_selection(window, cx); return; }
        let cursor = self.cursor_offset();
        let mut start = self.line_start_of(cursor);
        if start == cursor { start = self.previous_boundary(cursor); }
        if start < cursor {
            self.push_undo();
            self.replace_range(start..cursor, "", start..start, window, cx);
        }
    }

    fn delete_line_forward(&mut self, _: &DeleteLineForward, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only { return; }
        if !self.selected_range.is_empty() { self.delete_selection(window, cx); return; }
        let cursor = self.cursor_offset();
        let mut end = self.line_end_of(cursor);
        if end == cursor { end = self.next_boundary(cursor); }
        if end > cursor {
            self.push_undo();
            self.replace_range(cursor..end, "", cursor..cursor, window, cx);
        }
    }

    fn delete_word_backward(
        &mut self,
        _: &DeleteWordBackward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.read_only {
            return;
        }
        if !self.selected_range.is_empty() {
            self.delete_selection(window, cx);
            return;
        }
        let cur = self.cursor_offset();
        let prev = self.prev_word_boundary(cur);
        if prev == cur {
            return;
        }
        self.push_undo();
        self.replace_range(prev..cur, "", prev..prev, window, cx);
    }

    fn delete_word_forward(
        &mut self,
        _: &DeleteWordForward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.read_only {
            return;
        }
        if !self.selected_range.is_empty() {
            self.delete_selection(window, cx);
            return;
        }
        let cur = self.cursor_offset();
        let next = self.next_word_boundary(cur);
        if next == cur {
            return;
        }
        self.push_undo();
        self.replace_range(cur..next, "", cur..cur, window, cx);
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            self.move_to(prev, window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx);
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            self.move_to(next, window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx);
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        let prev = self.previous_boundary(self.cursor_offset());
        self.select_to(prev, window, cx);
    }

    fn select_right(
        &mut self,
        _: &SelectRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = self.next_boundary(self.cursor_offset());
        self.select_to(next, window, cx);
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.prev_word_boundary(self.cursor_offset());
            self.move_to(prev, window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx);
        }
    }

    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_word_boundary(self.cursor_offset());
            self.move_to(next, window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx);
        }
    }

    fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.prev_word_boundary(self.cursor_offset());
        self.select_to(prev, window, cx);
    }

    fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = self.next_word_boundary(self.cursor_offset());
        self.select_to(next, window, cx);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1, false, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1, false, window, cx);
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1, true, window, cx);
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1, true, window, cx);
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let target = self.line_start_of(cursor);
        self.move_to(target, window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let target = self.line_end_of(cursor);
        self.move_to(target, window, cx);
    }

    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let target = self.line_start_of(cursor);
        self.select_to(target, window, cx);
    }

    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let target = self.line_end_of(cursor);
        self.select_to(target, window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.select_all_text(window, cx);
    }

    pub fn select_all_text(&mut self, window: &Window, cx: &mut Context<Self>) {
        let end = self.content.len();
        self.selected_range = 0..end;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        if !self.config.multiline {
            self.submit_impl(window, cx);
            return;
        }
        let range = self.selected_range.clone();
        let at = range.start;
        self.push_undo();
        self.replace_range(range, "\n", at + 1..at + 1, window, cx);
    }

    fn insert_tab(&mut self, _: &InsertTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        if !self.config.multiline {
            self.submit_impl(window, cx);
            return;
        }
        let range = self.selected_range.clone();
        let at = range.start;
        self.push_undo();
        self.replace_range(range, "  ", at + 2..at + 2, window, cx);
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_impl(window, cx);
    }

    fn submit_impl(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.config.next_focus.clone() {
            window.focus(&next, cx);
            cx.notify();
        }
    }

    pub fn undo_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.undo(&Undo, window, cx);
    }

    pub fn redo_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.redo(&Redo, window, cx);
    }

    pub fn take_pasted_images(&mut self) -> (crate::attachments::Attachments, Option<String>) {
        (std::mem::take(&mut self.pasted_images), self.paste_error.take())
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        let Some(clipboard) = cx.read_from_clipboard() else {
            return;
        };
        if self.note_editor && self.config.multiline {
            match crate::attachments::images_from_clipboard(&clipboard) {
                Ok(Some(images)) => {
                    let range = self.marked_range.as_ref().unwrap_or(&self.selected_range);
                    let before = &self.content[..range.start];
                    let after = &self.content[range.end..];
                    let leading = if before.is_empty() || before.ends_with("\n\n") {
                        ""
                    } else if before.ends_with('\n') { "\n" } else { "\n\n" };
                    let trailing = if after.starts_with("\n\n") {
                        ""
                    } else if after.starts_with('\n') { "\n" } else { "\n\n" };
                    let text = format!("{leading}{}{trailing}", images.markdown);
                    self.pasted_images.extend(images.attachments);
                    self.insert_text_from_input(&text, None, window, cx);
                    return;
                }
                Err(error) => {
                    self.paste_error = Some(error);
                    cx.notify();
                    return;
                }
                Ok(None) => {}
            }
        }
        if let Some(text) = clipboard.text() {
            self.insert_text_from_input(&text, None, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only || self.selected_range.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.content[self.selected_range.clone()].to_string(),
        ));
        self.delete_selection(window, cx);
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        let Some(prev) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(Snapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.content = prev.content;
        self.selected_range = clamp_range(&prev.selected_range, self.content.len());
        self.selection_reversed = prev.selection_reversed;
        self.marked_range = None;
        self.desired_col = None;
        // Keep the last measured wrapped height until the next paint. Clearing it
        // collapses the scroll content to the logical line count on every edit.
        self.refresh_search_ranges();
        self.revision = self.revision.wrapping_add(1);
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(Snapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.content = next.content;
        self.selected_range = clamp_range(&next.selected_range, self.content.len());
        self.selection_reversed = next.selection_reversed;
        self.marked_range = None;
        self.desired_col = None;
        // Keep the last measured wrapped height until the next paint. Clearing it
        // collapses the scroll content to the logical line count on every edit.
        self.refresh_search_ranges();
        self.revision = self.revision.wrapping_add(1);
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    // ---- mouse ----

    fn index_for_mouse(&self, position: Point<Pixels>) -> usize {
        match (&self.last_layout, &self.last_bounds) {
            (Some(layout), Some(_)) => layout.index_for_point(position, self.config.line_height),
            _ => self.cursor_offset(),
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        self.is_selecting = true;
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        let idx = self.index_for_mouse(event.position);
        if !event.modifiers.shift && event.click_count >= 2 {
            let idx = self.content.floor_char_boundary(idx.min(self.content.len()));
            let range = if event.click_count >= 3 {
                self.line_start_of(idx)..self.line_end_of(idx)
            } else {
                word_range_at(&self.content, idx)
            };
            self.selected_range = range;
            self.selection_reversed = false;
            self.desired_col = None;
            self.is_selecting = false;
            window.notify_text_selection_changed(&self.focus_handle);
            cx.notify();
        } else if event.modifiers.shift {
            self.select_to(idx, window, cx);
        } else {
            self.move_to(idx, window, cx);
        }
    }

    fn on_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let idx = self.index_for_mouse(event.position);
            self.select_to(idx, window, cx);
        }
    }

    // ---- UTF-16 helpers ----

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf16_count = 0;
        for (byte_idx, ch) in self.content.char_indices() {
            if utf16_count >= offset {
                return byte_idx;
            }
            utf16_count += ch.len_utf16();
        }
        self.content.len()
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let offset = offset.min(self.content.len());
        for (byte_idx, ch) in self.content.char_indices() {
            if byte_idx >= offset {
                break;
            }
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    // ---- input ----

    fn insert_text_from_input(
        &mut self,
        text: &str,
        replacement: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.read_only {
            return;
        }
        let mut text = normalize_newlines(text);
        if !self.config.multiline {
            text = text.replace('\n', " ");
        }
        let range = replacement
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len());
        let at = start;
        self.push_undo();
        self.replace_range(start..end, &text, at + text.len()..at + text.len(), window, cx);
    }

    // ---- Markdown formatting commands ----

    /// Replaces the current selection (or inserts at the cursor) with `text`.
    pub fn insert_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        self.insert_text_from_input(text, None, window, cx);
    }

    pub fn apply_format(&mut self, kind: FormatKind, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.read_only {
            return;
        }
        match kind {
            FormatKind::Bold => self.toggle_inline("**", "**", "bold text", window, cx),
            FormatKind::Italic => self.toggle_inline("*", "*", "italic text", window, cx),
            FormatKind::Strike => self.toggle_inline("~~", "~~", "strikethrough", window, cx),
            FormatKind::Code => self.toggle_inline("`", "`", "code", window, cx),
            FormatKind::CodeBlock => self.apply_code_block(window, cx),
            FormatKind::Link => self.apply_link(window, cx),
            FormatKind::Hr => self.apply_hr(window, cx),
            other => {
                if let Some(lk) = other.line_kind() {
                    self.apply_line_format(lk, window, cx);
                }
            }
        }
    }

    fn toggle_inline(
        &mut self,
        before: &str,
        after: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = clamp_range(&self.selected_range, self.content.len());
        let from = range.start;
        let to = range.end;
        let sel = self.content[from..to].to_string();

        // 1. Selection itself includes the markers.
        if sel.len() >= before.len() + after.len()
            && sel.starts_with(before)
            && sel.ends_with(after)
        {
            let inner = &sel[before.len()..sel.len() - after.len()];
            self.edit_with_undo(
                from..to,
                inner,
                from..from + inner.len(),
                window,
                cx,
            );
            return;
        }

        // 2. Markers immediately around the selection.
        let before_start = from.saturating_sub(before.len());
        let before_text = &self.content[before_start..from];
        let after_end = (to + after.len()).min(self.content.len());
        let after_text = &self.content[to..after_end];
        if before_text == before && after_text == after {
            let new_from = from - before.len();
            let new_to = to - before.len();
            let mut next = String::with_capacity(self.content.len() - before.len() - after.len());
            next.push_str(&self.content[..new_from]);
            next.push_str(&self.content[from..to]);
            next.push_str(&self.content[after_end..]);
            self.push_undo();
            self.content = next;
            self.selected_range = new_from..new_to;
            self.selection_reversed = false;
            self.after_change(window, cx);
            return;
        }

        // 3. Selection sits inside markers on the same line.
        let line_start = self.line_start_of(from);
        let line_end = self.line_end_of(to);
        if !self.content[from..to].contains('\n') {
            let lead = &self.content[line_start..from];
            if let Some(open_idx) = lead.rfind(before) {
                let trail = &self.content[to..line_end];
                if let Some(close_idx) = trail.find(after) {
                    let open_pos = line_start + open_idx;
                    let close_pos = to + close_idx;
                    let mut next = String::with_capacity(self.content.len());
                    next.push_str(&self.content[..open_pos]);
                    next.push_str(&self.content[open_pos + before.len()..from]);
                    next.push_str(&self.content[from..to]);
                    next.push_str(&self.content[to..close_pos]);
                    next.push_str(&self.content[close_pos + after.len()..]);
                    let new_from = from - before.len();
                    let new_to = to - before.len();
                    self.push_undo();
                    self.content = next;
                    self.selected_range = new_from..new_to;
                    self.selection_reversed = false;
                    self.after_change(window, cx);
                    return;
                }
            }
        }

        // 4. Wrap.
        let content = if sel.is_empty() {
            placeholder.to_string()
        } else {
            sel
        };
        let insert = format!("{before}{content}{after}");
        let new_from = from + before.len();
        let new_to = new_from + content.len();
        self.edit_with_undo(from..to, &insert, new_from..new_to, window, cx);
    }

    fn apply_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let range = clamp_range(&self.selected_range, self.content.len());
        let sel = self.content[range.clone()].to_string();
        let text = if sel.is_empty() {
            "link text".to_string()
        } else {
            sel
        };
        let insert = format!("[{text}](url)");
        let url_start = range.start + 1 + text.len() + 2;
        self.edit_with_undo(
            range.start..range.end,
            &insert,
            url_start..url_start + 3,
            window,
            cx,
        );
    }

    fn apply_code_block(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let range = clamp_range(&self.selected_range, self.content.len());
        let sel = self.content[range.clone()].to_string();
        if !sel.is_empty() {
            let trailing = if sel.ends_with('\n') { "" } else { "\n" };
            let insert = format!("```\n{sel}{trailing}```");
            let end = range.start + insert.len();
            self.edit_with_undo(range.start..range.end, &insert, end..end, window, cx);
        } else {
            let insert = "```\n\n```";
            let cursor = range.start + 4;
            self.edit_with_undo(range.start..range.end, insert, cursor..cursor, window, cx);
        }
    }

    fn apply_hr(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let range = clamp_range(&self.selected_range, self.content.len());
        let line_end = self.line_end_of(range.end);
        let insert = "\n\n---\n";
        let at = line_end;
        self.edit_with_undo(at..at, insert, at + insert.len()..at + insert.len(), window, cx);
    }

    fn apply_line_format(
        &mut self,
        kind: LineKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = clamp_range(&self.selected_range, self.content.len());
        let first_line = self.content[..range.start].bytes().filter(|&b| b == b'\n').count();
        let last_line = self.content[..range.end].bytes().filter(|&b| b == b'\n').count();

        // Collect line ranges.
        let mut line_ranges: Vec<(usize, usize)> = Vec::new();
        {
            let mut start = 0usize;
            for (idx, line) in self.content.split('\n').enumerate() {
                let end = start + line.len();
                line_ranges.push((start, end));
                start = end + 1;
                let _ = idx;
            }
        }

        let lines: Vec<&str> = (first_line..=last_line)
            .filter_map(|n| line_ranges.get(n))
            .map(|&(s, e)| &self.content[s..e])
            .collect();

        let non_empty: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, text)| !text.trim().is_empty())
            .map(|(i, _)| i)
            .collect();
        let targets: Vec<usize> = if non_empty.is_empty() {
            vec![0]
        } else {
            non_empty
        };
        let has_kind = |text: &str| -> bool {
            match kind {
                LineKind::Heading(level) => {
                    let t = text.trim_start();
                    let hashes = t.bytes().take_while(|&b| b == b'#').count();
                    hashes == level && t[hashes..].starts_with(' ')
                }
                LineKind::Ul => strip_line_marker(text).0 == Some(MarkerMatch::Ul),
                LineKind::Ol => strip_line_marker(text).0 == Some(MarkerMatch::Ol),
                LineKind::Task => strip_line_marker(text).0 == Some(MarkerMatch::Task),
                LineKind::Quote => text.trim_start().starts_with('>'),
            }
        };
        let all_have = targets.iter().all(|&i| has_kind(lines[i]));

        let mut new_lines: Vec<String> = Vec::with_capacity(lines.len());
        let mut counter = 0usize;
        for (i, text) in lines.iter().enumerate() {
            if text.trim().is_empty() && lines.len() > 1 {
                new_lines.push((*text).to_string());
                continue;
            }
            let indent_len = text.len() - text.trim_start_matches([' ', '\t']).len();
            let indent = &text[..indent_len];
            let mut rest = text[indent_len..].to_string();

            if all_have {
                match kind {
                    LineKind::Heading(level) => {
                        let marker = format!("{} ", "#".repeat(level));
                        if let Some(stripped) = rest.strip_prefix(&marker) {
                            rest = stripped.to_string();
                        }
                    }
                    _ => {
                        let (marker, marker_len) = strip_line_marker(&rest);
                        if marker.is_some() && marker_len > 0 {
                            rest = rest[marker_len..].to_string();
                        }
                    }
                }
                new_lines.push(format!("{indent}{rest}"));
                continue;
            }

            if kind == LineKind::Quote {
                new_lines.push(format!("{indent}> {rest}"));
                continue;
            }

            let (marker, marker_len) = strip_line_marker(&rest);
            if marker.is_some() && marker_len > 0 {
                rest = rest[marker_len..].to_string();
            }
            let marker = match kind {
                LineKind::Ul => "- ".to_string(),
                LineKind::Task => "- [ ] ".to_string(),
                LineKind::Ol => {
                    counter += 1;
                    format!("{counter}. ")
                }
                LineKind::Heading(level) => format!("{} ", "#".repeat(level)),
                LineKind::Quote => "> ".to_string(),
            };
            new_lines.push(format!("{indent}{marker}{rest}"));
            let _ = i;
        }

        // Find byte offsets of the replaced range in the new content.
        let before: String = {
            let first_start = line_ranges[first_line].0;
            self.content[..first_start].to_string()
        };
        let after: String = {
            let last_end = line_ranges[last_line].1;
            self.content[last_end..].to_string()
        };
        let replacement = new_lines.join("\n");
        let new_content = format!("{before}{replacement}{after}");

        let new_first_start = before.len();
        let new_last_end = new_first_start + replacement.len();
        let empty_selection = range.start == range.end;
        let new_selection = if empty_selection {
            let line_end = new_lines
                .first()
                .map(|l| new_first_start + l.len())
                .unwrap_or(new_first_start);
            line_end..line_end
        } else {
            new_first_start..new_last_end
        };

        self.push_undo();
        self.content = new_content;
        self.selected_range = new_selection;
        self.selection_reversed = false;
        self.after_change(window, cx);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MarkerMatch {
    Heading,
    Ul,
    Ol,
    Task,
    Quote,
}

/// Detects a leading block marker (after optional whitespace) and returns
/// (kind, marker byte length including trailing space).
fn strip_line_marker(text: &str) -> (Option<MarkerMatch>, usize) {
    let trimmed = text.trim_start_matches([' ', '\t']);
    let indent = text.len() - trimmed.len();
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return (None, 0);
    }
    // Heading
    if bytes[0] == b'#' {
        let hashes = bytes.iter().take_while(|&&b| b == b'#').count();
        if hashes <= 6 && bytes.get(hashes) == Some(&b' ') {
            return (Some(MarkerMatch::Heading), indent + hashes + 1);
        }
    }
    // Quote
    if bytes[0] == b'>' {
        let len = if bytes.get(1) == Some(&b' ') { 2 } else { 1 };
        return (Some(MarkerMatch::Quote), indent + len);
    }
    // Task list
    if matches!(bytes[0], b'-' | b'*' | b'+') {
        if bytes.len() >= 6
            && bytes[1] == b' '
            && bytes[2] == b'['
            && matches!(bytes[3], b' ' | b'x' | b'X')
            && bytes[4] == b']'
            && bytes[5] == b' '
        {
            return (Some(MarkerMatch::Task), indent + 6);
        }
        if bytes.get(1) == Some(&b' ') {
            return (Some(MarkerMatch::Ul), indent + 2);
        }
    }
    // Ordered list
    if bytes[0].is_ascii_digit() {
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0
            && matches!(bytes.get(digits), Some(b'.') | Some(b')'))
            && bytes.get(digits + 1) == Some(&b' ')
        {
            return (Some(MarkerMatch::Ol), indent + digits + 2);
        }
    }
    (None, 0)
}

fn clamp_range(range: &Range<usize>, len: usize) -> Range<usize> {
    let start = range.start.min(len);
    let end = range.end.min(len);
    if start <= end {
        start..end
    } else {
        end..start
    }
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

impl Focusable for TextEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextEditor {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| self.range_to_utf16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone());
        self.insert_text_from_input(new_text, replacement, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.read_only {
            return;
        }
        let replacement = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = replacement.start.min(self.content.len());
        let end = replacement.end.min(self.content.len());
        let mut text = normalize_newlines(new_text);
        if !self.config.multiline {
            text = text.replace('\n', " ");
        }
        let inserted_start = start;
        let inserted_len = text.len();
        let sel = if let Some(sel_utf16) = new_selected_range_utf16 {
            let s = self.offset_from_utf16_in(&text, sel_utf16.start);
            let e = self.offset_from_utf16_in(&text, sel_utf16.end);
            inserted_start + s..inserted_start + e
        } else {
            inserted_start + inserted_len..inserted_start + inserted_len
        };
        self.push_undo();
        self.replace_range(start..end, &text, sel, window, cx);
        if !text.is_empty() {
            self.marked_range = Some(inserted_start..inserted_start + inserted_len);
            window.notify_text_input_changed(&self.focus_handle);
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        let start = layout.point_for_index(range.start, self.config.line_height);
        let end = layout.point_for_index(range.end, self.config.line_height);
        let line_h = self.config.line_height;
        let origin = element_bounds.origin;
        Some(Bounds::from_corners(
            point(origin.x + start.x, origin.y + start.y),
            point(
                origin.x + end.x,
                origin.y + end.y + line_h,
            ),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, element_bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let layout = self.last_layout.as_ref()?;
        let idx = layout.index_for_point(point, self.config.line_height);
        Some(self.offset_to_utf16(idx))
    }
}

impl TextEditor {
    fn offset_from_utf16_in(&self, text: &str, offset: usize) -> usize {
        let mut utf16_count = 0;
        for (byte_idx, ch) in text.char_indices() {
            if utf16_count >= offset {
                return byte_idx;
            }
            utf16_count += ch.len_utf16();
        }
        text.len()
    }
}

impl Render for TextEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window) && !self.config.read_only;
        if focused && self.blink_task.is_none() {
            self.reset_blink(cx);
        } else if !focused {
            self.blink_task = None;
            self.cursor_visible = true;
        }
        div()
            .key_context(if self.note_editor { "Editor NoteEditor" } else { "Editor" })
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .min_h(gpui::relative(1.))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_backward))
            .on_action(cx.listener(Self::delete_word_forward))
            .on_action(cx.listener(Self::delete_line_backward))
            .on_action(cx.listener(Self::delete_line_forward))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::insert_tab))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(EditorElement {
                editor: cx.entity(),
            })
    }
}

// ---- Custom element ----

struct EditorElement {
    editor: Entity<TextEditor>,
}

struct GutterNumber {
    y: Pixels,
    line: ShapedLine,
}

struct PrepaintState {
    lines: Vec<LayoutLine>,
    height: Pixels,
    content_len: usize,
    text_x: Pixels,
    horizontal_scroll: Pixels,
    wrap_width: Option<Pixels>,
    selection_quads: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
    gutter: Vec<GutterNumber>,
    placeholder: Option<ShapedLine>,
    line_height: Pixels,
    font_size: Pixels,
    focus_handle: FocusHandle,
}

fn make_font(family: SharedString, weight: FontWeight, style: FontStyle, mono: bool) -> Font {
    let mut font = gpui::font(if mono { "Menlo".into() } else { family });
    font.weight = weight;
    font.style = style;
    if mono {
        font.fallbacks = Some(gpui::FontFallbacks::from_fonts(vec![
            "SF Mono".into(),
            "Monaco".into(),
            "Courier New".into(),
        ]));
    }
    font
}

fn build_runs(
    line: &str,
    line_start: usize,
    spans: &[Span],
    config: &EditorConfig,
) -> Vec<TextRun> {
    let theme = &config.theme;
    let line_end = line_start + line.len();
    let base_font = make_font(
        config.font_family.clone(),
        config.font_weight,
        FontStyle::Normal,
        false,
    );
    let base_run = TextRun {
        len: 0,
        font: base_font.clone(),
        color: theme.text().into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };

    if line.is_empty() {
        return vec![TextRun { len: 0, ..base_run }];
    }

    let mut runs: Vec<TextRun> = Vec::new();
    let mut cursor = line_start;
    let mut line_spans: Vec<&Span> = spans
        .iter()
        .filter(|sp| sp.range.end > line_start && sp.range.start < line_end)
        .collect();
    line_spans.sort_by_key(|sp| (sp.range.start, sp.range.end));
    for span in line_spans {
        let s = span.range.start.max(line_start);
        let e = span.range.end.min(line_end);
        if s < cursor {
            continue;
        }
        if s > cursor {
            runs.push(TextRun {
                len: s - cursor,
                ..base_run.clone()
            });
        }
        let start = s.max(cursor);
        if e > start {
            let font = make_font(
                config.font_family.clone(),
                if span.bold || matches!(span.kind, SyntaxKind::Heading) {
                    FontWeight::BOLD
                } else {
                    config.font_weight
                },
                if span.italic || matches!(span.kind, SyntaxKind::Comment | SyntaxKind::Quote) {
                    FontStyle::Italic
                } else {
                    FontStyle::Normal
                },
                span.mono || matches!(span.kind, SyntaxKind::Code),
            );
            runs.push(TextRun {
                len: e - start,
                font,
                color: span.kind.color(theme).into(),
                background_color: matches!(span.kind, SyntaxKind::Highlight)
                    .then(|| theme.highlight_background().into()),
                underline: None,
                strikethrough: None,
            });
            cursor = e;
        }
    }
    if cursor < line_end {
        runs.push(TextRun {
            len: line_end - cursor,
            ..base_run
        });
    }
    runs
}

/// Overlay a search background without replacing the font or syntax colors.
pub(crate) fn highlight_search_runs(
    runs: Vec<TextRun>,
    ranges: &[(usize, usize)],
    offset: usize,
    background: gpui::Rgba,
) -> Vec<TextRun> {
    if ranges.is_empty() {
        return runs;
    }

    let mut result = Vec::new();
    let mut cursor = offset;
    let first_range = ranges.partition_point(|&(_, end)| end <= offset);
    let mut matches = ranges[first_range..].iter().peekable();

    for run in runs {
        let end = cursor + run.len;
        while cursor < end {
            while matches.peek().is_some_and(|&&(_, stop)| stop <= cursor) {
                matches.next();
            }
            let (next, highlighted) = match matches.peek() {
                Some(&&(start, stop)) if start <= cursor => (end.min(stop), true),
                Some(&&(start, _)) => (end.min(start), false),
                None => (end, false),
            };
            result.push(TextRun {
                len: next - cursor,
                background_color: if highlighted { Some(background.into()) } else { run.background_color },
                ..run.clone()
            });
            cursor = next;
        }
    }
    result
}

fn line_pos_for_local(line: &LayoutLine, local: usize, line_height: Pixels) -> Point<Pixels> {
    let clamped = local.min(line.text_len);
    line.wrapped
        .position_for_index(clamped, line_height)
        .unwrap_or(point(px(0.), px(0.)))
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let editor = self.editor.read(cx);
        let line_count = editor.content.split('\n').count().max(1);
        let height = editor
            .cached_height
            .unwrap_or(editor.config.line_height * line_count as f32);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = height.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let editor = self.editor.read(cx);
        let config = &editor.config;
        let theme = &config.theme;
        let content = editor.content.clone();
        let line_height = config.line_height;
        let font_size = config.font_size;
        let selected_range = editor.selected_range.clone();
        let cursor_offset = editor.cursor_offset();
        let focused = editor.focus_handle.is_focused(window);

        let gutter_width = if config.show_line_numbers { px(46.) } else { px(0.) };
        let mut text_x = if config.show_line_numbers {
            gutter_width + px(8.)
        } else {
            px(0.)
        };
        let wrap_width = if config.line_wrapping {
            Some((bounds.size.width - text_x - px(16.)).max(px(40.)))
        } else {
            None
        };

        let spans = highlight_markdown(&content);
        let mut lines: Vec<LayoutLine> = Vec::new();
        let mut y = px(0.);
        let mut offset = 0usize;
        let mut active_line_index = 0usize;
        let mut have_active = false;

        for line_text in content.split('\n') {
            let line_start = offset;
            let runs = highlight_search_runs(
                build_runs(line_text, line_start, &spans, config),
                &editor.search_ranges,
                line_start,
                theme.highlight_background(),
            );
            let shared: SharedString = line_text.to_string().into();
            let mut shaped = window
                .text_system()
                .shape_text(shared.clone(), font_size, &runs, wrap_width, None)
                .ok()
                .and_then(|mut v| {
                    if v.is_empty() {
                        None
                    } else {
                        Some(v.remove(0))
                    }
                });
            if shaped.is_none() {
                let fallback = TextRun {
                    len: shared.len(),
                    font: make_font(
                        config.font_family.clone(),
                        config.font_weight,
                        FontStyle::Normal,
                        false,
                    ),
                    color: theme.text().into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let runs = if shared.is_empty() {
                    vec![]
                } else {
                    vec![fallback]
                };
                shaped = window
                    .text_system()
                    .shape_text(shared.clone(), font_size, &runs, wrap_width, None)
                    .ok()
                    .and_then(|mut v| {
                        if v.is_empty() {
                            None
                        } else {
                            Some(v.remove(0))
                        }
                    });
            }
            let wrapped = shaped.expect("text shaping requires valid runs");
            let rows = wrapped.wrap_boundaries().len() + 1;
            let height = line_height * rows as f32;
            if !have_active
                && cursor_offset >= line_start
                && cursor_offset <= line_start + line_text.len()
            {
                active_line_index = lines.len();
                have_active = true;
            }
            lines.push(LayoutLine {
                start: line_start,
                text_len: line_text.len(),
                y,
                height,
                wrapped,
            });
            y += height;
            offset = line_start + line_text.len() + 1;
        }
        let total_height = y;
        let content_len = content.len();

        // Keep the caret visible in single-line editors while their parent clips
        // long text to the available field width.
        let mut horizontal_scroll = editor.horizontal_scroll;
        if !config.multiline && !config.line_wrapping {
            let caret_x = point_for_index_in(&lines, content_len, px(0.), cursor_offset, line_height).x;
            let visible_width = (bounds.size.width - px(4.)).max(px(1.));
            if caret_x - horizontal_scroll > visible_width {
                horizontal_scroll = caret_x - visible_width;
            } else if caret_x < horizontal_scroll {
                horizontal_scroll = caret_x;
            }
            text_x -= horizontal_scroll;
        }

        let mut selection_quads: Vec<PaintQuad> = Vec::new();

        // Selection quads.
        if !selected_range.is_empty() {
            let sel_color = theme.editor_selection;
            for line in &lines {
                let line_end = line.start + line.text_len;
                if selected_range.end <= line.start || selected_range.start > line_end {
                    continue;
                }
                let s_local = selected_range.start.saturating_sub(line.start);
                let e_local = (selected_range.end.min(line_end)).saturating_sub(line.start);
                let extends_past_line = selected_range.end > line_end;
                let a = line_pos_for_local(line, s_local, line_height);
                let b = line_pos_for_local(line, e_local, line_height);
                let row_width = wrap_width.unwrap_or_else(|| line.wrapped.width());
                let origin_x = bounds.left() + text_x;
                let origin_y = bounds.top() + line.y;
                if a.y == b.y {
                    let start_x = a.x.max(px(0.));
                    let end_x = if extends_past_line {
                        row_width.max(b.x + px(6.))
                    } else {
                        b.x
                    };
                    if end_x > start_x {
                        selection_quads.push(fill(
                            Bounds::new(
                                point(origin_x + start_x, origin_y + a.y),
                                size(end_x - start_x, line_height),
                            ),
                            sel_color,
                        ));
                    }
                } else {
                    selection_quads.push(fill(
                        Bounds::new(
                            point(origin_x + a.x, origin_y + a.y),
                            size((row_width - a.x).max(px(0.)), line_height),
                        ),
                        sel_color,
                    ));
                    let mid_start = a.y + line_height;
                    if b.y > mid_start {
                        selection_quads.push(fill(
                            Bounds::new(
                                point(origin_x, origin_y + mid_start),
                                size(row_width, b.y - mid_start),
                            ),
                            sel_color,
                        ));
                    }
                    if b.x > px(0.) {
                        selection_quads.push(fill(
                            Bounds::new(
                                point(origin_x, origin_y + b.y),
                                size(b.x, line_height),
                            ),
                            sel_color,
                        ));
                    }
                }
            }
        }

        // Cursor.
        let cursor = if focused && !config.read_only && editor.cursor_visible {
            let p = point_for_index_in(&lines, content_len, text_x, cursor_offset, line_height);
            Some(fill(
                Bounds::new(
                    point(bounds.left() + p.x, bounds.top() + p.y + px(3.)),
                    size(px(1.5), line_height - px(6.)),
                ),
                theme.editor_caret,
            ))
        } else {
            None
        };

        // Gutter numbers.
        let mut gutter = Vec::new();
        if config.show_line_numbers {
            let num_size = px(12.);
            let small_h = px(16.);
            let active_color = theme.text_2();
            let normal_color = theme.editor_gutter;
            let font = make_font(
                config.font_family.clone(),
                FontWeight::NORMAL,
                FontStyle::Normal,
                false,
            );
            for (i, line) in lines.iter().enumerate() {
                let text: SharedString = format!("{}", i + 1).into();
                let color = if i == active_line_index {
                    active_color
                } else {
                    normal_color
                };
                let run = TextRun {
                    len: text.len(),
                    font: font.clone(),
                    color: color.into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(text.clone(), num_size, &[run], None);
                gutter.push(GutterNumber {
                    y: line.y + (line_height - small_h) / 2.,
                    line: shaped,
                });
            }
        }

        // Placeholder.
        let placeholder = if content.is_empty() && !config.placeholder.is_empty() {
            let font = make_font(
                config.font_family.clone(),
                config.font_weight,
                FontStyle::Normal,
                false,
            );
            let run = TextRun {
                len: config.placeholder.len(),
                font,
                color: theme.text_4().into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            Some(window.text_system().shape_line(
                config.placeholder.clone(),
                font_size,
                &[run],
                None,
            ))
        } else {
            None
        };

        let focus_handle = editor.focus_handle.clone();

        PrepaintState {
            lines,
            height: total_height,
            content_len,
            text_x,
            horizontal_scroll,
            wrap_width,
            selection_quads,
            cursor,
            gutter,
            placeholder,
            line_height,
            font_size,
            focus_handle,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = prepaint.focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for quad in prepaint.selection_quads.drain(..) {
                window.paint_quad(quad);
            }

            let origin_x = bounds.left() + prepaint.text_x;
            let origin_y = bounds.top();
            for line in &prepaint.lines {
                let _ = line.wrapped.paint(
                    point(origin_x, origin_y + line.y),
                    prepaint.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }

            if let Some(placeholder) = prepaint.placeholder.take() {
                let _ = placeholder.paint(
                    point(origin_x, origin_y),
                    prepaint.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }

            for num in &prepaint.gutter {
                let x = bounds.left() + prepaint.text_x - px(18.) - num.line.width();
                let _ = num.line.paint(
                    point(x, origin_y + num.y),
                    px(16.),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }

            if let Some(cursor) = prepaint.cursor.take()
                && focus_handle.is_focused(window)
            {
                window.paint_quad(cursor);
            }
        });

        // Persist layout height and snapshot for the next frame.
        let height = prepaint.height;
        let lines = std::mem::take(&mut prepaint.lines);
        let content_len = prepaint.content_len;
        let text_x = prepaint.text_x;
        let wrap_width = prepaint.wrap_width;
        let entity_id = self.editor.entity_id();
        let mut needs_relayout = false;
        self.editor.update(cx, |ed, _cx| {
            ed.last_bounds = Some(bounds);
            ed.horizontal_scroll = prepaint.horizontal_scroll;
            if ed.cached_height != Some(height) {
                ed.cached_height = Some(height);
                needs_relayout = true;
            }
            ed.last_layout = Some(LayoutSnapshot {
                lines,
                content_len,
                text_x,
                wrap_width,
                bounds,
            });
        });
        if needs_relayout {
            cx.defer(move |cx| cx.notify(entity_id));
        }
    }
}

// Silence unused warnings for helper that is useful in tests.
#[allow(dead_code)]
fn _unused_weight() -> FontWeight {
    FontWeight::NORMAL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_markers() {
        assert_eq!(strip_line_marker("- item"), (Some(MarkerMatch::Ul), 2));
        assert_eq!(strip_line_marker("  - [ ] task"), (Some(MarkerMatch::Task), 8));
        assert_eq!(strip_line_marker("12. ordered"), (Some(MarkerMatch::Ol), 4));
        assert_eq!(strip_line_marker("### Heading"), (Some(MarkerMatch::Heading), 4));
        assert_eq!(strip_line_marker("> quote"), (Some(MarkerMatch::Quote), 2));
        assert_eq!(strip_line_marker("plain"), (None, 0));
    }
}

#[cfg(test)]
mod mouse_selection_tests {
    use super::word_range_at;

    #[test]
    fn selects_unicode_words_and_handles_end_of_word() {
        assert_eq!(&"hello world"[word_range_at("hello world", 3)], "hello");
        assert_eq!(&"hello world"[word_range_at("hello world", 5)], "hello");
        assert_eq!(&"café noir"[word_range_at("café noir", 4)], "café");
    }
}
