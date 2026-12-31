#![allow(dead_code)]

mod data;
mod editor;
mod highlight;
mod persist;
mod preview;
mod theme;

use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Div, Entity, FocusHandle, FontWeight,
    KeyBinding, KeyDownEvent, Render, Rgba, SharedString, Stateful, Subscription, Window,
    WindowBounds, WindowOptions, actions, anchored, deferred, div, point, prelude::*, px, relative,
    rgb, rgba, size,
};
use gpui_icons::{LucideAssetSource, LucideIcon, lucide};
use gpui_platform::application;

use data::{Note, PersistedData};
use editor::{EditorConfig, FormatKind, TextEditor};
use highlight::Span as HighlightSpan;
use preview::{Block, Inline};
use theme::Theme;

actions!(
    inkwell,
    [
        TogglePalette,
        DismissPalette,
        NewNote,
        ToggleDistractionFree
    ]
);

// Window/app background (not part of the theme token set).
fn bg_app() -> Rgba {
    rgb(0x1b1d26)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn icon_16(icon: LucideIcon, theme: &Theme) -> impl gpui::IntoElement {
    lucide(icon).size(px(16.)).text_color(theme.text_2())
}

fn nb_icon(nb: &data::Notebook) -> LucideIcon {
    match nb.icon.as_str() {
        "rocket" => LucideIcon::Rocket,
        "sparkles" => LucideIcon::Sparkles,
        "file-text" => LucideIcon::FileText,
        "folder-kanban" => LucideIcon::FolderKanban,
        "pen-tool" => LucideIcon::PenTool,
        "notebook-pen" => LucideIcon::NotebookPen,
        _ => LucideIcon::Inbox,
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "active" => "Active",
        "onHold" => "On Hold",
        "completed" => "Completed",
        "dropped" => "Dropped",
        _ => "No status",
    }
}

fn status_color(theme: &Theme, status: &str) -> Rgba {
    match status {
        "active" => theme.status.active,
        "onHold" => theme.status.on_hold,
        "completed" => theme.status.completed,
        "dropped" => theme.status.dropped,
        _ => theme.text_3(),
    }
}

const STATUS_ORDER: [&str; 4] = ["active", "onHold", "completed", "dropped"];

fn parse_hex_color(hex: &str) -> Option<Rgba> {
    let s = hex.trim().trim_start_matches('#');
    let (r, g, b) = match s.len() {
        6 => (
            u8::from_str_radix(&s[0..2], 16).ok()?,
            u8::from_str_radix(&s[2..4], 16).ok()?,
            u8::from_str_radix(&s[4..6], 16).ok()?,
        ),
        3 => {
            let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
            (r, g, b)
        }
        _ => return None,
    };
    Some(rgba((r as u32) << 24 | (g as u32) << 16 | (b as u32) << 8 | 0xFF))
}

fn notebook_path(data: &PersistedData, book_id: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current = Some(book_id.to_string());
    let mut guard = 0;
    while let Some(id) = current {
        if guard > 16 {
            break;
        }
        guard += 1;
        let Some(nb) = data.notebooks.iter().find(|n| n.id == id) else {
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

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn format_list_date(ts: i64) -> String {
    let now = now_ms();
    let diff = (now - ts).max(0);
    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    if diff < MINUTE {
        return "just now".into();
    }
    if diff < HOUR {
        return format!("{} min", diff / MINUTE);
    }
    if diff < DAY {
        let h = diff / HOUR;
        return format!("{h} hour{}", if h == 1 { "" } else { "s" });
    }
    if diff < 2 * DAY {
        return "yesterday".into();
    }
    if diff < 7 * DAY {
        return format!("{} days", diff / DAY);
    }
    let (y, m, d) = civil_from_days(ts.div_euclid(86_400_000));
    let (ny, _, _) = civil_from_days(now.div_euclid(86_400_000));
    if y == ny {
        format!("{} {}", MONTHS[(m as usize - 1).min(11)], d)
    } else {
        format!("{} {}, {}", MONTHS[(m as usize - 1).min(11)], d, y)
    }
}

fn format_datetime(ts: i64) -> String {
    let secs = ts.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let h = rem / 3600;
    let min = (rem % 3600) / 60;
    format!(
        "{} {}, {} {:02}:{:02}",
        MONTHS[(m as usize - 1).min(11)],
        d,
        y,
        h,
        min
    )
}

/// The current view (what the note list shows).
#[derive(Debug, Clone, PartialEq)]
enum View {
    All,
    Pinned,
    Templates,
    Trash,
    Notebook(String),
    Tag(String),
    Note(String),
}

impl View {
    fn title(&self, data: &PersistedData) -> String {
        match self {
            View::All => "All Notes".into(),
            View::Pinned => "Pinned".into(),
            View::Templates => "Templates".into(),
            View::Trash => "Trash".into(),
            View::Notebook(id) => data
                .notebooks
                .iter()
                .find(|n| n.id == *id)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| "Notebook".into()),
            View::Tag(id) => data
                .tags
                .iter()
                .find(|t| t.id == *id)
                .map(|t| format!("#{}", t.name))
                .unwrap_or_else(|| "Tag".into()),
            View::Note(id) => data
                .notes
                .iter()
                .find(|n| n.id == *id)
                .map(|n| n.title.clone())
                .unwrap_or_else(|| "Note".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorMode {
    Edit,
    Split,
    Preview,
}

impl EditorMode {
    fn as_str(self) -> &'static str {
        match self {
            EditorMode::Edit => "edit",
            EditorMode::Split => "split",
            EditorMode::Preview => "preview",
        }
    }
    fn from_str(s: &str) -> Self {
        match s {
            "split" => EditorMode::Split,
            "preview" => EditorMode::Preview,
            _ => EditorMode::Edit,
        }
    }
}

/// A Telescope result.
#[derive(Debug, Clone)]
struct PaletteItem {
    label: String,
    hint: String,
    icon: LucideIcon,
    view: View,
}

/// Case-insensitive subsequence match (fuzzy).
fn fuzzy_match(query: &str, text: &str) -> bool {
    let mut q = query.chars().flat_map(|c| c.to_lowercase());
    let mut next = q.next();
    if next.is_none() {
        return true;
    }
    for ch in text.chars().flat_map(|c| c.to_lowercase()) {
        if Some(ch) == next {
            next = q.next();
            if next.is_none() {
                return true;
            }
        }
    }
    false
}

fn all_palette_items(data: &PersistedData) -> Vec<PaletteItem> {
    let mut items = Vec::new();
    items.push(PaletteItem {
        label: "All Notes".into(),
        hint: "view".into(),
        icon: LucideIcon::Inbox,
        view: View::All,
    });
    items.push(PaletteItem {
        label: "Pinned".into(),
        hint: "view".into(),
        icon: LucideIcon::Star,
        view: View::Pinned,
    });
    items.push(PaletteItem {
        label: "Templates".into(),
        hint: "view".into(),
        icon: LucideIcon::LayoutTemplate,
        view: View::Templates,
    });
    items.push(PaletteItem {
        label: "Trash".into(),
        hint: "view".into(),
        icon: LucideIcon::Trash,
        view: View::Trash,
    });
    for nb in &data.notebooks {
        items.push(PaletteItem {
            label: nb.name.clone(),
            hint: "notebook".into(),
            icon: nb_icon(nb),
            view: View::Notebook(nb.id.clone()),
        });
    }
    for tag in &data.tags {
        items.push(PaletteItem {
            label: format!("#{}", tag.name),
            hint: "tag".into(),
            icon: LucideIcon::Tag,
            view: View::Tag(tag.id.clone()),
        });
    }
    for note in &data.notes {
        if note.deletedAt.is_none() && !note.isTemplate {
            items.push(PaletteItem {
                label: note.title.clone(),
                hint: "note".into(),
                icon: LucideIcon::FileText,
                view: View::Note(note.id.clone()),
            });
        }
    }
    items
}

fn filtered_items(data: &PersistedData, query: &str) -> Vec<PaletteItem> {
    all_palette_items(data)
        .into_iter()
        .filter(|it| fuzzy_match(query, &it.label))
        .collect()
}

/// Flatten notebooks with their depth (root = 0, children = parent+1).
fn notebook_depths(data: &PersistedData) -> std::collections::HashMap<String, usize> {
    let mut depths = std::collections::HashMap::new();
    for nb in &data.notebooks {
        let depth = match &nb.parentId {
            Some(pid) => depths.get(pid).copied().unwrap_or(0) + 1,
            None => 0,
        };
        depths.insert(nb.id.clone(), depth);
    }
    depths
}

fn parse_preview_body(data: &PersistedData, body: &str) -> Vec<Block> {
    let resolve = |title: &str| -> Option<(String, String)> {
        let lower = title.trim().to_lowercase();
        data.notes
            .iter()
            .find(|n| {
                n.deletedAt.is_none()
                    && !n.isTemplate
                    && n.title.trim().to_lowercase() == lower
                    && !n.title.trim().is_empty()
            })
            .map(|n| (n.id.clone(), n.title.clone()))
    };
    preview::parse_markdown(body, &resolve)
}

fn code_line_element(
    line: &str,
    line_start: usize,
    spans: &[HighlightSpan],
    theme: &Theme,
) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_start()
        .whitespace_nowrap()
        .h(px(21.))
        .font_family("Menlo")
        .text_size(px(12.75))
        .text_color(theme.text());
    if line.is_empty() {
        return row;
    }
    let line_end = line_start + line.len();
    let mut pieces: Vec<(String, Rgba)> = Vec::new();
    let mut cursor = line_start;
    for sp in spans {
        if sp.range.end <= line_start || sp.range.start >= line_end {
            continue;
        }
        let s = sp.range.start.max(line_start);
        let e = sp.range.end.min(line_end);
        if s < cursor {
            continue;
        }
        if s > cursor {
            pieces.push((
                line[cursor - line_start..s - line_start].to_string(),
                theme.text(),
            ));
        }
        if e > s {
            pieces.push((
                line[s - line_start..e - line_start].to_string(),
                sp.kind.color(theme),
            ));
        }
        cursor = cursor.max(e);
    }
    if cursor < line_end {
        pieces.push((
            line[cursor - line_start..].to_string(),
            theme.text(),
        ));
    }
    for (text, color) in pieces {
        row = row.child(div().text_color(color).child(text));
    }
    row
}

struct InkwellShell {
    data: PersistedData,
    view: View,
    selected_note_id: Option<String>,
    editor_mode: EditorMode,
    distraction_free: bool,
    title_editor: Entity<TextEditor>,
    body_editor: Entity<TextEditor>,
    preview_cache: Option<(String, Vec<Block>)>,
    note_menu_open: bool,
    confirm_delete: Option<String>,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    palette_focus: FocusHandle,
    root_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl InkwellShell {
    fn new(data: PersistedData, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus = cx.focus_handle();
        let palette_focus = cx.focus_handle();
        let theme = theme::find(&data.settings.themeId)
            .or_else(|| theme::find("midnight"))
            .unwrap();
        let selected_note_id = data
            .notes
            .iter()
            .find(|n| n.id == data.settings.lastNoteId && !n.isTemplate)
            .map(|n| n.id.clone());
        let (title, body, read_only) = selected_note_id
            .as_ref()
            .and_then(|id| data.notes.iter().find(|n| &n.id == id))
            .map(|n| (n.title.clone(), n.body.clone(), n.deletedAt.is_some()))
            .unwrap_or((String::new(), String::new(), false));
        let editor_mode = EditorMode::from_str(&data.settings.editorMode);

        let mut body_config = EditorConfig::body(theme.clone(), &data.settings);
        body_config.read_only = read_only;
        let body_editor = cx.new(|cx| TextEditor::new(body_config, body, cx));
        let body_focus = body_editor.read(cx).focus_handle_ref().clone();

        let mut title_config = EditorConfig::title(theme, Some(body_focus.clone()));
        title_config.read_only = read_only;
        let title_editor = cx.new(|cx| TextEditor::new(title_config, title, cx));

        let title_sub = cx.observe(&title_editor, |this, editor, cx| {
            this.on_title_changed(editor, cx);
        });
        let body_sub = cx.observe(&body_editor, |this, editor, cx| {
            this.on_body_changed(editor, cx);
        });

        if selected_note_id.is_some() && !read_only {
            window.focus(&body_focus, cx);
        }

        Self {
            data,
            view: View::All,
            selected_note_id,
            editor_mode,
            distraction_free: false,
            title_editor,
            body_editor,
            preview_cache: None,
            note_menu_open: false,
            confirm_delete: None,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_focus,
            root_focus,
            _subscriptions: vec![title_sub, body_sub],
        }
    }

    fn current_theme(&self) -> Theme {
        theme::find(&self.data.settings.themeId)
            .unwrap_or_else(|| theme::find("midnight").unwrap())
    }

    fn persist(&self) {
        crate::persist::save(&self.data);
    }

    fn selected_note(&self) -> Option<&Note> {
        let id = self.selected_note_id.as_ref()?;
        self.data
            .notes
            .iter()
            .find(|n| n.id == *id && !n.isTemplate)
    }

    fn selected_note_mut(&mut self) -> Option<&mut Note> {
        let id = self.selected_note_id.clone()?;
        self.data
            .notes
            .iter_mut()
            .find(|n| n.id == id && !n.isTemplate)
    }

    // ---- editor sync ----

    fn on_title_changed(&mut self, editor: Entity<TextEditor>, cx: &mut Context<Self>) {
        let content = editor.read(cx).content().to_string();
        let mut changed = false;
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
            && note.title != content
        {
            note.title = content;
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
        }
        cx.notify();
    }

    fn on_body_changed(&mut self, editor: Entity<TextEditor>, cx: &mut Context<Self>) {
        let content = editor.read(cx).content().to_string();
        let mut changed = false;
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
            && note.body != content
        {
            note.body = content;
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.preview_cache = None;
            self.persist();
        }
        cx.notify();
    }

    fn refresh_editor_configs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = self.current_theme();
        let read_only = self
            .selected_note()
            .map(|n| n.deletedAt.is_some())
            .unwrap_or(false);
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let mut body_config = EditorConfig::body(theme.clone(), &self.data.settings);
        body_config.read_only = read_only;
        self.body_editor.update(cx, |ed, cx| {
            ed.set_config(body_config, cx);
        });
        let mut title_config = EditorConfig::title(theme, Some(body_focus));
        title_config.read_only = read_only;
        self.title_editor.update(cx, |ed, cx| {
            ed.set_config(title_config, cx);
        });
        let _ = window;
    }

    fn select_note(
        &mut self,
        id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_note_id = id.clone();
        self.note_menu_open = false;
        let theme = self.current_theme();
        let (title, body, read_only) = match id
            .as_ref()
            .and_then(|nid| self.data.notes.iter().find(|n| &n.id == nid))
        {
            Some(note) if !note.isTemplate => (
                note.title.clone(),
                note.body.clone(),
                note.deletedAt.is_some(),
            ),
            _ => (String::new(), String::new(), true),
        };
        if let Some(nid) = &id
            && self.data.notes.iter().any(|n| &n.id == nid && !n.isTemplate)
        {
            self.data.settings.lastNoteId = nid.clone();
        }
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let mut body_config = EditorConfig::body(theme.clone(), &self.data.settings);
        body_config.read_only = read_only;
        self.body_editor.update(cx, |ed, cx| {
            ed.set_config(body_config, cx);
            ed.set_content(&body, window, cx);
        });
        let mut title_config = EditorConfig::title(theme, Some(body_focus.clone()));
        title_config.read_only = read_only;
        self.title_editor.update(cx, |ed, cx| {
            ed.set_config(title_config, cx);
            ed.set_content(&title, window, cx);
        });
        self.preview_cache = None;
        self.persist();
        if id.is_some() && !read_only {
            window.focus(&body_focus, cx);
        }
        cx.notify();
    }

    fn open_note(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.data.notes.iter().find(|n| n.id == id).cloned() else {
            return;
        };
        if note.isTemplate {
            self.view = View::Templates;
        } else if note.deletedAt.is_some() {
            if !matches!(self.view, View::Trash) {
                self.view = View::Trash;
            }
        } else if matches!(self.view, View::Templates | View::Trash) {
            self.view = View::Notebook(note.bookId.clone());
        }
        self.select_note(Some(id.to_string()), window, cx);
    }

    fn open_note_link(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_note(id, window, cx);
    }

    fn reconcile_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let valid = self.selected_note().is_some();
        if !valid {
            let next = self.visible_notes().first().map(|n| n.id.clone());
            self.select_note(next, window, cx);
        }
    }

    // ---- note actions ----

    fn create_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let last_book = self.data.settings.lastBookId.clone();
        let book_id = if self.data.notebooks.iter().any(|b| b.id == last_book) {
            last_book
        } else {
            self.data
                .notebooks
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_default()
        };
        let note = Note {
            id: id.clone(),
            title: String::new(),
            body: String::new(),
            bookId: book_id,
            tags: Vec::new(),
            status: self.data.settings.defaultStatus.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.data.settings.lastBookId = self.data.notes.last().unwrap().bookId.clone();
        if matches!(self.view, View::Templates | View::Trash) {
            self.view = View::All;
        }
        self.select_note(Some(id), window, cx);
        let title_focus = self.title_editor.read(cx).focus_handle_ref().clone();
        window.focus(&title_focus, cx);
        cx.notify();
    }

    fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
        {
            note.pinned = !note.pinned;
            note.updatedAt = now_ms();
            self.persist();
            cx.notify();
        }
    }

    fn duplicate_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self.selected_note().cloned() else {
            return;
        };
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let title = if src.title.trim().is_empty() {
            String::new()
        } else {
            format!("{} copy", src.title.trim())
        };
        let copy = Note {
            id: id.clone(),
            title,
            body: src.body.clone(),
            bookId: src.bookId.clone(),
            tags: src.tags.clone(),
            status: src.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        let pos = self
            .data
            .notes
            .iter()
            .position(|n| n.id == src.id)
            .map(|i| i + 1)
            .unwrap_or(0);
        self.data.notes.insert(pos.min(self.data.notes.len()), copy);
        self.select_note(Some(id), window, cx);
    }

    fn trash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_note_id.clone() else {
            return;
        };
        let visible_before: Vec<String> = self.visible_notes().iter().map(|n| n.id.clone()).collect();
        let Some(note) = self
            .data
            .notes
            .iter_mut()
            .find(|n| n.id == id && !n.isTemplate && n.deletedAt.is_none())
        else {
            return;
        };
        let ts = now_ms();
        note.deletedAt = Some(ts);
        note.trashedFromBookId = Some(note.bookId.clone());
        note.pinned = false;
        note.updatedAt = ts;
        self.persist();
        let candidates: Vec<String> = visible_before.into_iter().filter(|x| *x != id).collect();
        let next = if matches!(self.view, View::Trash) {
            self.selected_note_id.clone()
        } else if candidates.is_empty() {
            None
        } else {
            let idx = candidates.iter().position(|x| *x == id).unwrap_or(0);
            Some(candidates[idx.min(candidates.len() - 1)].clone())
        };
        self.select_note(next, window, cx);
    }

    fn restore_note(&mut self, id: &str, book_id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let valid_books: Vec<String> = self.data.notebooks.iter().map(|b| b.id.clone()).collect();
        let Some(note) = self.data.notes.iter_mut().find(|n| n.id == id) else {
            return;
        };
        if note.deletedAt.is_none() {
            return;
        }
        let fallback = note
            .trashedFromBookId
            .clone()
            .filter(|b| valid_books.contains(b))
            .or_else(|| valid_books.contains(&note.bookId).then(|| note.bookId.clone()))
            .or_else(|| valid_books.first().cloned());
        note.deletedAt = None;
        note.trashedFromBookId = None;
        if let Some(book) = book_id.filter(|b| valid_books.contains(b)).or(fallback) {
            note.bookId = book;
        }
        note.updatedAt = now_ms();
        if self.selected_note_id.as_deref() == Some(id) {
            let id_owned = id.to_string();
            self.select_note(Some(id_owned), window, cx);
        } else {
            self.persist();
            cx.notify();
        }
    }

    fn delete_forever(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.data.notes.retain(|n| n.id != id);
        self.confirm_delete = None;
        self.persist();
        if self.selected_note_id.as_deref() == Some(id) {
            self.selected_note_id = None;
            let next = self.visible_notes().first().map(|n| n.id.clone());
            self.select_note(next, window, cx);
        }
        cx.notify();
    }

    fn toggle_task(&mut self, task_index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.selected_note() else {
            return;
        };
        if note.deletedAt.is_some() {
            return;
        }
        let Some(new_body) = preview::toggle_task_at(&note.body, task_index) else {
            return;
        };
        let id = note.id.clone();
        if let Some(n) = self.data.notes.iter_mut().find(|n| n.id == id) {
            n.body = new_body.clone();
            n.updatedAt = now_ms();
        }
        self.body_editor.update(cx, |ed, cx| {
            ed.set_content(&new_body, window, cx);
        });
        self.preview_cache = None;
        self.persist();
        cx.notify();
    }

    fn remove_tag_from_note(&mut self, tag_id: &str, cx: &mut Context<Self>) {
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
        {
            note.tags.retain(|t| t != tag_id);
            note.updatedAt = now_ms();
            self.persist();
            cx.notify();
        }
    }

    fn set_status(&mut self, status: &str, cx: &mut Context<Self>) {
        if let Some(note) = self.selected_note_mut()
            && note.deletedAt.is_none()
        {
            note.status = status.to_string();
            note.updatedAt = now_ms();
            self.persist();
            cx.notify();
        }
    }

    fn cycle_status(&mut self, cx: &mut Context<Self>) {
        let current = self
            .selected_note()
            .map(|n| n.status.clone())
            .unwrap_or_else(|| "none".into());
        let next = match current.as_str() {
            "active" => "onHold",
            "onHold" => "completed",
            "completed" => "dropped",
            "dropped" => "none",
            _ => "active",
        };
        self.set_status(next, cx);
    }

    fn set_editor_mode(&mut self, mode: EditorMode, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_mode = mode;
        self.data.settings.editorMode = mode.as_str().to_string();
        self.persist();
        if mode != EditorMode::Preview {
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    fn toggle_editor_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if self.editor_mode == EditorMode::Preview {
            EditorMode::Edit
        } else {
            EditorMode::Preview
        };
        self.set_editor_mode(next, window, cx);
    }

    fn toggle_split_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if self.editor_mode == EditorMode::Split {
            EditorMode::Edit
        } else {
            EditorMode::Split
        };
        self.set_editor_mode(next, window, cx);
    }

    fn toggle_distraction_free(&mut self, _: &ToggleDistractionFree, window: &mut Window, cx: &mut Context<Self>) {
        self.distraction_free = !self.distraction_free;
        if self.distraction_free {
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    // ---- views & palette ----

    fn visible_notes(&self) -> Vec<&Note> {
        let mut notes: Vec<&Note> = match &self.view {
            View::All => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
                .collect(),
            View::Pinned => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate && n.pinned)
                .collect(),
            View::Templates => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && n.isTemplate)
                .collect(),
            View::Trash => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_some())
                .collect(),
            View::Notebook(id) => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate && n.bookId == *id)
                .collect(),
            View::Tag(id) => self
                .data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate && n.tags.contains(id))
                .collect(),
            View::Note(id) => self.data.notes.iter().filter(|n| n.id == *id).collect(),
        };
        notes.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updatedAt.cmp(&a.updatedAt)));
        notes
    }

    fn toggle_palette(&mut self, _: &TogglePalette, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette_open {
            self.close_palette(window, cx);
        } else {
            self.palette_open = true;
            self.palette_query.clear();
            self.palette_selected = 0;
            self.note_menu_open = false;
            window.focus(&self.palette_focus, cx);
            cx.notify();
        }
    }

    fn dismiss_palette(&mut self, _: &DismissPalette, window: &mut Window, cx: &mut Context<Self>) {
        let mut changed = false;
        if self.palette_open {
            self.close_palette(window, cx);
            changed = true;
        }
        if self.confirm_delete.is_some() {
            self.confirm_delete = None;
            changed = true;
            cx.notify();
        }
        if self.note_menu_open {
            self.note_menu_open = false;
            changed = true;
            cx.notify();
        }
        let _ = changed;
    }

    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.palette_query.clear();
        self.palette_selected = 0;
        window.focus(&self.root_focus, cx);
        cx.notify();
    }

    fn activate_item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let items = filtered_items(&self.data, &self.palette_query);
        if let Some(item) = items.get(index) {
            let view = item.view.clone();
            self.close_palette(window, cx);
            match view {
                View::Note(id) => {
                    self.view = View::All;
                    self.select_note(Some(id), window, cx);
                }
                other => {
                    self.view = other;
                    self.persist();
                    cx.notify();
                }
            }
        }
    }

    fn set_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        self.view = view;
        self.note_menu_open = false;
        let _ = window;
        cx.notify();
    }

    fn palette_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => {
                self.close_palette(window, cx);
            }
            "enter" => {
                self.activate_item(self.palette_selected, window, cx);
            }
            "up" => {
                if self.palette_selected > 0 {
                    self.palette_selected -= 1;
                }
                cx.notify();
            }
            "down" => {
                let n = filtered_items(&self.data, &self.palette_query).len();
                if self.palette_selected + 1 < n {
                    self.palette_selected += 1;
                }
                cx.notify();
            }
            "backspace" => {
                self.palette_query.pop();
                self.palette_selected = 0;
                cx.notify();
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.palette_query.push_str(text);
                    self.palette_selected = 0;
                    cx.notify();
                }
            }
        }
    }

    // ---- sidebar / list ----

    fn nav_row(
        &self,
        label: &str,
        icon: LucideIcon,
        view: View,
        active: bool,
        count: Option<usize>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("nav-{}", label);
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.))
            .px(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(lucide(icon).size(px(16.)).text_color(color))
            .child(div().flex_1().child(label.to_string()))
            .when_some(count, |el, count| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_3())
                        .child(format!("{count}")),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn nb_row(
        &self,
        nb: &data::Notebook,
        depth: usize,
        active: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let pl = px(6.0 + depth as f32 * 14.0);
        let id = format!("nb-{}", nb.id);
        let view = View::Notebook(nb.id.clone());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        div()
            .id(id)
            .pl(pl)
            .pr(px(8.))
            .h(px(28.))
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(lucide(nb_icon(nb)).size(px(16.)).text_color(color))
            .child(div().flex_1().text_ellipsis().child(nb.name.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn tag_row(&self, tag: &data::Tag, active: bool, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("tag-{}", tag.id);
        let view = View::Tag(tag.id.clone());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let dot_color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .h(px(28.))
            .px(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(dot_color))
            .child(format!("#{}", tag.name))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn note_row(&self, note: &Note, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let nb_name = notebook_path(&self.data, &note.bookId);
        let plain = preview::strip_markdown(&note.body);
        let excerpt: String = plain.chars().take(120).collect();
        let title = if note.title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            note.title.clone()
        };
        let selected = self.selected_note_id.as_deref() == Some(note.id.as_str());
        let bg = if selected {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let id = format!("note-{}", note.id);
        let note_id = note.id.clone();
        let status_dot = status_color(&theme, &note.status);
        let mut meta = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(5.))
            .text_size(px(11.))
            .text_color(theme.text_3())
            .child(div().w(px(7.)).h(px(7.)).rounded_full().bg(status_dot))
            .child(nb_name);
        if let Some(tag_id) = note.tags.first()
            && let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id)
        {
            meta = meta.child(format!("#{}", tag.name));
        }
        if note.tags.len() > 1 {
            meta = meta.child(format!("+{}", note.tags.len() - 1));
        }
        let mut card = div()
            .id(id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(10.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(rgba(0x00000000))
            .bg(bg)
            .hover(|s| s.bg(theme.hover()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text())
                            .text_ellipsis()
                            .child(title),
                    )
                    .when(note.pinned, |el| {
                        el.child(
                            lucide(LucideIcon::Pin)
                                .size(px(11.))
                                .text_color(theme.accent_text()),
                        )
                    }),
            );
        if !excerpt.is_empty() {
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .line_height(relative(1.45))
                    .child(if excerpt.len() < plain.len().min(120) {
                        format!("{excerpt}…")
                    } else {
                        excerpt
                    }),
            );
        }
        card.child(meta)
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(theme.text_3())
                    .child(format_list_date(note.updatedAt)),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_note(&note_id, window, cx);
            }))
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let depths = notebook_depths(&self.data);
        let count_all = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .count();
        let count_pinned = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate && n.pinned)
            .count();
        let count_templates = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && n.isTemplate)
            .count();
        let count_trash = self.data.notes.iter().filter(|n| n.deletedAt.is_some()).count();
        div()
            .w(px(232.))
            .h_full()
            .flex_shrink_0()
            .bg(theme.sidebar())
            .border_r_1()
            .border_color(theme.border_subtle())
            .flex_col()
            .gap(px(2.))
            .p_2()
            .child(self.nav_row(
                "All Notes",
                LucideIcon::Inbox,
                View::All,
                self.view == View::All,
                Some(count_all),
                cx,
            ))
            .child(self.nav_row(
                "Pinned",
                LucideIcon::Star,
                View::Pinned,
                self.view == View::Pinned,
                Some(count_pinned),
                cx,
            ))
            .child(self.nav_row(
                "Templates",
                LucideIcon::LayoutTemplate,
                View::Templates,
                self.view == View::Templates,
                Some(count_templates),
                cx,
            ))
            .child(self.nav_row(
                "Trash",
                LucideIcon::Trash,
                View::Trash,
                self.view == View::Trash,
                Some(count_trash),
                cx,
            ))
            .child(
                div()
                    .mt_2()
                    .px_2()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .child("NOTEBOOKS"),
            )
            .child(
                div().flex().flex_col().gap(px(2.)).children(self.data
                    .notebooks
                    .iter()
                    .map(|nb| {
                        let active = matches!(&self.view, View::Notebook(id) if id == &nb.id);
                        self.nb_row(nb, depths[&nb.id], active, cx)
                    })),
            )
            .child(
                div()
                    .mt_2()
                    .px_2()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .child("TAGS"),
            )
            .child(
                div().flex().flex_col().gap(px(2.)).children(self.data.tags.iter().map(|t| {
                    let active = matches!(&self.view, View::Tag(id) if id == &t.id);
                    self.tag_row(t, active, cx)
                })),
            )
    }

    fn render_list(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let notes = self.visible_notes();
        let count = notes.len();
        div()
            .w(px(318.))
            .h_full()
            .flex_shrink_0()
            .bg(theme.list())
            .border_r_1()
            .border_color(theme.border_subtle())
            .flex_col()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(46.))
                    .px(px(14.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text())
                            .child(self.view.title(&self.data)),
                    )
                    .child(
                        div()
                            .id("new-note-btn")
                            .size(px(28.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_2())
                            .hover(|s| s.bg(theme.hover()))
                            .child(lucide(LucideIcon::Plus).size(px(16.)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.create_note(window, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .id("note-list-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(8.))
                    .pb(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .children(notes.iter().map(|n| self.note_row(n, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(14.))
                    .py(px(8.))
                    .border_t_1()
                    .border_color(theme.border_subtle())
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count} note{}", if count == 1 { "" } else { "s" })),
            )
    }

    // ---- preview renderer ----

    fn render_inlines(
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

    fn render_code_block(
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

    fn render_blocks(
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
                    let mut el = self.render_code_block(lang, code, idx, theme, cx);
                    el = el.mb(px(if tight { 8. } else { 18. }));
                    out.push(el.into_any_element());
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

    fn preview_blocks_for(&mut self, body: &str) -> Vec<Block> {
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

    fn render_empty_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        let in_trash = self.view == View::Trash;
        div()
            .flex_1()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .p(px(40.))
            .child(
                div()
                    .size(px(72.))
                    .mb(px(10.))
                    .rounded(px(20.))
                    .bg(theme.hover())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        lucide(LucideIcon::FileText)
                            .size(px(34.))
                            .text_color(theme.text_3()),
                    ),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text())
                    .child(if in_trash { "Nothing selected" } else { "No note open" }),
            )
            .child(
                div()
                    .max_w(px(380.))
                    .text_center()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(if in_trash {
                        "Pick a note from Trash to read it, restore it, or delete it permanently."
                    } else {
                        "Create a new note, pick a template, or press the shortcut below to jump to any note with Telescope."
                    }),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(!in_trash, |el| {
                        el.child(
                            div()
                                .id("empty-new-note")
                                .h(px(32.))
                                .px(px(13.))
                                .rounded(px(7.))
                                .bg(theme.accent())
                                .text_color(theme.accent_contrast())
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                .child(lucide(LucideIcon::SquarePen).size(px(14.)))
                                .child("New Note")
                                .child(
                                    div()
                                        .px(px(5.))
                                        .py(px(1.))
                                        .rounded(px(4.))
                                        .bg(rgba(0x00000026))
                                        .text_size(px(10.5))
                                        .child("⌘N"),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.create_note(window, cx);
                                })),
                        )
                    })
                    .child(
                        div()
                            .id("empty-palette")
                            .h(px(32.))
                            .px(px(13.))
                            .rounded(px(7.))
                            .bg(theme.hover())
                            .text_color(theme.text())
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .child("Telescope")
                            .child(
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .bg(theme.hover_strong())
                                    .text_size(px(10.5))
                                    .child("⌘K"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_palette(&TogglePalette, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn render_trash_banner(&self, note: &Note, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let deleted = note
            .deletedAt
            .map(|ts| format!(" · deleted {}", format_datetime(ts)))
            .unwrap_or_default();
        let note_id = note.id.clone();
        let note_id_restore = note.id.clone();
        let note_id_confirm = note.id.clone();
        let mut banner = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(8.))
            .pl(px(32.))
            .pr(px(14.))
            .py(px(7.))
            .bg(theme.warning_soft())
            .border_b_1()
            .border_color(Theme::alpha(theme.warning, 0.24))
            .text_size(px(12.))
            .text_color(theme.text())
            .child(
                lucide(LucideIcon::TriangleAlert)
                    .size(px(14.))
                    .text_color(theme.warning()),
            )
            .child(format!(
                "This note is in Trash{deleted}. Restore it to edit."
            ))
            .child(div().flex_1())
            .child(
                div()
                    .id("banner-restore")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .bg(theme.hover())
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .child(lucide(LucideIcon::RotateCcw).size(px(13.)))
                    .child("Restore")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.restore_note(&note_id, None, window, cx);
                    })),
            )
            .child(
                div()
                    .id("banner-restore-to")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_2())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(LucideIcon::FolderInput).size(px(13.)))
                    .child("Restore to…")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.restore_note(&note_id_restore, None, window, cx);
                    })),
            )
            .child(
                div()
                    .id("banner-delete")
                    .h(px(26.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.danger_text())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.danger_soft()))
                    .child(lucide(LucideIcon::Trash2).size(px(13.)))
                    .child("Delete…")
                    .on_click(cx.listener(move |this, _, _window, cx| {
                        this.confirm_delete = Some(note_id_confirm.clone());
                        cx.notify();
                    })),
            );
        banner = banner.h(px(40.));
        banner
    }

    fn seg_button(
        &self,
        index: usize,
        icon: LucideIcon,
        mode: EditorMode,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let active = self.editor_mode == mode;
        div()
            .id(("seg-btn", index))
            .w(px(28.))
            .h(px(24.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .bg(if active {
                theme.elevated()
            } else {
                rgba(0x00000000)
            })
            .text_color(if active { theme.text() } else { theme.text_3() })
            .cursor_pointer()
            .hover(|s| s.text_color(theme.text()))
            .child(lucide(icon).size(px(14.)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_editor_mode(mode, window, cx);
            }))
    }

    fn toolbar_button(
        &self,
        id: (&'static str, usize),
        icon: LucideIcon,
        icon_size: f32,
        theme: &Theme,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .w(px(27.))
            .h(px(26.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_2())
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
            .child(lucide(icon).size(px(icon_size)))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
            }))
    }

    fn render_format_toolbar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let sep = || {
            div()
                .w(px(1.))
                .h(px(16.))
                .mx(px(4.))
                .bg(theme.border_subtle())
        };
        let mut bar = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(2.))
            .gap_y(px(4.))
            .pl(px(20.))
            .pr(px(16.))
            .pb(px(8.))
            .child(
                self.toolbar_button(
                    ("tb-undo", 0),
                    LucideIcon::Undo2,
                    15.,
                    theme,
                    |this, window, cx| {
                        this.body_editor.update(cx, |ed, cx| ed.undo_action(window, cx));
                    },
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-redo", 1),
                    LucideIcon::Redo2,
                    15.,
                    theme,
                    |this, window, cx| {
                        this.body_editor.update(cx, |ed, cx| ed.redo_action(window, cx));
                    },
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-bold", 2),
                    LucideIcon::Bold,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Bold, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-italic", 3),
                    LucideIcon::Italic,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Italic, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-strike", 4),
                    LucideIcon::Strikethrough,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Strike, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-code", 5),
                    LucideIcon::Code,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Code, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-h1", 6),
                    LucideIcon::Heading1,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H1, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-h2", 7),
                    LucideIcon::Heading2,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H2, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-h3", 8),
                    LucideIcon::Heading3,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::H3, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-ul", 9),
                    LucideIcon::List,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Ul, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-ol", 10),
                    LucideIcon::ListOrdered,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Ol, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-task", 11),
                    LucideIcon::ListTodo,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Task, window, cx),
                    cx,
                ),
            )
            .child(sep())
            .child(
                self.toolbar_button(
                    ("tb-quote", 12),
                    LucideIcon::Quote,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Quote, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-codeblock", 13),
                    LucideIcon::SquareCode,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::CodeBlock, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-link", 14),
                    LucideIcon::Link,
                    15.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Link, window, cx),
                    cx,
                ),
            )
            .child(
                self.toolbar_button(
                    ("tb-hr", 15),
                    LucideIcon::Minus,
                    16.,
                    theme,
                    |this, window, cx| this.apply_format(FormatKind::Hr, window, cx),
                    cx,
                ),
            );
        let _ = &mut bar;
        bar
    }

    fn apply_format(&mut self, kind: FormatKind, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.body_editor.read(cx).focus_handle_ref().clone();
        self.body_editor.update(cx, |ed, cx| {
            ed.apply_format(kind, window, cx);
        });
        window.focus(&focus, cx);
    }

    fn render_note_menu(&self, theme: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(note) = self.selected_note().cloned() else {
            return div().id("note-menu-empty");
        };
        let read_only = note.deletedAt.is_some();
        let mut items: Vec<AnyElement> = Vec::new();
        let push_item = |items: &mut Vec<AnyElement>,
                             label: &str,
                             icon: LucideIcon,
                             danger: bool,
                             action: Box<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>,
                             cx: &mut Context<Self>| {
            let color = if danger { theme.danger_text() } else { theme.text() };
            items.push(
                div()
                    .id(SharedString::from(format!("menu-{}", label)))
                    .h(px(28.))
                    .px(px(8.))
                    .pl(px(6.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(12.5))
                    .text_color(color)
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(lucide(icon).size(px(15.)).text_color(if danger {
                        theme.danger_text()
                    } else {
                        theme.text_2()
                    }))
                    .child(label.to_string())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        action(this, window, cx);
                    }))
                    .into_any_element(),
            );
        };
        if read_only {
            let id = note.id.clone();
            push_item(
                &mut items,
                "Restore Note",
                LucideIcon::RotateCcw,
                false,
                Box::new(move |this, window, cx| {
                    this.note_menu_open = false;
                    this.restore_note(&id, None, window, cx);
                }),
                cx,
            );
            let id2 = note.id.clone();
            push_item(
                &mut items,
                "Delete Permanently…",
                LucideIcon::Trash2,
                true,
                Box::new(move |this, _window, cx| {
                    this.note_menu_open = false;
                    this.confirm_delete = Some(id2.clone());
                    cx.notify();
                }),
                cx,
            );
        } else {
            let pinned = note.pinned;
            push_item(
                &mut items,
                if pinned { "Unpin Note" } else { "Pin Note" },
                LucideIcon::Pin,
                false,
                Box::new(move |this, _window, cx| {
                    this.note_menu_open = false;
                    this.toggle_pin(cx);
                }),
                cx,
            );
            push_item(
                &mut items,
                "Duplicate Note",
                LucideIcon::Copy,
                false,
                Box::new(move |this, window, cx| {
                    this.note_menu_open = false;
                    this.duplicate_note(window, cx);
                }),
                cx,
            );
            items.push(
                div()
                    .h(px(1.))
                    .mx(px(6.))
                    .my(px(4.))
                    .bg(theme.border_subtle())
                    .into_any_element(),
            );
            push_item(
                &mut items,
                "Move to Trash",
                LucideIcon::Trash2,
                true,
                Box::new(move |this, window, cx| {
                    this.note_menu_open = false;
                    this.trash_selected(window, cx);
                }),
                cx,
            );
        }
        div()
            .id("note-menu")
            .absolute()
            .top(px(44.))
            .right(px(14.))
            .w(px(236.))
            .p(px(5.))
            .rounded(px(10.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border())
            .shadow_lg()
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.note_menu_open = false;
                cx.notify();
            }))
            .children(items)
    }

    fn render_editor(&self, blocks: &[Block], cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        let Some(note) = self.selected_note().cloned() else {
            return div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .bg(theme.editor())
                .flex()
                .flex_col()
                .child(self.render_empty_editor(cx))
                .into_any_element();
        };
        let read_only = note.deletedAt.is_some();
        let show_toolbar = self.data.settings.showToolbar && !read_only && self.editor_mode != EditorMode::Preview;

        let mut section = div()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .bg(theme.editor())
            .flex()
            .flex_col();

        if read_only {
            section = section.child(self.render_trash_banner(&note, &theme, cx));
        }

        // Header: title row.
        let mut title_row = div()
            .flex_none()
            .h(px(46.))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(32.))
            .pr(px(14.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(32.))
                    .child(self.title_editor.clone()),
            );
        if !read_only {
            let pinned = note.pinned;
            title_row = title_row.child(
                div()
                    .id("pin-btn")
                    .size(px(28.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if pinned {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if pinned {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(lucide(LucideIcon::Pin).size(px(16.)))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.toggle_pin(cx);
                    })),
            );
        }
        let segmented = div()
            .flex()
            .items_center()
            .gap(px(1.))
            .h(px(28.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(theme.hover())
            .child(self.seg_button(0, LucideIcon::SquarePen, EditorMode::Edit, &theme, cx))
            .child(self.seg_button(1, LucideIcon::Columns2, EditorMode::Split, &theme, cx))
            .child(self.seg_button(2, LucideIcon::Eye, EditorMode::Preview, &theme, cx));
        title_row = title_row.child(segmented).child(
            div()
                .id("note-more-btn")
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_2())
                .cursor_pointer()
                .hover(|s| s.bg(theme.hover()))
                .child(lucide(LucideIcon::Ellipsis).size(px(17.)))
                .on_click(cx.listener(|this, _, _window, cx| {
                    this.note_menu_open = !this.note_menu_open;
                    cx.notify();
                })),
        );
        section = section.child(title_row);

        // Meta row.
        let book_label = notebook_path(&self.data, &note.bookId);
        let book_icon = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == note.bookId)
            .map(nb_icon)
            .unwrap_or(LucideIcon::Inbox);
        let status_dot = status_color(&theme, &note.status);
        let mut meta_row = div()
            .flex_none()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(3.))
            .gap_y(px(4.))
            .pl(px(26.))
            .pr(px(14.))
            .pb(px(6.))
            .min_h(px(30.));
        if read_only {
            meta_row = meta_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .child(lucide(book_icon).size(px(14.)))
                    .child(book_label),
            );
        } else {
            meta_row = meta_row.child(
                div()
                    .id("meta-notebook")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(book_icon).size(px(14.)))
                    .child(book_label)
                    .child(lucide(LucideIcon::ChevronDown).size(px(12.)).text_color(theme.text_3())),
            );
            meta_row = meta_row.child(
                div()
                    .id("meta-status")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(status_dot))
                    .child(status_label(&note.status))
                    .child(lucide(LucideIcon::ChevronDown).size(px(12.)).text_color(theme.text_3()))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.cycle_status(cx);
                    })),
            );
            // Tag chips
            for tag_id in &note.tags {
                if let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id).cloned() {
                    let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
                    let tid = tag.id.clone();
                    meta_row = meta_row.child(
                        div()
                            .h(px(22.))
                            .pl(px(8.))
                            .pr(px(4.))
                            .rounded(px(6.))
                            .bg(color)
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(0xFFFFFFFF))
                            .child(tag.name.clone())
                            .child(
                                div()
                                    .id(SharedString::from(format!("tag-remove-{}", tag.id)))
                                    .size(px(15.))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgba(0x00000044)))
                                    .child(
                                        lucide(LucideIcon::X)
                                            .size(px(11.))
                                            .text_color(rgba(0xFFFFFFCC)),
                                    )
                                    .on_click(cx.listener(move |this, _, _window, cx| {
                                        this.remove_tag_from_note(&tid, cx);
                                    })),
                            ),
                    );
                }
            }
            meta_row = meta_row.child(
                div()
                    .id("meta-add-tag")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(LucideIcon::Plus).size(px(13.)))
                    .when(note.tags.is_empty(), |el| el.child("Tag")),
            );
        }
        meta_row = meta_row.child(div().flex_1());
        if read_only {
            meta_row = meta_row.child(
                div()
                    .text_size(px(12.))
                    .italic()
                    .text_color(theme.text_3())
                    .child("Read-only while in Trash"),
            );
        }
        section = section.child(meta_row);

        if show_toolbar {
            section = section.child(self.render_format_toolbar(&theme, cx));
        }

        // Content: editor and/or preview.
        let editor_col = || {
            div()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(
                    div()
                        .id("editor-scroll")
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .pl(px(12.))
                        .pr(px(26.))
                        .pt(px(10.))
                        .pb(px(80.))
                        .child(self.body_editor.clone()),
                )
        };
        let preview_blocks = blocks;
        let interactive = !read_only;
        let split = self.editor_mode == EditorMode::Split;
        let mut preview_col = || {
            let mut tasks = 0usize;
            let children = self.render_blocks(
                preview_blocks,
                &theme,
                theme.text(),
                interactive,
                false,
                cx,
                &mut tasks,
            );
            div().flex_1().min_w(px(0.)).min_h(px(0.)).overflow_hidden().bg(theme.editor()).child(
                div().id("preview-scroll").size_full().overflow_y_scroll().child(
                    div()
                        .max_w(px(780.))
                        .mx_auto()
                        .w_full()
                        .px(if split { px(24.) } else { px(36.) })
                        .pt(px(18.))
                        .pb(px(96.))
                        .flex()
                        .flex_col()
                        .children(children),
                ),
            )
        };

        let content = div()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .flex()
            .overflow_hidden();
        let content = match self.editor_mode {
            EditorMode::Edit => content.child(editor_col()),
            EditorMode::Split => content
                .child(editor_col())
                .child(
                    div()
                        .w(px(1.))
                        .flex_shrink_0()
                        .bg(theme.border_subtle()),
                )
                .child(preview_col()),
            EditorMode::Preview => content.child(preview_col()),
        };
        section = section.child(content);

        // Status bar.
        let words = preview::strip_markdown(&note.body)
            .split_whitespace()
            .count();
        let chars = note.body.chars().count();
        let mode_label = match self.editor_mode {
            EditorMode::Edit => "Markdown",
            EditorMode::Split => "Side-by-side",
            EditorMode::Preview => "Preview",
        };
        let mut status = div()
            .flex_none()
            .h(px(27.))
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(16.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .bg(theme.editor())
            .text_size(px(11.))
            .text_color(theme.text_3())
            .overflow_hidden()
            .child(format!(
                "{mode_label}{}",
                if read_only { " · read-only" } else { "" }
            ));
        if self.editor_mode != EditorMode::Preview {
            let (line, col, selected) = self.body_editor.read(cx).cursor_info();
            let mut cursor = format!("Ln {line}, Col {col}");
            if selected > 0 {
                cursor.push_str(&format!(" · {selected} selected"));
            }
            status = status.child(cursor);
        }
        status = status
            .child(div().flex_1())
            .child(format!("{words} {}", if words == 1 { "word" } else { "words" }))
            .child(format!("{chars} chars"));
        section = section.child(status);

        if self.note_menu_open {
            section = section.child(self.render_note_menu(&theme, cx));
        }

        section.into_any_element()
    }

    fn render_palette(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let items = filtered_items(&self.data, &self.palette_query);
        let selected = self.palette_selected.min(items.len().saturating_sub(1));
        let query_display = if self.palette_query.is_empty() {
            "Search commands, notebooks, tags, notes…".to_string()
        } else {
            self.palette_query.clone()
        };
        deferred(
            anchored()
                .position(point(px(350.), px(120.)))
                .child(
                    div()
                        .id("telescope")
                        .track_focus(&self.palette_focus)
                        .on_key_down(cx.listener(Self::palette_key_down))
                        .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                            this.close_palette(window, cx);
                        }))
                        .occlude()
                        .w(px(660.))
                        .flex()
                        .flex_col()
                        .rounded(px(15.))
                        .bg(theme.elevated())
                        .border_1()
                        .border_color(theme.border())
                        .shadow_lg()
                        .overflow_hidden()
                        .child(
                            div()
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
                                        .text_size(px(15.))
                                        .text_color(theme.text())
                                        .child(query_display),
                                ),
                        )
                        .child(
                            div()
                                .border_t_1()
                                .border_color(theme.border_subtle())
                                .p_1()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .children(items.iter().enumerate().map(|(i, item)| {
                                    let is_selected = i == selected;
                                    let bg = if is_selected {
                                        theme.accent_soft()
                                    } else {
                                        rgba(0x00000000)
                                    };
                                    div()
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
                                        }))
                                })),
                        ),
                ),
        )
        .with_priority(1)
    }

    fn render_confirm_delete(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.current_theme();
        let Some(id) = self.confirm_delete.clone() else {
            return div();
        };
        let title = self
            .data
            .notes
            .iter()
            .find(|n| n.id == id)
            .map(|n| {
                if n.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    n.title.clone()
                }
            })
            .unwrap_or_else(|| "this note".into());
        let id_cancel = id.clone();
        let id_delete = id.clone();
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000080))
            .occlude()
            .child(
                div()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.confirm_delete = None;
                        cx.notify();
                    }))
                    .w(px(380.))
                    .p(px(20.))
                    .rounded(px(12.))
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text())
                            .child("Delete permanently?"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.5))
                            .text_color(theme.text_2())
                            .child(format!(
                                "“{title}” will be removed from Trash and cannot be recovered."
                            )),
                    )
                    .child(
                        div()
                            .mt(px(10.))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id("confirm-cancel")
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
                                    .child("Cancel")
                                    .on_click(cx.listener(move |this, _, _window, cx| {
                                        let _ = &id_cancel;
                                        this.confirm_delete = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("confirm-delete-forever")
                                    .h(px(32.))
                                    .px(px(13.))
                                    .rounded(px(7.))
                                    .bg(theme.danger())
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(0xFFFFFFFF))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .child("Delete Forever")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.delete_forever(&id_delete, window, cx);
                                    })),
                            ),
                    ),
            )
    }
}

impl Render for InkwellShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview_needed = self.editor_mode != EditorMode::Edit;
        let body_snapshot = self
            .selected_note()
            .filter(|_| preview_needed)
            .map(|n| n.body.clone())
            .unwrap_or_default();
        let blocks = if preview_needed {
            self.preview_blocks_for(&body_snapshot)
        } else {
            Vec::new()
        };

        let mut root = div()
            .id("root")
            .relative()
            .track_focus(&self.root_focus)
            .on_action(cx.listener(Self::toggle_palette))
            .on_action(cx.listener(Self::dismiss_palette))
            .on_action(cx.listener(Self::new_note_action))
            .on_action(cx.listener(Self::toggle_distraction_free))
            .flex()
            .flex_row()
            .bg(bg_app())
            .size_full();

        if !self.distraction_free {
            root = root
                .child(self.render_sidebar(cx))
                .child(self.render_list(cx));
        }

        let editor = self.render_editor(&blocks, cx);
        if self.distraction_free {
            root = root.justify_center().child(
                div()
                    .w(px(860.))
                    .max_w_full()
                    .h_full()
                    .flex()
                    .child(editor),
            );
        } else {
            root = root.child(editor);
        }

        if self.palette_open {
            root = root.child(self.render_palette(cx));
        }
        if self.confirm_delete.is_some() {
            root = root.child(self.render_confirm_delete(cx));
        }
        root
    }
}

impl InkwellShell {
    fn new_note_action(&mut self, _: &NewNote, window: &mut Window, cx: &mut Context<Self>) {
        self.create_note(window, cx);
    }
}

fn run() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            editor::bind_keys(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-k", TogglePalette, None),
                KeyBinding::new("ctrl-k", TogglePalette, None),
                KeyBinding::new("escape", DismissPalette, None),
                KeyBinding::new("cmd-n", NewNote, None),
                KeyBinding::new("cmd-shift-f", ToggleDistractionFree, None),
                KeyBinding::new("ctrl-shift-f", ToggleDistractionFree, None),
            ]);
            let bounds = Bounds::centered(None, size(px(1360.), px(880.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |window, cx| {
                    let data = crate::persist::load();
                    // First run: persist the seed workspace (creates data.json
                    // and data.backup.json).
                    if !crate::persist::data_path().exists() {
                        crate::persist::save(&data);
                    }
                    cx.new(|cx| InkwellShell::new(data, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

fn main() {
    run();
}
