#![allow(dead_code)]

mod data;
mod editor;
mod highlight;
mod persist;
mod preview;
mod search;
mod templates;
mod theme;

use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Div, Entity, FocusHandle, FontWeight,
    HighlightStyle, KeyBinding, KeyDownEvent, MouseButton, Point, Render, Rgba, SharedString,
    StyledText, Subscription, Window, Pixels,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShortcutId {
    NewNote,
    NewNotebook,
    Palette,
    TemplatePicker,
    Settings,
    ToggleSidebar,
    DistractionFree,
    ToggleAppearance,
    AllNotes,
    TemplatesView,
    TrashView,
    SearchFocus,
    SearchGlobal,
    TogglePreview,
    Split,
    Save,
    CopyLink,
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
    Ul,
    Ol,
    Task,
    Quote,
    Pin,
    Duplicate,
    Trash,
    SelectAll,
    Back,
    Forward,
}

actions!(
    inkwell,
    [
        TogglePalette,
        DismissPalette,
        NewNote,
        ToggleDistractionFree,
        OpenSettings
    ]
);

#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = inkwell, no_json)]
pub struct RunShortcut {
    id: ShortcutId,
}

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

fn safe_filename(title: &str, ext: &str) -> String {
    let trimmed = title.trim();
    let cleaned: String = if trimmed.is_empty() {
        "Untitled".to_string()
    } else {
        trimmed
            .chars()
            .map(|c| {
                if c.is_whitespace() {
                    ' '
                } else if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                    '_'
                } else {
                    c
                }
            })
            .collect()
    };
    let cleaned: String = cleaned
        .chars()
        .take(80)
        .collect::<String>()
        .trim_end_matches('.')
        .trim()
        .to_string();
    if cleaned.is_empty() {
        format!("Untitled.{ext}")
    } else {
        format!("{cleaned}.{ext}")
    }
}

fn rgba_hex(color: Rgba) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (color.r.clamp(0.0, 1.0) * 255.0) as u8,
        (color.g.clamp(0.0, 1.0) * 255.0) as u8,
        (color.b.clamp(0.0, 1.0) * 255.0) as u8
    )
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn split_frontmatter(text: &str) -> (Option<String>, String) {
    let (marker, rest) = if let Some(r) = text.strip_prefix("---\r\n") {
        ("\r\n", r)
    } else if let Some(r) = text.strip_prefix("---\n") {
        ("\n", r)
    } else {
        return (None, text.to_string());
    };
    if let Some(pos) = rest.find(marker) {
        let fm = &rest[..pos];
        let body = &rest[pos + marker.len()..];
        let title = fm
            .lines()
            .find_map(|line| line.strip_prefix("title:"))
            .map(|t| t.trim().to_string());
        (title, body.to_string())
    } else {
        (None, text.to_string())
    }
}

fn first_h1(body: &str) -> Option<String> {
    body.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("# ")
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string)
    })
}

fn format_iso(ts: i64) -> String {
    let secs = ts.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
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
    Status(String),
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
            View::Status(status) => status_label(status).into(),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MoveMode {
    Move,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Editing,
    Keymap,
    Data,
    About,
}

impl SettingsTab {
    fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Editing => "Editing",
            SettingsTab::Keymap => "Keymap",
            SettingsTab::Data => "Data",
            SettingsTab::About => "About",
        }
    }
}

#[derive(Debug, Clone)]
enum DialogState {
    NewNotebook { parent_id: Option<String> },
    RenameNotebook { id: String },
    DeleteNotebook { id: String },
    NewTag,
    RenameTag { id: String },
    DeleteTag { id: String },
    EmptyTrash,
    DeleteForever { ids: Vec<String> },
    MoveNotes { ids: Vec<String>, mode: MoveMode },
    ImportBackup { data: Box<PersistedData>, path: String },
    ResetDemo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
enum ToastAction {
    UndoTrash { ids: Vec<String>, ts: i64 },
}

#[derive(Debug, Clone)]
struct Toast {
    id: u64,
    message: String,
    kind: ToastKind,
    action: Option<(String, ToastAction)>,
}

#[derive(Debug, Clone)]
enum MenuAction {
    SetView(View),
    NewNoteInBook(String),
    TogglePin(String),
    DuplicateNote(String),
    MoveNotesDialog { ids: Vec<String>, mode: MoveMode },
    TrashNotes(Vec<String>),
    RestoreNotes(Vec<String>),
    DeleteForeverDialog { ids: Vec<String> },
    SetStatus { note_id: String, status: String },
    SetNoteBook { note_id: String, book_id: String },
    SetTagColor { tag_id: String, color: String },
    AddTagToNote { note_id: String, tag_id: String },
    RemoveTagFromNote { note_id: String, tag_id: String },
    CopyNoteLink(String),
    CopyNoteMarkdown(String),
    ExportNoteMarkdown(String),
    ExportNoteHtml(String),
    ToggleDistractionFree,
    ToggleBookCollapsed(String),
    EmptyTrash,
    NewSubNotebook(String),
    RenameNotebook(String),
    DeleteNotebook(String),
    RenameTag(String),
    DeleteTag(String),
    NewTag,
    TemplatePicker(String),
    CreateFromTemplate(String),
    ApplyTemplateToCurrent(String),
    ForkTemplate(String),
    DuplicateTemplate(String),
    DeleteTemplate(String),
    OpenWorkspace(String),
    ExitWorkspace,
}

#[derive(Debug, Clone)]
enum MenuEntry {
    Item {
        label: String,
        icon: Option<LucideIcon>,
        dot_color: Option<Rgba>,
        hint: Option<String>,
        checked: bool,
        disabled: bool,
        danger: bool,
        action: Option<MenuAction>,
    },
    Separator,
    Swatches { tag_id: String, active: String },
}

#[derive(Debug, Clone)]
struct AppMenu {
    x: f32,
    y: f32,
    entries: Vec<MenuEntry>,
}

fn menu_entry(
    label: impl Into<String>,
    icon: Option<LucideIcon>,
    action: MenuAction,
    danger: bool,
) -> MenuEntry {
    MenuEntry::Item {
        label: label.into(),
        icon,
        dot_color: None,
        hint: None,
        checked: false,
        disabled: false,
        danger,
        action: Some(action),
    }
}

fn menu_check(
    label: impl Into<String>,
    icon: Option<LucideIcon>,
    dot_color: Option<Rgba>,
    checked: bool,
    action: MenuAction,
) -> MenuEntry {
    MenuEntry::Item {
        label: label.into(),
        icon,
        dot_color,
        hint: None,
        checked,
        disabled: false,
        danger: false,
        action: Some(action),
    }
}

fn menu_separator() -> MenuEntry {
    MenuEntry::Separator
}

fn menu_navigable(entries: &[MenuEntry]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, MenuEntry::Item { disabled: false, action: Some(_), .. }))
        .map(|(i, _)| i)
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct IconChoice {
    key: &'static str,
    label: &'static str,
}

const TAG_COLORS: [(&str, &str); 10] = [
    ("Indigo", "#5b6ee1"),
    ("Magenta", "#c73e9b"),
    ("Amber", "#c97a16"),
    ("Emerald", "#2f9e6e"),
    ("Teal", "#0f8f96"),
    ("Red", "#d0454c"),
    ("Violet", "#7b52d3"),
    ("Slate", "#64748b"),
    ("Orange", "#d1602a"),
    ("Cyan", "#1f8fb3"),
];

const NOTEBOOK_ICON_KEYS: &[IconChoice] = &[
    IconChoice { key: "inbox", label: "Inbox" },
    IconChoice { key: "rocket", label: "Rocket" },
    IconChoice { key: "sparkles", label: "Sparkles" },
    IconChoice { key: "file-text", label: "File text" },
    IconChoice { key: "file-input", label: "File input" },
    IconChoice { key: "folder-kanban", label: "Folder kanban" },
    IconChoice { key: "pen-tool", label: "Pen tool" },
    IconChoice { key: "notebook-pen", label: "Notebook pen" },
    IconChoice { key: "notebook", label: "Notebook" },
    IconChoice { key: "folder", label: "Folder" },
    IconChoice { key: "folder-open", label: "Folder open" },
    IconChoice { key: "book-open", label: "Book open" },
    IconChoice { key: "book", label: "Book" },
    IconChoice { key: "star", label: "Star" },
    IconChoice { key: "briefcase", label: "Briefcase" },
    IconChoice { key: "lightbulb", label: "Lightbulb" },
    IconChoice { key: "code", label: "Code" },
    IconChoice { key: "heart", label: "Heart" },
    IconChoice { key: "home", label: "Home" },
    IconChoice { key: "graduation-cap", label: "Graduation cap" },
    IconChoice { key: "plane", label: "Plane" },
    IconChoice { key: "coffee", label: "Coffee" },
    IconChoice { key: "music", label: "Music" },
    IconChoice { key: "camera", label: "Camera" },
    IconChoice { key: "wrench", label: "Wrench" },
    IconChoice { key: "flask-conical", label: "Flask conical" },
    IconChoice { key: "globe", label: "Globe" },
    IconChoice { key: "tag", label: "Tag" },
    IconChoice { key: "archive", label: "Archive" },
    IconChoice { key: "bookmark", label: "Bookmark" },
    IconChoice { key: "calendar", label: "Calendar" },
    IconChoice { key: "check-square", label: "Check square" },
    IconChoice { key: "dollar-sign", label: "Dollar sign" },
    IconChoice { key: "dumbbell", label: "Dumbbell" },
    IconChoice { key: "flag", label: "Flag" },
    IconChoice { key: "gift", label: "Gift" },
    IconChoice { key: "leaf", label: "Leaf" },
    IconChoice { key: "map", label: "Map" },
    IconChoice { key: "message-square", label: "Message square" },
    IconChoice { key: "palette", label: "Palette" },
    IconChoice { key: "phone", label: "Phone" },
    IconChoice { key: "shopping-cart", label: "Shopping cart" },
    IconChoice { key: "terminal", label: "Terminal" },
    IconChoice { key: "trophy", label: "Trophy" },
    IconChoice { key: "umbrella", label: "Umbrella" },
    IconChoice { key: "zap", label: "Zap" },
    IconChoice { key: "bug", label: "Bug" },
    IconChoice { key: "layers", label: "Layers" },
    IconChoice { key: "feather", label: "Feather" },
    IconChoice { key: "compass", label: "Compass" },
    IconChoice { key: "pencil-ruler", label: "Pencil ruler" },
    IconChoice { key: "users", label: "Users" },
    IconChoice { key: "wallet", label: "Wallet" },
    IconChoice { key: "watch", label: "Watch" },
    IconChoice { key: "sprout", label: "Sprout" },
    IconChoice { key: "puzzle", label: "Puzzle" },
    IconChoice { key: "key", label: "Key" },
    IconChoice { key: "package", label: "Package" },
    IconChoice { key: "paperclip", label: "Paperclip" },
    IconChoice { key: "scissors", label: "Scissors" },
    IconChoice { key: "truck", label: "Truck" },
];

fn notebook_icon(key: &str) -> LucideIcon {
    match key {
        "inbox" => LucideIcon::Inbox,
        "rocket" => LucideIcon::Rocket,
        "sparkles" => LucideIcon::Sparkles,
        "file-text" => LucideIcon::FileText,
        "file-input" => LucideIcon::FileInput,
        "folder-kanban" => LucideIcon::FolderKanban,
        "pen-tool" => LucideIcon::PenTool,
        "notebook-pen" => LucideIcon::NotebookPen,
        "notebook" => LucideIcon::Notebook,
        "folder" => LucideIcon::Folder,
        "folder-open" => LucideIcon::FolderOpen,
        "book-open" => LucideIcon::BookOpen,
        "book" => LucideIcon::Book,
        "star" => LucideIcon::Star,
        "briefcase" => LucideIcon::Briefcase,
        "lightbulb" => LucideIcon::Lightbulb,
        "code" => LucideIcon::Code,
        "heart" => LucideIcon::Heart,
        "home" => LucideIcon::House,
        "graduation-cap" => LucideIcon::GraduationCap,
        "plane" => LucideIcon::Plane,
        "coffee" => LucideIcon::Coffee,
        "music" => LucideIcon::Music,
        "camera" => LucideIcon::Camera,
        "wrench" => LucideIcon::Wrench,
        "flask-conical" => LucideIcon::FlaskConical,
        "globe" => LucideIcon::Globe,
        "tag" => LucideIcon::Tag,
        "archive" => LucideIcon::Archive,
        "bookmark" => LucideIcon::Bookmark,
        "calendar" => LucideIcon::Calendar,
        "check-square" => LucideIcon::SquareCheck,
        "dollar-sign" => LucideIcon::DollarSign,
        "dumbbell" => LucideIcon::Dumbbell,
        "flag" => LucideIcon::Flag,
        "gift" => LucideIcon::Gift,
        "leaf" => LucideIcon::Leaf,
        "map" => LucideIcon::Map,
        "message-square" => LucideIcon::MessageSquare,
        "palette" => LucideIcon::Palette,
        "phone" => LucideIcon::Phone,
        "shopping-cart" => LucideIcon::ShoppingCart,
        "terminal" => LucideIcon::Terminal,
        "trophy" => LucideIcon::Trophy,
        "umbrella" => LucideIcon::Umbrella,
        "zap" => LucideIcon::Zap,
        "bug" => LucideIcon::Bug,
        "layers" => LucideIcon::Layers,
        "feather" => LucideIcon::Feather,
        "compass" => LucideIcon::Compass,
        "pencil-ruler" => LucideIcon::PencilRuler,
        "users" => LucideIcon::Users,
        "wallet" => LucideIcon::Wallet,
        "watch" => LucideIcon::Watch,
        "sprout" => LucideIcon::Sprout,
        "puzzle" => LucideIcon::Puzzle,
        "key" => LucideIcon::Key,
        "package" => LucideIcon::Package,
        "paperclip" => LucideIcon::Paperclip,
        "scissors" => LucideIcon::Scissors,
        "truck" => LucideIcon::Truck,
        _ => LucideIcon::Notebook,
    }
}

fn clean_tag_name(name: &str) -> String {
    name.trim().trim_start_matches('#').trim().to_string()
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
    let (prefix, term) = if let Some(rest) = query.strip_prefix("b ") {
        (Some('b'), rest)
    } else if let Some(rest) = query.strip_prefix("t ") {
        (Some('t'), rest)
    } else if let Some(rest) = query.strip_prefix("n ") {
        (Some('n'), rest)
    } else if let Some(rest) = query.strip_prefix("> ") {
        (Some('>'), rest)
    } else if let Some(rest) = query.strip_prefix("# ") {
        (Some('#'), rest)
    } else {
        (None, query)
    };
    all_palette_items(data)
        .into_iter()
        .filter(|it| match prefix {
            Some('b') => it.hint == "notebook",
            Some('t') => it.hint == "tag",
            Some('n') | Some('#') => it.hint == "note",
            Some('>') => it.hint == "view",
            _ => true,
        })
        .filter(|it| fuzzy_match(term, &it.label))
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

fn highlighted_text(text: &str, terms: &[String], highlight_bg: Rgba) -> StyledText {
    let ranges = search::highlight_ranges(text, terms);
    let style = HighlightStyle {
        background_color: Some(highlight_bg.into()),
        ..Default::default()
    };
    StyledText::new(text.to_string())
        .with_highlights(ranges.into_iter().map(|(s, e)| (s..e, style)))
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
    selected_ids: Vec<String>,
    search: String,
    search_global: bool,
    dialog: Option<DialogState>,
    dialog_name: String,
    dialog_icon: String,
    dialog_color: String,
    dialog_target: String,
    dialog_error: Option<String>,
    dialog_all_selected: bool,
    dialog_focus: FocusHandle,
    toasts: Vec<Toast>,
    toast_counter: u64,
    tag_popover_open: bool,
    tag_popover_query: String,
    tag_popover_active: usize,
    tag_popover_pos: Point<Pixels>,
    tag_popover_focus: FocusHandle,
    menu: Option<AppMenu>,
    menu_active: Option<usize>,
    menu_focus: FocusHandle,
    settings_open: bool,
    settings_tab: SettingsTab,
    settings_focus: FocusHandle,
    template_picker_open: bool,
    template_picker_active: usize,
    template_picker_focus: FocusHandle,
    template_picker_query: String,
    template_picker_target: Option<String>,
    link_picker_open: bool,
    link_picker_query: String,
    link_picker_active: usize,
    link_picker_focus: FocusHandle,
    history_past: Vec<String>,
    history_future: Vec<String>,
    editor_mode: EditorMode,
    distraction_free: bool,
    title_editor: Entity<TextEditor>,
    body_editor: Entity<TextEditor>,
    preview_cache: Option<(String, Vec<Block>)>,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    palette_focus: FocusHandle,
    search_focus: FocusHandle,
    root_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

fn parse_import_frontmatter(
    text: &str,
) -> (Option<String>, Vec<String>, Option<String>, Option<String>, String) {
    let normalized = text.replace("\r\n", "\n");
    let Some(rest) = normalized.strip_prefix("---\n") else {
        return (None, Vec::new(), None, None, normalized);
    };
    let mut offset = 0usize;
    let mut end = None;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches('\n');
        if trimmed == "---" || trimmed == "..." {
            end = Some(offset);
            break;
        }
        offset += line.len();
    }
    let Some(end) = end else {
        return (None, Vec::new(), None, None, normalized);
    };
    let fm = &rest[..end];
    let after = rest.get(end + 4..).unwrap_or("");
    let body = after.strip_prefix('\n').unwrap_or(after).to_string();
    let mut title = None;
    let mut tags: Vec<String> = Vec::new();
    let mut status = None;
    let mut notebook = None;
    let mut in_tags = false;
    for line in fm.lines() {
        let trimmed = line.trim();
        if in_tags {
            if let Some(item) = trimmed.strip_prefix('-') {
                let item = item
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim();
                if !item.is_empty() {
                    tags.push(item.to_string());
                }
                continue;
            }
            in_tags = false;
        }
        if let Some(value) = trimmed.strip_prefix("tags:") {
            let value = value.trim();
            in_tags = true;
            let inner = value
                .strip_prefix('[')
                .and_then(|v| v.strip_suffix(']'))
                .unwrap_or(value);
            for item in inner.split(',') {
                let item = item
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim();
                if !item.is_empty() {
                    tags.push(item.to_string());
                }
            }
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("status:") {
            status = Some(value.trim().to_string());
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("notebook:") {
            notebook = Some(value.trim().trim_matches('"').trim_matches('\'').to_string());
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("title:") {
            title = Some(value.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    (title, tags, status, notebook, body)
}

fn collect_markdown_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown_files(&path, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| {
                ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
            })
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}


impl InkwellShell {
    fn new(mut data: PersistedData, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus = cx.focus_handle();
        let palette_focus = cx.focus_handle();
        let search_focus = cx.focus_handle();
        let dialog_focus = cx.focus_handle();
        let tag_popover_focus = cx.focus_handle();
        let menu_focus = cx.focus_handle();
        let settings_focus = cx.focus_handle();
        let template_picker_focus = cx.focus_handle();
        let link_picker_focus = cx.focus_handle();
        let theme = theme::find(&data.settings.themeId)
            .or_else(|| theme::find("midnight"))
            .unwrap();
        let mut workspace_id = data.settings.workspaceId.clone();
        if let Some(workspace) = workspace_id.clone()
            && !data.notebooks.iter().any(|b| b.id.as_str() == workspace.as_str())
        {
            workspace_id = None;
            data.settings.workspaceId = None;
        }
        let tree_ids: Option<HashSet<String>> =
            workspace_id.as_ref().map(|w| search::notebook_tree_ids(&data.notebooks, w));
        let mut initial_view = View::All;
        let mut initial_search_global = true;
        if tree_ids.is_some() {
            initial_view = View::Notebook(workspace_id.clone().unwrap_or_default());
            initial_search_global = false;
        }
        let selected_note_id = if let Some(tree) = &tree_ids {
            data.notes
                .iter()
                .find(|n| {
                    n.id == data.settings.lastNoteId
                        && tree.contains(&n.bookId)
                        && n.deletedAt.is_none()
                        && !n.isTemplate
                })
                .or_else(|| {
                    data.notes
                        .iter()
                        .find(|n| tree.contains(&n.bookId) && n.deletedAt.is_none() && !n.isTemplate)
                })
                .map(|n| n.id.clone())
        } else {
            data.notes
                .iter()
                .find(|n| {
                    n.id == data.settings.lastNoteId
                        && n.deletedAt.is_none()
                        && !n.isTemplate
                })
                .or_else(|| {
                    data.notes
                        .iter()
                        .find(|n| n.deletedAt.is_none() && !n.isTemplate)
                })
                .map(|n| n.id.clone())
        };
        let selected_ids: Vec<String> = selected_note_id.iter().cloned().collect();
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
            view: initial_view,
            selected_note_id,
            selected_ids,
            search: String::new(),
            search_global: initial_search_global,
            editor_mode,
            distraction_free: false,
            title_editor,
            body_editor,
            preview_cache: None,
            dialog: None,
            dialog_name: String::new(),
            dialog_icon: String::new(),
            dialog_color: String::new(),
            dialog_target: String::new(),
            dialog_error: None,
            dialog_all_selected: false,
            dialog_focus,
            toasts: Vec::new(),
            toast_counter: 0,
            tag_popover_open: false,
            tag_popover_query: String::new(),
            tag_popover_active: 0,
            tag_popover_pos: point(px(0.), px(0.)),
            tag_popover_focus,
            menu: None,
            menu_active: None,
            menu_focus,
            settings_open: false,
            settings_tab: SettingsTab::General,
            settings_focus,
            template_picker_open: false,
            template_picker_active: 0,
            template_picker_focus,
            template_picker_query: String::new(),
            template_picker_target: None,
            link_picker_open: false,
            link_picker_query: String::new(),
            link_picker_active: 0,
            link_picker_focus,
            history_past: Vec::new(),
            history_future: Vec::new(),
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_focus,
            search_focus,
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
        self.data.notes.iter().find(|n| n.id == *id)
    }

    fn selected_note_mut(&mut self) -> Option<&mut Note> {
        let id = self.selected_note_id.clone()?;
        self.data.notes.iter_mut().find(|n| n.id == id)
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
        let old = self.selected_note_id.clone();
        if let (Some(old_id), Some(new_id)) = (old.clone(), id.clone())
            && old_id != new_id
            && self.data.notes.iter().any(|n| n.id == old_id)
            && self.data.notes.iter().any(|n| n.id == new_id)
        {
            self.history_past.push(old_id);
            if self.history_past.len() > 50 {
                self.history_past.remove(0);
            }
            self.history_future.clear();
        }
        self.selected_ids = id.iter().cloned().collect();
        self.load_note(id, window, cx);
    }

    fn select_all_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.visible_notes().iter().map(|n| n.id.clone()).collect();
        if ids.is_empty() {
            return;
        }
        let keep = self
            .selected_note_id
            .clone()
            .filter(|id| ids.iter().any(|x| x == id))
            .unwrap_or_else(|| ids[0].clone());
        let already = self.selected_note_id.as_deref() == Some(keep.as_str());
        self.selected_ids = ids;
        self.selected_note_id = Some(keep.clone());
        if already {
            self.persist();
            cx.notify();
        } else {
            self.load_note(Some(keep), window, cx);
        }
    }

    fn navigate_history(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let id = if forward {
            self.history_future.pop()
        } else {
            self.history_past.pop()
        };
        let Some(id) = id else {
            return;
        };
        if let Some(current) = self.selected_note_id.clone() {
            if forward {
                self.history_past.push(current);
            } else {
                self.history_future.push(current);
            }
        }
        let Some(note) = self.data.notes.iter().find(|n| n.id == id).cloned() else {
            return;
        };
        self.view = if note.isTemplate {
            View::Templates
        } else if note.deletedAt.is_some() {
            View::Trash
        } else {
            View::Notebook(note.bookId.clone())
        };
        self.search.clear();
        self.search_global = matches!(self.view, View::All);
        self.load_note(Some(id), window, cx);
    }

    /// Load a note into the editor without changing the multi-selection.
    fn load_note(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_note_id = id.clone();
        let theme = self.current_theme();
        let (title, body, read_only) = match id
            .as_ref()
            .and_then(|nid| self.data.notes.iter().find(|n| &n.id == nid))
        {
            Some(note) => (
                note.title.clone(),
                note.body.clone(),
                note.deletedAt.is_some(),
            ),
            None => (String::new(), String::new(), true),
        };
        if let Some(nid) = &id
            && self
                .data
                .notes
                .iter()
                .any(|n| &n.id == nid && !n.isTemplate)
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

    fn select_note_click(
        &mut self,
        id: &str,
        additive: bool,
        range: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if additive {
            let id_owned = id.to_string();
            let has = self.selected_ids.contains(&id_owned);
            let mut ids: Vec<String> = if has {
                self.selected_ids
                    .iter()
                    .filter(|x| x.as_str() != id)
                    .cloned()
                    .collect()
            } else {
                let mut v = self.selected_ids.clone();
                v.push(id_owned.clone());
                v
            };
            if ids.is_empty() {
                ids = vec![id_owned.clone()];
            }
            let focus_id = if has {
                if self.selected_note_id.as_deref() == Some(id) {
                    ids.last().cloned()
                } else {
                    self.selected_note_id.clone()
                }
            } else {
                Some(id_owned)
            };
            self.selected_ids = ids;
            if let Some(fid) = focus_id {
                if self.selected_note_id.as_deref() != Some(fid.as_str()) {
                    self.load_note(Some(fid), window, cx);
                } else {
                    self.persist();
                    cx.notify();
                }
            } else {
                cx.notify();
            }
            return;
        }
        if range {
            let list: Vec<String> = self
                .visible_notes()
                .iter()
                .map(|n| n.id.clone())
                .collect();
            let anchor = self.selected_note_id.clone().unwrap_or_else(|| id.to_string());
            let a = list.iter().position(|x| x == &anchor);
            let b = list.iter().position(|x| x == id);
            if let (Some(a), Some(b)) = (a, b) {
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                self.selected_ids = list[lo..=hi].to_vec();
                if self.selected_note_id.as_deref() != Some(id) {
                    self.load_note(Some(id.to_string()), window, cx);
                } else {
                    self.persist();
                    cx.notify();
                }
            } else {
                self.select_note(Some(id.to_string()), window, cx);
            }
            return;
        }
        self.select_note(Some(id.to_string()), window, cx);
    }

    fn clear_multi_selection(&mut self, cx: &mut Context<Self>) {
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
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
        let list = self.visible_notes();
        let still_visible = self
            .selected_note_id
            .as_ref()
            .map(|id| list.iter().any(|n| &n.id == id))
            .unwrap_or(false);
        if still_visible {
            let valid: HashSet<&str> = list.iter().map(|n| n.id.as_str()).collect();
            let pruned: Vec<String> = self
                .selected_ids
                .iter()
                .filter(|id| valid.contains(id.as_str()))
                .cloned()
                .collect();
            if pruned.len() != self.selected_ids.len() {
                self.selected_ids = if pruned.is_empty() {
                    self.selected_note_id.iter().cloned().collect()
                } else {
                    pruned
                };
                cx.notify();
            }
            return;
        }
        let next = list.first().map(|n| n.id.clone());
        self.selected_ids = next.iter().cloned().collect();
        self.load_note(next, window, cx);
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
        let valid_book = |book: &str| -> Option<String> {
            self.data.notebooks.iter().any(|b| &b.id == book).then(|| book.to_string())
        };
        let selected_book = self
            .selected_note()
            .filter(|note| note.deletedAt.is_none() && !note.isTemplate)
            .map(|note| note.bookId.clone());
        let book_id = match self.view.clone() {
            View::Notebook(id) if valid_book(&id).is_some() => id,
            _ => {
                let candidate = selected_book
                    .filter(|book| valid_book(book).is_some())
                    .or_else(|| valid_book(&last_book))
                    .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()));
                candidate.unwrap_or_default()
            }
        };
        let note = Note {
            id: id.clone(),
            title: String::new(),
            body: String::new(),
            bookId: book_id.clone(),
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
        self.data.settings.lastBookId = book_id.clone();
        let next_view = if matches!(self.view, View::Templates | View::Trash) {
            View::All
        } else if matches!(self.view, View::Tag(_) | View::Status(_) | View::Pinned)
            || !self.search.is_empty()
        {
            View::Notebook(book_id.clone())
        } else {
            self.view.clone()
        };
        self.view = next_view;
        self.search.clear();
        self.search_global = true;
        self.select_note(Some(id), window, cx);
        let title_focus = self.title_editor.read(cx).focus_handle_ref().clone();
        window.focus(&title_focus, cx);
        cx.notify();
    }

    fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        let new_pinned = if let Some(note) = self.selected_note_mut() {
            if note.deletedAt.is_none() {
                note.pinned = !note.pinned;
                note.updatedAt = now_ms();
                Some(note.pinned)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(pinned) = new_pinned {
            self.persist();
            cx.notify();
            self.push_toast(
                if pinned { "Pinned to top" } else { "Unpinned note" }.to_string(),
                ToastKind::Info,
                cx,
            );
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
        self.persist();
        self.select_note(Some(id), window, cx);
        self.push_toast("Note duplicated", ToastKind::Success, cx);
    }

    fn trash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = if self.selected_ids.is_empty() {
            self.selected_note_id.iter().cloned().collect()
        } else {
            self.selected_ids.clone()
        };
        self.trash_notes(ids, window, cx);
    }

    fn trash_notes(&mut self, ids: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        let id_set: HashSet<String> = ids
            .into_iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| &n.id == id && n.deletedAt.is_none() && !n.isTemplate)
            })
            .collect();
        if id_set.is_empty() {
            return;
        }
        let visible_before: Vec<String> = self
            .visible_notes()
            .iter()
            .map(|n| n.id.clone())
            .collect();
        let ts = now_ms();
        for note in &mut self.data.notes {
            if id_set.contains(&note.id) {
                note.deletedAt = Some(ts);
                note.trashedFromBookId = Some(note.bookId.clone());
                note.pinned = false;
                note.updatedAt = ts;
            }
        }
        let mut next_selected = self.selected_note_id.clone();
        let mut next_ids: Vec<String> = self
            .selected_ids
            .iter()
            .filter(|id| !id_set.contains(*id))
            .cloned()
            .collect();
        let mut selection_changed = false;
        if let Some(sel) = &self.selected_note_id
            && id_set.contains(sel)
        {
            selection_changed = true;
            let idx = visible_before.iter().position(|x| x == sel).unwrap_or(0);
            let candidates: Vec<String> = visible_before
                .into_iter()
                .filter(|x| !id_set.contains(x))
                .collect();
            let pick = if candidates.is_empty() {
                None
            } else {
                Some(candidates[idx.min(candidates.len() - 1)].clone())
            };
            next_selected = pick;
            next_ids = next_selected.iter().cloned().collect();
        }
        self.persist();
        if selection_changed {
            self.select_note(next_selected, window, cx);
        } else {
            if next_ids.is_empty() {
                next_ids = self.selected_note_id.iter().cloned().collect();
            }
            self.selected_ids = next_ids;
                cx.notify();
        }
        let count = id_set.len();
        let undo_ids: Vec<String> = id_set.iter().cloned().collect();
        self.push_toast_action(
            if count == 1 {
                "Moved note to Trash".to_string()
            } else {
                format!("Moved {count} notes to Trash")
            },
            ToastKind::Success,
            "Undo",
            ToastAction::UndoTrash { ids: undo_ids, ts },
            cx,
        );
    }

    fn restore_note(
        &mut self,
        id: &str,
        book_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore_notes(vec![id.to_string()], book_id, window, cx);
    }

    fn restore_notes(
        &mut self,
        ids: Vec<String>,
        book_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids
            .into_iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| &n.id == id && n.deletedAt.is_some())
            })
            .collect();
        if id_set.is_empty() {
            return;
        }
        let valid_books: HashSet<String> =
            self.data.notebooks.iter().map(|b| b.id.clone()).collect();
        let ts = now_ms();
        let mut restored_current = false;
        let current_id = self.selected_note_id.clone();
        for note in &mut self.data.notes {
            if !id_set.contains(&note.id) || note.deletedAt.is_none() {
                continue;
            }
            let fallback = note
                .trashedFromBookId
                .clone()
                .filter(|b| valid_books.contains(b))
                .or_else(|| valid_books.contains(&note.bookId).then(|| note.bookId.clone()))
                .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()));
            note.deletedAt = None;
            note.trashedFromBookId = None;
            if let Some(book) = book_id
                .clone()
                .filter(|b| valid_books.contains(b))
                .or(fallback)
            {
                note.bookId = book;
            }
            note.updatedAt = ts;
            if current_id.as_deref() == Some(note.id.as_str()) {
                restored_current = true;
            }
        }
        self.persist();
        if restored_current {
            let id = self.selected_note_id.clone();
            self.select_note(id, window, cx);
        } else {
            self.selected_ids = self
                .selected_ids
                .iter()
                .filter(|id| !id_set.contains(*id))
                .cloned()
                .collect();
            if self.selected_ids.is_empty() {
                self.selected_ids = self.selected_note_id.iter().cloned().collect();
            }
            cx.notify();
        }
        self.push_toast(
            if id_set.len() == 1 {
                "Note restored".to_string()
            } else {
                format!("{} notes restored", id_set.len())
            },
            ToastKind::Success,
            cx,
        );
    }

    fn delete_forever(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_notes_forever(vec![id.to_string()], window, cx);
    }

    fn delete_notes_forever(
        &mut self,
        ids: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids.into_iter().collect();
        let count = id_set.len();
        self.data.notes.retain(|n| !id_set.contains(&n.id));
        self.persist();
        let selected_removed = self
            .selected_note_id
            .as_ref()
            .map(|id| id_set.contains(id))
            .unwrap_or(false);
        if selected_removed {
            self.selected_note_id = None;
            self.selected_ids.clear();
            let next = self.visible_notes().first().map(|n| n.id.clone());
            self.select_note(next, window, cx);
        } else {
            self.selected_ids = self
                .selected_ids
                .iter()
                .filter(|id| !id_set.contains(*id))
                .cloned()
                .collect();
            if self.selected_ids.is_empty() {
                self.selected_ids = self.selected_note_id.iter().cloned().collect();
            }
            cx.notify();
        }
        self.push_toast(
            if count == 1 {
                "Note deleted permanently".to_string()
            } else {
                format!("{count} notes deleted permanently")
            },
            ToastKind::Info,
            cx,
        );
    }

    fn empty_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .map(|n| n.id.clone())
            .collect();
        self.delete_notes_forever(ids, window, cx);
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
        let parsed = search::parse_query(&self.search);
        let has_query = !parsed.empty;
        let ctx = search::QueryContext {
            notebooks: &self.data.notebooks,
            tags: &self.data.tags,
        };
        let tree_ids: Option<HashSet<String>> = match &self.view {
            View::Notebook(id) => Some(search::notebook_tree_ids(&self.data.notebooks, id)),
            _ => None,
        };
        let mut notes: Vec<&Note> = if matches!(self.view, View::Templates) {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && n.isTemplate)
                .collect()
        } else if matches!(self.view, View::Trash) {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                .collect()
        } else if self.search_global && has_query {
            self.data
                .notes
                .iter()
                .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
                .collect()
        } else {
            self.data
                .notes
                .iter()
                .filter(|n| {
                    if n.deletedAt.is_some() || n.isTemplate {
                        return false;
                    }
                    match &self.view {
                        View::All => true,
                        View::Pinned => n.pinned,
                        View::Notebook(_) => tree_ids
                            .as_ref()
                            .map(|s| s.contains(&n.bookId))
                            .unwrap_or(false),
                        View::Status(status) => &n.status == status,
                        View::Tag(id) => n.tags.contains(id),
                        View::Note(id) => &n.id == id,
                        _ => false,
                    }
                })
                .collect()
        };
        if has_query {
            notes.retain(|n| search::matches_query(n, &parsed, &ctx));
        }
        let scored: HashMap<String, i64> = if has_query {
            notes
                .iter()
                .map(|n| (n.id.clone(), search::score_note(n, &parsed)))
                .collect()
        } else {
            HashMap::new()
        };
        notes.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| {
                    if has_query {
                        scored
                            .get(&b.id)
                            .copied()
                            .unwrap_or(0)
                            .cmp(&scored.get(&a.id).copied().unwrap_or(0))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| match self.data.settings.sortOrder.as_str() {
                    "title" => {
                        let at = a.title.trim();
                        let bt = b.title.trim();
                        let at = if at.is_empty() { "Untitled" } else { at };
                        let bt = if bt.is_empty() { "Untitled" } else { bt };
                        at.to_lowercase().cmp(&bt.to_lowercase())
                    }
                    "created" => b.createdAt.cmp(&a.createdAt),
                    _ => b.updatedAt.cmp(&a.updatedAt),
                })
                .then_with(|| b.createdAt.cmp(&a.createdAt))
        });
        notes
    }

    fn current_highlight_terms(&self) -> Vec<String> {
        let parsed = search::parse_query(&self.search);
        if parsed.empty {
            Vec::new()
        } else {
            search::highlight_terms(&parsed)
        }
    }

    fn can_search_globally(&self) -> bool {
        !matches!(
            self.view,
            View::All | View::Templates | View::Trash
        )
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search.clear();
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    fn set_search(&mut self, value: String, cx: &mut Context<Self>) {
        self.search = value;
        self.selected_ids = self.selected_note_id.iter().cloned().collect();
        cx.notify();
    }

    fn search_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => {
                if !self.search.is_empty() {
                    self.clear_search(cx);
                } else {
                    let focus = self.body_editor.read(cx).focus_handle_ref().clone();
                    window.focus(&focus, cx);
                }
            }
            "enter" | "down" => {
                if let Some(id) = self.visible_notes().first().map(|n| n.id.clone()) {
                    self.select_note(Some(id), window, cx);
                }
            }
            "backspace" => {
                self.search.pop();
                self.selected_ids = self.selected_note_id.iter().cloned().collect();
                cx.notify();
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command && ks.key == "v" {
                    if let Some(text) =
                        cx.read_from_clipboard().and_then(|item| item.text())
                    {
                        let clean = text.replace(['\n', '\r'], " ");
                        self.search.push_str(&clean);
                        self.selected_ids = self.selected_note_id.iter().cloned().collect();
                        cx.notify();
                    }
                    return;
                }
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.search.push_str(text);
                    self.selected_ids = self.selected_note_id.iter().cloned().collect();
                    cx.notify();
                }
            }
        }
    }

    fn toggle_palette(&mut self, _: &TogglePalette, window: &mut Window, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        self.settings_open = false;
        if self.palette_open {
            self.close_palette(window, cx);
        } else {
            self.palette_open = true;
            self.palette_query.clear();
            self.palette_selected = 0;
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
        if self.dialog.is_some() {
            self.close_dialog(cx);
            changed = true;
        }
        if self.menu.is_some() {
            self.close_menu(cx);
            changed = true;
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
        if let Some(workspace) = self.data.settings.workspaceId.clone() {
            let in_tree = matches!(&view, View::Notebook(id) if self.notebook_in_tree(&workspace, id));
            if !in_tree {
                self.data.settings.workspaceId = None;
                self.persist();
            }
        }
        self.view = view;
        self.search.clear();
        self.search_global = matches!(self.view, View::All);
        if matches!(self.view, View::Templates) {
            self.selected_note_id = None;
            self.selected_ids.clear();
            self.load_note(None, window, cx);
            cx.notify();
            return;
        }
        let list = self.visible_notes();
        let keep = self
            .selected_note_id
            .as_ref()
            .filter(|id| list.iter().any(|n| &n.id == *id))
            .cloned();
        let next = keep.or_else(|| list.first().map(|n| n.id.clone()));
        self.select_note(next, window, cx);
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
                if self.palette_query.is_empty() {
                    self.close_palette(window, cx);
                } else {
                    self.palette_query.clear();
                    self.palette_selected = 0;
                    cx.notify();
                }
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
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let pl = px(6.0 + depth as f32 * 14.0);
        let id = format!("nb-{}", nb.id);
        let nb_menu_id = nb.id.clone();
        let view = View::Notebook(nb.id.clone());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let has_children = self
            .data
            .notebooks
            .iter()
            .any(|b| b.parentId.as_deref() == Some(nb.id.as_str()));
        let collapsed = self
            .data
            .settings
            .collapsedBooks
            .get(&nb.id)
            .copied()
            .unwrap_or(false);
        let mut row = div()
            .id(id)
            .pl(pl)
            .pr(px(8.))
            .h(px(28.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(6.))
            .bg(bg)
            .text_color(color)
            .hover(|s| s.bg(theme.hover()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button == MouseButton::Right {
                        this.open_notebook_context_menu(&nb_menu_id, event.position, window, cx);
                    }
                }),
            );
        if has_children {
            let nb_id = nb.id.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("nb-chevron-{}", nb.id)))
                    .size(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(theme.text_3())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover_strong()))
                    .child(
                        lucide(if collapsed {
                            LucideIcon::ChevronRight
                        } else {
                            LucideIcon::ChevronDown
                        })
                        .size(px(13.)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let next = !this
                            .data
                            .settings
                            .collapsedBooks
                            .get(&nb_id)
                            .copied()
                            .unwrap_or(false);
                        this.data.settings.collapsedBooks.insert(nb_id.clone(), next);
                        this.persist();
                        cx.notify();
                    })),
            );
        } else {
            row = row.child(div().w(px(16.)));
        }
        row.child(lucide(nb_icon(nb)).size(px(15.)).text_color(color))
            .child(div().flex_1().min_w(px(0.)).text_ellipsis().child(nb.name.clone()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
    }

    fn status_row(
        &self,
        status: &str,
        active: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("status-{}", status);
        let view = View::Status(status.to_string());
        let bg = if active {
            theme.active_neutral()
        } else {
            rgba(0x00000000)
        };
        let color = if active { theme.text() } else { theme.text_2() };
        let dot = status_color(&theme, status);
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
            .child(div().w(px(15.)).flex().items_center().justify_center().child(
                div().w(px(8.)).h(px(8.)).rounded_full().bg(dot),
            ))
            .child(div().flex_1().child(status_label(status).to_string()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn note_row(
        &self,
        note: &Note,
        terms: &[String],
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let in_trash = note.deletedAt.is_some();
        let title = if note.title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            note.title.clone()
        };
        let is_selected = self.selected_ids.contains(&note.id);
        let is_active = self.selected_note_id.as_deref() == Some(note.id.as_str());
        let multi = self.selected_ids.len() > 1;
        let bg = if is_selected {
            if is_active && multi {
                theme.accent_soft()
            } else {
                theme.active_neutral()
            }
        } else {
            rgba(0x00000000)
        };
        let border = if is_active && multi {
            Theme::alpha(theme.accent, 0.4)
        } else {
            rgba(0x00000000)
        };
        let id = format!("note-{}", note.id);
        let note_id = note.id.clone();
        let plain = preview::strip_markdown(&note.body);
        let snippet = if plain.is_empty() {
            String::new()
        } else if !terms.is_empty() {
            search::excerpt_around(&plain, terms, 62)
        } else {
            let total = plain.chars().count();
            if total > 156 {
                format!("{}…", plain.chars().take(156).collect::<String>().trim_end())
            } else {
                plain.clone()
            }
        };
        let highlight_bg = Theme::alpha(theme.warning, 0.32);

        let title_el: AnyElement = if terms.is_empty()
            || search::highlight_ranges(&title, terms).is_empty()
        {
            title.clone().into_any_element()
        } else {
            highlighted_text(&title, terms, highlight_bg).into_any_element()
        };

        let status_dot_sm = status_color(&theme, &note.status);
        let mut title_row = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .min_w(px(0.));
        if note.status != "none" {
            title_row = title_row.child(
                div()
                    .w(px(7.))
                    .h(px(7.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(status_dot_sm),
            );
        }
        if note.pinned && !in_trash {
            title_row = title_row.child(
                lucide(LucideIcon::Pin)
                    .size(px(12.))
                    .text_color(theme.accent_text()),
            );
        }
        title_row = title_row.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text())
                .text_ellipsis()
                .child(title_el),
        );

        let date_ts = if in_trash {
            note.deletedAt.unwrap_or(note.updatedAt)
        } else {
            note.updatedAt
        };
        let mut meta = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(5.))
            .gap_y(px(3.))
            .text_size(px(11.))
            .text_color(theme.text_3())
            .child(
                div()
                    .flex_shrink_0()
                    .child(format_list_date(date_ts)),
            );
        if in_trash {
            let book_id = note
                .trashedFromBookId
                .as_deref()
                .unwrap_or(&note.bookId);
            let label = notebook_path(&self.data, book_id);
            meta = meta.child(format!("· {label}"));
            if let Some(deleted) = note.deletedAt {
                meta = meta.child(format!("· deleted {}", format_list_date(deleted)));
            }
        }
        let mut shown_tags = 0usize;
        for tag_id in &note.tags {
            if shown_tags >= 3 {
                break;
            }
            if let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id) {
                shown_tags += 1;
                let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
                meta = meta.child(
                    div()
                        .h(px(17.))
                        .px(px(6.))
                        .rounded_full()
                        .bg(color)
                        .flex()
                        .items_center()
                        .max_w(px(92.))
                        .overflow_hidden()
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(0xFFFFFFFF))
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(tag.name.clone()),
                );
            }
        }
        if note.tags.len() > shown_tags {
            meta = meta.child(format!("+{}", note.tags.len() - shown_tags));
        }

        let mut card = div()
            .id(id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pl(px(11.))
            .pr(px(10.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .hover(|s| s.bg(theme.hover()))
            .child(title_row)
            .child(meta);
        if !snippet.is_empty() {
            let snippet_el: AnyElement = if terms.is_empty()
                || search::highlight_ranges(&snippet, terms).is_empty()
            {
                snippet.clone().into_any_element()
            } else {
                highlighted_text(&snippet, terms, highlight_bg).into_any_element()
            };
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_2())
                    .line_height(relative(1.5))
                    .child(snippet_el),
            );
        }
        let menu_note_id = note_id.clone();
        let card = card.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                if event.button == MouseButton::Right {
                    this.open_note_context_menu(&menu_note_id, event.position, window, cx);
                }
            }),
        );
        let click_note_id = note_id.clone();
        card.on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            let modifiers = event.modifiers();
            let additive = modifiers.platform || modifiers.control;
            let range = modifiers.shift;
            this.select_note_click(&click_note_id, additive, range, window, cx);
        }))
    }

    fn notebook_in_tree(&self, workspace_id: &str, notebook_id: &str) -> bool {
        if workspace_id == notebook_id {
            return true;
        }
        let mut current = Some(notebook_id.to_string());
        while let Some(id) = current {
            if id == workspace_id {
                return true;
            }
            current = self
                .data
                .notebooks
                .iter()
                .find(|b| b.id == id)
                .and_then(|b| b.parentId.clone());
        }
        false
    }

    fn open_workspace(&mut self, notebook_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.data.notebooks.iter().any(|b| b.id == notebook_id) {
            return;
        }
        self.data.settings.workspaceId = Some(notebook_id.clone());
        self.view = View::Notebook(notebook_id.clone());
        self.search.clear();
        self.search_global = false;
        let list = self.visible_notes();
        let first = list.first().map(|n| n.id.clone());
        self.selected_ids = first.iter().cloned().collect();
        self.selected_note_id = first.clone();
        self.load_note(first, window, cx);
        self.persist();
        let name = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == notebook_id)
            .map(|b| b.name.clone())
            .unwrap_or(notebook_id);
        self.push_toast(format!("Workspace: {name}"), ToastKind::Success, cx);
    }

    fn exit_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.workspaceId = None;
        self.set_view(View::All, window, cx);
        self.persist();
    }

    fn render_workspace_banner(&self, notebook: &data::Notebook, cx: &mut Context<Self>) -> Div {
        let theme = self.current_theme();
        let id = notebook.id.clone();
        let name = notebook.name.clone();
        let exit_id = SharedString::from(format!("workspace-exit-{id}"));
        div()
            .m(px(4.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(theme.accent_soft())
            .border_1()
            .border_color(theme.border_subtle())
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .id(SharedString::from(format!("workspace-open-{id}")))
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.set_view(View::Notebook(id.clone()), window, cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.accent_text())
                                    .child("WORKSPACE"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .text_ellipsis()
                                    .child(name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id(exit_id)
                            .size(px(20.))
                            .rounded(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(lucide(LucideIcon::X).size(px(12.)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.exit_workspace(window, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(theme.text_3())
                    .child("Click to open this workspace"),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let depths = notebook_depths(&self.data);
        let live_notes: Vec<&Note> = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .collect();
        let count_all = live_notes.len();
        let count_pinned = live_notes.iter().filter(|n| n.pinned).count();
        let count_templates = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && n.isTemplate)
            .count();
        let count_trash = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .count();
        let status_counts: Vec<usize> = STATUS_ORDER
            .iter()
            .map(|s| live_notes.iter().filter(|n| n.status == *s).count())
            .collect();
        let tag_counts: Vec<usize> = self
            .data
            .tags
            .iter()
            .map(|t| live_notes.iter().filter(|n| n.tags.contains(&t.id)).count())
            .collect();
        let book_counts: Vec<usize> = self
            .data
            .notebooks
            .iter()
            .map(|nb| {
                let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
                live_notes.iter().filter(|n| ids.contains(&n.bookId)).count()
            })
            .collect();
        let parent_for_new = match &self.view {
            View::Notebook(id) => Some(id.clone()),
            _ => None,
        };

        let mut nav = div()
            .id("sidebar-nav")
            .flex()
            .flex_col()
            .gap(px(2.))
            .p_2()
            .w(px(232.))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .flex_shrink_0()
            .bg(theme.sidebar())
            .border_r_1()
            .border_color(theme.border_subtle())
            .child(
                match self
                    .data
                    .settings
                    .workspaceId
                    .as_ref()
                    .and_then(|id| self.data.notebooks.iter().find(|b| &b.id == id))
                {
                    Some(notebook) => self.render_workspace_banner(notebook, cx),
                    None => div(),
                },
            )
            .child(self.nav_row(
                "All Notes",
                LucideIcon::BookOpen,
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
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3())
                    .child(div().child("NOTEBOOKS"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.))
                            .child(
                                div()
                                    .id("sidebar-search-notebook")
                                    .size(px(20.))
                                    .rounded(px(4.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::Search).size(px(13.)))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_palette_with_query("b ", window, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("sidebar-new-notebook")
                                    .size(px(20.))
                                    .rounded(px(4.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::Plus).size(px(13.)))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_dialog(
                                            DialogState::NewNotebook {
                                                parent_id: parent_for_new.clone(),
                                            },
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            );
        for (nb, depth, count) in self.visible_notebook_tree(&depths, &book_counts) {
            let active = matches!(&self.view, View::Notebook(id) if id == &nb.id);
            nav = nav.child(self.nb_row(nb, depth, active, count, cx));
        }
        nav = nav.child(
            div()
                .mt_2()
                .px_2()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_3())
                .child("STATUS"),
        );
        for (i, status) in STATUS_ORDER.iter().enumerate() {
            let active = matches!(&self.view, View::Status(s) if s == status);
            nav = nav.child(self.status_row(status, active, status_counts[i], cx));
        }
        nav = nav.child(
            div()
                .mt_2()
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_3())
                .child(div().child("TAGS"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(1.))
                        .child(
                            div()
                                .id("sidebar-search-tag")
                                .size(px(20.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(theme.text_3())
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                .child(lucide(LucideIcon::Search).size(px(13.)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_palette_with_query("t ", window, cx);
                                })),
                        )
                        .child(
                            div()
                                .id("sidebar-new-tag")
                                .size(px(20.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(theme.text_3())
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                .child(lucide(LucideIcon::Plus).size(px(13.)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_dialog(DialogState::NewTag, window, cx);
                                })),
                        ),
                ),
        );
        if self.data.tags.is_empty() {
            nav = nav.child(
                div()
                    .px_2()
                    .py(px(4.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child("No tags yet — add one from any note."),
            );
        } else {
            nav = nav.child(
                div().flex().flex_col().gap(px(2.)).children(
                    self.data.tags.iter().enumerate().map(|(i, t)| {
                        let active = matches!(&self.view, View::Tag(id) if id == &t.id);
                        self.tag_row(t, active, tag_counts[i], cx)
                    }),
                ),
            );
        }
        let footer = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(10.))
            .py(px(8.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .id("sidebar-save-status")
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(4.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child(lucide(LucideIcon::CircleCheck).size(px(13.)).text_color(theme.success()))
                    .child("Autosave on")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.persist();
                        this.push_toast("Workspace saved", ToastKind::Success, cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("sidebar-commands")
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .h(px(26.))
                            .px(px(7.))
                            .rounded(px(5.))
                            .text_size(px(11.5))
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(lucide(LucideIcon::Command).size(px(12.)))
                            .child("K")
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme.text_4())
                                    .child("Commands"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_palette_with_query("", window, cx);
                            })),
                    )
                    .child(
                        div()
                            .id("sidebar-settings")
                            .size(px(24.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(lucide(LucideIcon::Settings).size(px(15.)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_settings(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .id("sidebar-hide")
                            .size(px(24.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text_3())
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                            .child(lucide(LucideIcon::PanelLeftClose).size(px(15.)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.data.settings.sidebarVisible = false;
                                this.persist();
                                cx.notify();
                            })),
                    ),
            );
        let sidebar = div()
            .flex()
            .flex_col()
            .h_full()
            .w(px(232.))
            .flex_shrink_0()
            .bg(theme.sidebar())
            .child(nav)
            .child(footer);
        sidebar
    }

    fn visible_notebook_tree<'a>(
        &'a self,
        depths: &HashMap<String, usize>,
        counts: &'a [usize],
    ) -> Vec<(&'a data::Notebook, usize, usize)> {
        let mut out: Vec<(&data::Notebook, usize, usize)> = Vec::new();
        fn walk<'a>(
            data: &'a PersistedData,
            parent: Option<&str>,
            counts: &[usize],
            out: &mut Vec<(&'a data::Notebook, usize, usize)>,
        ) {
            for (idx, nb) in data.notebooks.iter().enumerate() {
                if nb.parentId.as_deref() != parent {
                    continue;
                }
                out.push((nb, 0, counts.get(idx).copied().unwrap_or(0)));
                if !data
                    .settings
                    .collapsedBooks
                    .get(&nb.id)
                    .copied()
                    .unwrap_or(false)
                {
                    walk(data, Some(nb.id.as_str()), counts, out);
                }
            }
        }
        let mut flat: Vec<(&data::Notebook, usize, usize)> = Vec::new();
        walk(&self.data, None, counts, &mut flat);
        for (nb, _, count) in flat {
            let depth = depths.get(&nb.id).copied().unwrap_or(0);
            out.push((nb, depth, count));
        }
        out
    }

    fn tag_row(
        &self,
        tag: &data::Tag,
        active: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = self.current_theme();
        let id = format!("tag-{}", tag.id);
        let tag_menu_id = tag.id.clone();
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
            .child(
                div()
                    .w(px(15.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().w(px(9.)).h(px(9.)).rounded_full().bg(dot_color)),
            )
            .child(div().flex_1().min_w(px(0.)).text_ellipsis().child(tag.name.clone()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child(format!("{count}")),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button == MouseButton::Right {
                        this.open_tag_context_menu(&tag_menu_id, event.position, window, cx);
                    }
                }),
            )
    }

    fn render_templates_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        let entries = self.template_entries();
        let query = self.search.trim().to_lowercase();
        let filtered: Vec<&templates::TemplateEntry> = entries
            .iter()
            .filter(|entry| {
                query.is_empty()
                    || entry.name.to_lowercase().contains(&query)
                    || entry.description.to_lowercase().contains(&query)
                    || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect();
        let mut rows: Vec<AnyElement> = Vec::new();
        if filtered.is_empty() {
            rows.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(48.))
                    .px(px(22.))
                    .text_center()
                    .text_size(px(12.5))
                    .text_color(theme.text_3())
                    .child(lucide(LucideIcon::LayoutTemplate).size(px(22.)))
                    .child(if query.is_empty() {
                        "No templates yet — open a note’s menu and choose “Use Template…” to build one."
                    } else {
                        "No templates match your search."
                    })
                    .into_any_element(),
            );
        }
        for entry in &filtered {
            let key = entry.key.clone();
            let menu_key = key.clone();
            let is_custom = entry.kind == "custom";
            let card_note_id = entry.note_id.clone();
            let card_selected = self.view == View::Templates
                && card_note_id.as_deref() == self.selected_note_id.as_deref();
            let name = entry.name.clone();
            let description = entry.description.clone();
            let meta = format!(
                "{} · {} · {}",
                entry.category,
                status_label(&entry.status),
                entry.tags.join(", ")
            );
            rows.push(
                div()
                    .id(SharedString::from(format!("template-card-{}", entry.key)))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .px(px(10.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .bg(if card_selected {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(|s| s.bg(theme.hover()))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if is_custom {
                            if let Some(note_id) = card_note_id.clone() {
                                this.selected_ids = vec![note_id.clone()];
                                this.selected_note_id = Some(note_id.clone());
                                this.view = View::Templates;
                                this.load_note(Some(note_id), window, cx);
                                cx.notify();
                                return;
                            }
                        }
                        this.create_note_from_template_key(&key, window, cx);
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                            if event.button == MouseButton::Right {
                                this.open_template_context_menu(&menu_key, event.position, window, cx);
                            }
                        }),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text())
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_3())
                            .child(meta),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.45))
                            .text_color(theme.text_2())
                            .child(if description.chars().count() > 160 {
                                format!("{}…", description.chars().take(160).collect::<String>())
                            } else {
                                description
                            }),
                    )
                    .into_any_element(),
            );
        }
        div()
            .w(px(318.))
            .h_full()
            .flex_shrink_0()
            .bg(theme.list())
            .border_r_1()
            .border_color(theme.border_subtle())
            .flex_col()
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
                            .child("Templates"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme.text_3())
                                    .child(format!("{} templates", filtered.len())),
                            )
                            .child(
                                div()
                                    .id("templates-new-template")
                                    .size(px(22.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::Plus).size(px(13.)))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.create_empty_template(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .id("template-list-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(8.))
                    .py(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .children(rows),
            )
            .child(
                div()
                    .flex_none()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .px(px(14.))
                    .border_t_1()
                    .border_color(theme.border_subtle())
                    .text_size(px(11.))
                    .text_color(theme.text_3())
                    .child("Click a custom template to edit it · click a built-in to create a note"),
            )
            .into_any_element()
    }

    fn render_list(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if matches!(self.view, View::Templates) {
            return self.render_templates_list(cx);
        }
        let theme = self.current_theme();
        let notes = self.visible_notes();
        let count = notes.len();
        let in_trash = matches!(self.view, View::Trash);
        let title = self.view.title(&self.data);
        let has_query = !self.search.trim().is_empty();
        let search_focused = self.search_focus.is_focused(window);
        let can_global = self.can_search_globally();
        let terms = self.current_highlight_terms();
        let multi = self.selected_ids.len() > 1;

        let mut panel = div()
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
                            .min_w(px(0.))
                            .text_ellipsis()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text())
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .child(
                                if !self.data.settings.sidebarVisible {
                                    div()
                                        .id("show-sidebar-btn")
                                        .size(px(28.))
                                        .rounded(px(6.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_color(theme.text_2())
                                        .hover(|s| s.bg(theme.hover()))
                                        .cursor_pointer()
                                        .child(lucide(LucideIcon::PanelLeftOpen).size(px(16.)))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.data.settings.sidebarVisible = true;
                                            this.persist();
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                },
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
                                    .cursor_pointer()
                                    .child(lucide(LucideIcon::SquarePen).size(px(17.)))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.create_note(window, cx);
                                    })),
                            ),
                    ),
            );

        // Search box.
        let mut search_wrap = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(10.))
            .pb(px(8.));
        let mut search_box = div()
            .id("search-box")
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::search_key_down))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.search_focus, cx);
                cx.notify();
            }))
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(30.))
            .px(px(8.))
            .pl(px(9.))
            .rounded(px(7.))
            .bg(theme.input())
            .border_1()
            .border_color(if search_focused {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .child(
                lucide(LucideIcon::Search)
                    .size(px(14.))
                    .flex_shrink_0()
                    .text_color(theme.text_3()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(12.5))
                    .text_color(if has_query {
                        theme.text()
                    } else {
                        theme.text_3()
                    })
                    .child(if has_query {
                        self.search.clone()
                    } else if in_trash {
                        "Filter trash".to_string()
                    } else {
                        "Filter".to_string()
                    }),
            );
        if has_query {
            search_box = search_box.child(
                div()
                    .id("search-clear")
                    .size(px(18.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(LucideIcon::X).size(px(13.)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_search(String::new(), cx);
                        window.focus(&this.search_focus, cx);
                    })),
            );
        }
        search_wrap = search_wrap.child(search_box);

        if can_global && has_query {
            let scope_label = if self.search_global {
                "All notes".to_string()
            } else {
                title.clone()
            };
            search_wrap = search_wrap.child(
                div()
                    .id("scope-chip")
                    .self_start()
                    .max_w_full()
                    .h(px(20.))
                    .px(px(7.))
                    .rounded(px(5.))
                    .bg(if self.search_global {
                        theme.accent_soft()
                    } else {
                        theme.hover()
                    })
                    .border_1()
                    .border_color(theme.border_subtle())
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if self.search_global {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .child(scope_label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.search_global = !this.search_global;
                        cx.notify();
                    })),
            );
        }

        let last_token = self
            .search
            .trim()
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        let suggestions: Vec<&str> = if has_query && !last_token.contains(':') {
            ["book:", "tag:", "status:", "title:", "body:"]
                .into_iter()
                .filter(|s| !self.search.contains(s))
                .collect()
        } else {
            Vec::new()
        };
        if has_query && !suggestions.is_empty() {
            let mut hints = div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(theme.text_3())
                        .child("Qualifiers"),
                );
            for (i, s) in suggestions.iter().enumerate() {
                let prefix = s.to_string();
                hints = hints.child(
                    div()
                        .id(("qualifier-chip", i))
                        .h(px(20.))
                        .px(px(6.))
                        .rounded(px(5.))
                        .bg(theme.hover())
                        .font_family("Menlo")
                        .text_size(px(10.5))
                        .text_color(theme.text_2())
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(|st| st.bg(theme.hover_strong()).text_color(theme.text()))
                        .child(prefix.clone())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let trimmed = this.search.trim_end().to_string();
                            let next = if trimmed.is_empty() {
                                prefix.clone()
                            } else {
                                format!("{trimmed} {prefix}")
                            };
                            this.set_search(next, cx);
                            window.focus(&this.search_focus, cx);
                        })),
                );
            }
            search_wrap = search_wrap.child(hints);
        }
        panel = panel.child(search_wrap);

        // Multi-select bulk bar.
        if multi {
            let ids = self.selected_ids.clone();
            let mut bulk = div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(3.))
                .mx(px(10.))
                .mb(px(6.))
                .p(px(4.))
                .pl(px(10.))
                .rounded(px(7.))
                .bg(theme.accent_soft())
                .border_1()
                .border_color(Theme::alpha(theme.accent, 0.24))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.accent_text())
                        .child(format!("{} selected", ids.len())),
                );
            if in_trash {
                let ids_restore = ids.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-restore",
                        "Restore",
                        LucideIcon::RotateCcw,
                        false,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.restore_notes(ids_restore.clone(), None, window, cx);
                        }),
                        cx,
                    ),
                );
                let ids_delete = ids.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-delete",
                        "Delete…",
                        LucideIcon::Trash2,
                        true,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.open_dialog(
                                DialogState::DeleteForever { ids: ids_delete.clone() },
                                window,
                                cx,
                            );
                        }),
                        cx,
                    ),
                );
            } else {
                let ids_trash = ids
                    .iter()
                    .filter(|id| {
                        self.data.notes.iter().any(|n| {
                            &n.id == *id && n.deletedAt.is_none() && !n.isTemplate
                        })
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                let ids_move = ids_trash.clone();
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-move",
                        "Move",
                        LucideIcon::FolderInput,
                        false,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.open_dialog(
                                DialogState::MoveNotes {
                                    ids: ids_move.clone(),
                                    mode: MoveMode::Move,
                                },
                                window,
                                cx,
                            );
                        }),
                        cx,
                    ),
                );
                bulk = bulk.child(
                    self.list_action_button(
                        "bulk-trash",
                        "Trash",
                        LucideIcon::Trash2,
                        true,
                        &theme,
                        Box::new(move |this, window, cx| {
                            this.trash_notes(ids_trash.clone(), window, cx);
                        }),
                        cx,
                    ),
                );
            }
            bulk = bulk.child(
                div()
                    .id("bulk-clear")
                    .size(px(24.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(theme.text_3())
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(LucideIcon::X).size(px(13.)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clear_multi_selection(cx);
                    })),
            );
            panel = panel.child(bulk);
        }

        // Trash toolbar.
        if in_trash && count > 0 && !multi {
            panel = panel.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(14.))
                    .pb(px(8.))
                    .text_size(px(11.5))
                    .text_color(theme.text_3())
                    .child(format!("{count} in Trash"))
                    .child(
                        div()
                            .id("empty-trash")
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.danger_text())
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child("Empty Trash…")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_dialog(DialogState::EmptyTrash, window, cx);
                                cx.notify();
                            })),
                    ),
            );
        }

        // List rows / empty state.
        let mut rows: Vec<AnyElement> = notes
            .iter()
            .map(|n| self.note_row(n, &terms, cx).into_any_element())
            .collect();
        if rows.is_empty() {
            rows.push(self.render_list_empty(&title, has_query, in_trash, can_global, cx));
        }
        panel = panel.child(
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
                .children(rows),
        );

        // Footer.
        let mut footer_text = if in_trash {
            format!("{count} in Trash")
        } else {
            format!("{count} note{}", if count == 1 { "" } else { "s" })
        };
        if has_query && can_global && self.search_global {
            footer_text.push_str(" · all notebooks");
        }
        panel = panel.child(
            div()
                .flex_none()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .px(px(14.))
                .border_t_1()
                .border_color(theme.border_subtle())
                .text_size(px(11.))
                .text_color(theme.text_3())
                .overflow_hidden()
                .whitespace_nowrap()
                .child(footer_text)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(lucide(LucideIcon::Star).size(px(11.)))
                        .child("pinned on top"),
                ),
        );

        panel.into_any_element()
    }

    fn list_action_button(
        &self,
        id: &'static str,
        label: &str,
        icon: LucideIcon,
        danger: bool,
        theme: &Theme,
        action: Box<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .h(px(24.))
            .px(px(7.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if danger {
                theme.danger_text()
            } else {
                theme.text_2()
            })
            .cursor_pointer()
            .hover(|s| {
                if danger {
                    s.bg(theme.danger_soft())
                } else {
                    s.bg(theme.hover()).text_color(theme.text())
                }
            })
            .child(lucide(icon).size(px(13.)))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _, window, cx| {
                action(this, window, cx);
            }))
    }

    fn render_list_empty(
        &self,
        title: &str,
        has_query: bool,
        in_trash: bool,
        can_global: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.current_theme();
        if has_query {
            let mut block = div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .gap(px(6.))
                .pt(px(46.))
                .pb(px(24.))
                .px(px(22.))
                .text_color(theme.text_3())
                .text_size(px(12.5))
                .child(
                    lucide(LucideIcon::Search)
                        .size(px(22.))
                        .text_color(theme.text_3()),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("No notes match your search"),
                );
            if can_global && !self.search_global {
                block = block
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.5))
                            .child(format!("You are only searching in {title}.")),
                    )
                    .child(
                        div()
                            .id("search-all-notes")
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.accent_text())
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child("Search all notes instead")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.search_global = true;
                                cx.notify();
                            })),
                    );
            } else {
                block = block.child(
                    div()
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .child("Try fewer words, or remove a qualifier such as book: or tag:."),
                );
            }
            return block.into_any_element();
        }
        if in_trash {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .gap(px(6.))
                .pt(px(46.))
                .pb(px(24.))
                .px(px(22.))
                .text_color(theme.text_3())
                .text_size(px(12.5))
                .child(lucide(LucideIcon::Trash2).size(px(22.)))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("Trash is empty"),
                )
                .child(
                    div()
                        .line_height(relative(1.5))
                        .child("Notes you move to Trash stay here until you delete them permanently."),
                )
                .into_any_element();
        }
        let hint = match &self.view {
            View::Pinned => "Pin important notes to keep them at the top of this list.".to_string(),
            View::Tag(_) => "Add this tag to notes to collect them here.".to_string(),
            View::Status(status) => {
                format!("Set a note’s status to “{}” to see it here.", status_label(status))
            }
            _ => "Create your first note in this notebook.".to_string(),
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap(px(6.))
            .pt(px(46.))
            .pb(px(24.))
            .px(px(22.))
            .text_color(theme.text_3())
            .text_size(px(12.5))
            .child(lucide(LucideIcon::FileText).size(px(22.)))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text())
                    .child("No notes here yet"),
            )
            .child(div().line_height(relative(1.5)).child(hint))
            .child(
                div()
                    .id("list-empty-new-note")
                    .mt(px(6.))
                    .h(px(28.))
                    .px(px(11.))
                    .rounded(px(6.))
                    .bg(theme.accent())
                    .text_color(theme.accent_contrast())
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child(lucide(LucideIcon::SquarePen).size(px(14.)))
                    .child("New Note")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.create_note(window, cx);
                    })),
            )
            .into_any_element()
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

    fn render_math_block(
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
                        this.open_dialog(
                            DialogState::MoveNotes {
                                ids: vec![note_id_restore.clone()],
                                mode: MoveMode::Restore,
                            },
                            window,
                            cx,
                        );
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
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_dialog(DialogState::DeleteForever { ids: vec![note_id_confirm.clone()] }, window, cx);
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
                    |this, window, cx| this.open_link_picker(window, cx),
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
        let note_id = note.id.clone();
        let more_id = note_id.clone();
        let book_menu_id = note_id.clone();
        let status_menu_id = note_id.clone();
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
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.open_note_more_menu(&more_id, event.position(), window, cx);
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
                    .child(lucide(LucideIcon::ChevronDown).size(px(12.)).text_color(theme.text_3()))
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_notebook_meta_menu(&book_menu_id, event.position(), window, cx);
                    })),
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
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_status_menu(&status_menu_id, event.position(), window, cx);
                    })),
            );
            meta_row = meta_row.child(self.render_tag_editor(&note, &theme, cx));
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
        let back_button = div()
            .id(SharedString::from("editor-history-back"))
            .size(px(22.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_3())
            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
            .child(lucide(LucideIcon::ChevronLeft).size(px(14.)))
            .on_click(cx.listener(|this, _event, window, cx| {
                this.navigate_history(false, window, cx);
            }));
        let forward_button = div()
            .id(SharedString::from("editor-history-forward"))
            .size(px(22.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_3())
            .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
            .child(lucide(LucideIcon::ChevronRight).size(px(14.)))
            .on_click(cx.listener(|this, _event, window, cx| {
                this.navigate_history(true, window, cx);
            }));
        status = status
            .child(back_button)
            .child(forward_button)
            .child(div().flex_1())
            .child(format!("{words} {}", if words == 1 { "word" } else { "words" }))
            .child(format!("{chars} chars"));
        section = section.child(status);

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

    fn note_title_for(&self, id: &str) -> String {
        self.data
            .notes
            .iter()
            .find(|n| &n.id == id)
            .map(|n| {
                if n.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    n.title.clone()
                }
            })
            .unwrap_or_else(|| "Deleted note".into())
    }

    fn books_flat(&self) -> Vec<(usize, &data::Notebook)> {
        let depths = notebook_depths(&self.data);
        self.data
            .notebooks
            .iter()
            .map(|nb| (depths.get(&nb.id).copied().unwrap_or(0), nb))
            .collect()
    }

    fn new_book_id(&self) -> String {
        let base = format!("book-{}", now_ms());
        let mut id = base.clone();
        let mut n = 1;
        while self.data.notebooks.iter().any(|b| b.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    fn new_tag_id(&self) -> String {
        let base = format!("tag-{}", now_ms());
        let mut id = base.clone();
        let mut n = 1;
        while self.data.tags.iter().any(|t| t.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    fn push_toast(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        cx: &mut Context<Self>,
    ) {
        self.push_toast_action_inner(message, kind, None, 4000, cx);
    }

    fn push_toast_action(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        label: impl Into<String>,
        action: ToastAction,
        cx: &mut Context<Self>,
    ) {
        self.push_toast_action_inner(message, kind, Some((label.into(), action)), 5000, cx);
    }

    fn push_toast_action_inner(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        action: Option<(String, ToastAction)>,
        duration: u64,
        cx: &mut Context<Self>,
    ) {
        let id = {
            self.toast_counter += 1;
            self.toast_counter
        };
        self.toasts.push(Toast {
            id,
            message: message.into(),
            kind,
            action,
        });
        while self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(duration))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();
    }

    fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    fn run_toast_action(
        &mut self,
        action: ToastAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ToastAction::UndoTrash { ids, ts } => self.undo_trash(ids, ts, window, cx),
        }
    }

    fn undo_trash(
        &mut self,
        ids: Vec<String>,
        ts: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids.into_iter().collect();
        let valid_books: HashSet<String> =
            self.data.notebooks.iter().map(|b| b.id.clone()).collect();
        let mut restored = 0usize;
        for note in &mut self.data.notes {
            if !id_set.contains(&note.id) || note.deletedAt != Some(ts) {
                continue;
            }
            let previous = note.trashedFromBookId.clone();
            note.deletedAt = None;
            note.trashedFromBookId = None;
            if let Some(book) = previous.filter(|b| valid_books.contains(b)) {
                note.bookId = book;
            }
            note.updatedAt = now_ms();
            restored += 1;
        }
        if restored > 0 {
            self.persist();
            self.reconcile_selection(window, cx);
            self.push_toast("Restored from Trash", ToastKind::Success, cx);
        }
    }

    fn create_notebook(
        &mut self,
        name: &str,
        parent_id: Option<String>,
        icon: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let clean = name.trim();
        if clean.is_empty() {
            return None;
        }
        let valid_parent = parent_id.filter(|p| self.data.notebooks.iter().any(|b| &b.id == p));
        let id = self.new_book_id();
        let ts = now_ms();
        self.data.notebooks.push(data::Notebook {
            id: id.clone(),
            name: clean.to_string(),
            parentId: valid_parent.clone(),
            icon: if icon.is_empty() { "notebook".into() } else { icon.to_string() },
            createdAt: ts,
        });
        self.data.settings.lastBookId = id.clone();
        if let Some(parent) = &valid_parent {
            self.data.settings.collapsedBooks.insert(parent.clone(), false);
        }
        self.view = View::Notebook(id.clone());
        self.search.clear();
        self.search_global = true;
        self.select_note(None, window, cx);
        self.persist();
        Some(id)
    }

    fn rename_notebook(&mut self, id: &str, name: &str, icon: &str) -> bool {
        let Some(nb) = self.data.notebooks.iter_mut().find(|b| &b.id == id) else {
            return false;
        };
        let clean = name.trim();
        if !clean.is_empty() {
            nb.name = clean.to_string();
        }
        if !icon.is_empty() {
            nb.icon = icon.to_string();
        }
        self.persist();
        true
    }

    fn delete_notebook(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == id).cloned() else {
            return false;
        };
        let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
        let remaining: Vec<&data::Notebook> = self
            .data
            .notebooks
            .iter()
            .filter(|b| !ids.contains(&b.id))
            .collect();
        let fallback: Option<String> = nb
            .parentId
            .as_deref()
            .filter(|p| remaining.iter().any(|b| b.id == *p))
            .map(|p| p.to_string())
            .or_else(|| remaining.iter().find(|b| b.parentId.is_none()).map(|b| b.id.clone()))
            .or_else(|| remaining.first().map(|b| b.id.clone()));
        let Some(fallback) = fallback else {
            self.push_toast("At least one notebook is required", ToastKind::Error, cx);
            return false;
        };
        let fallback_name = self
            .data
            .notebooks
            .iter()
            .find(|b| b.id == fallback)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "notebook".into());
        let moved_notes = self
            .data
            .notes
            .iter()
            .filter(|n| !n.isTemplate && ids.contains(&n.bookId))
            .count();
        let mut collapsed = self.data.settings.collapsedBooks.clone();
        for del in &ids {
            collapsed.remove(del);
        }
        for note in &mut self.data.notes {
            if ids.contains(&note.bookId) && !note.isTemplate {
                note.bookId = fallback.clone();
            }
            if let Some(previous) = &note.trashedFromBookId
                && ids.contains(previous)
            {
                note.trashedFromBookId = Some(fallback.clone());
            }
        }
        self.data.notebooks.retain(|b| !ids.contains(&b.id));
        self.data.settings.collapsedBooks = collapsed;
        self.data.settings.lastBookId = fallback.clone();
        if matches!(&self.view, View::Notebook(v) if ids.contains(v)) {
            self.view = View::Notebook(fallback.clone());
        }
        self.search.clear();
        self.persist();
        self.reconcile_selection(window, cx);
        self.push_toast(
            format!(
                "Deleted notebook “{}” · {} moved to {fallback_name}",
                nb.name,
                if moved_notes == 1 {
                    "1 note".to_string()
                } else {
                    format!("{moved_notes} notes")
                },
            ),
            ToastKind::Info,
            cx,
        );
        true
    }

    fn create_tag(&mut self, name: &str, color: &str) -> Option<String> {
        let clean = clean_tag_name(name);
        if clean.is_empty() {
            return None;
        }
        if self
            .data
            .tags
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&clean))
        {
            return None;
        }
        let id = self.new_tag_id();
        let color = if color.is_empty() {
            TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string()
        } else {
            color.to_string()
        };
        self.data.tags.push(data::Tag {
            id: id.clone(),
            name: clean,
            color,
        });
        self.persist();
        Some(id)
    }

    fn add_tag_to_note(&mut self, note_id: &str, name_or_id: &str) -> Option<String> {
        let cleaned = name_or_id.trim().trim_start_matches('#');
        if cleaned.is_empty() {
            return None;
        }
        let existing = self
            .data
            .tags
            .iter()
            .find(|t| t.id == cleaned || t.name.eq_ignore_ascii_case(cleaned))
            .map(|t| t.id.clone());
        let tag_id = match existing {
            Some(id) => id,
            None => {
                let id = self.new_tag_id();
                let color = TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string();
                self.data.tags.push(data::Tag {
                    id: id.clone(),
                    name: cleaned.to_string(),
                    color,
                });
                id
            }
        };
        let mut changed = false;
        if let Some(note) = self
            .data
            .notes
            .iter_mut()
            .find(|n| n.id == note_id && n.deletedAt.is_none())
            && !note.tags.contains(&tag_id)
        {
            note.tags.push(tag_id.clone());
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
        }
        Some(tag_id)
    }

    fn remove_tag_from_note(
        &mut self,
        note_id: &str,
        tag_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut changed = false;
        if let Some(note) = self
            .data
            .notes
            .iter_mut()
            .find(|n| &n.id == note_id && n.tags.iter().any(|t| t == tag_id))
        {
            note.tags.retain(|t| t != tag_id);
            note.updatedAt = now_ms();
            changed = true;
        }
        if changed {
            self.persist();
            self.reconcile_selection(window, cx);
        }
    }

    fn rename_tag(&mut self, id: &str, name: &str) -> bool {
        let clean = clean_tag_name(name);
        if clean.is_empty() {
            return false;
        }
        if self
            .data
            .tags
            .iter()
            .any(|t| t.id != id && t.name.eq_ignore_ascii_case(&clean))
        {
            return false;
        }
        if let Some(tag) = self.data.tags.iter_mut().find(|t| &t.id == id) {
            tag.name = clean;
            self.persist();
            true
        } else {
            false
        }
    }

    fn set_tag_color(&mut self, id: &str, color: &str, cx: &mut Context<Self>) {
        if let Some(tag) = self.data.tags.iter_mut().find(|t| &t.id == id) {
            tag.color = color.to_string();
            self.persist();
            cx.notify();
        }
    }

    fn delete_tag(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tag) = self.data.tags.iter().find(|t| &t.id == id).cloned() else {
            return;
        };
        self.data.tags.retain(|t| &t.id != id);
        for note in &mut self.data.notes {
            if note.tags.iter().any(|t| t == id) {
                note.tags.retain(|t| t != id);
            }
        }
        if matches!(&self.view, View::Tag(v) if v == id) {
            self.view = View::All;
            self.search.clear();
            self.search_global = true;
        }
        self.persist();
        self.reconcile_selection(window, cx);
        self.push_toast(format!("Tag “{}” deleted", tag.name), ToastKind::Info, cx);
    }

    fn move_notes_to_book(
        &mut self,
        ids: Vec<String>,
        book_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id_set: HashSet<String> = ids
            .into_iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| &n.id == id && n.deletedAt.is_none() && !n.isTemplate)
            })
            .collect();
        if id_set.is_empty() {
            return;
        }
        let ts = now_ms();
        for note in &mut self.data.notes {
            if id_set.contains(&note.id) {
                note.bookId = book_id.to_string();
                note.updatedAt = ts;
            }
        }
        self.data.settings.lastBookId = book_id.to_string();
        self.persist();
        self.reconcile_selection(window, cx);
        let name = self
            .data
            .notebooks
            .iter()
            .find(|b| &b.id == book_id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "notebook".into());
        self.push_toast(
            if id_set.len() == 1 {
                format!("Moved to {name}")
            } else {
                format!("Moved {} notes to {name}", id_set.len())
            },
            ToastKind::Success,
            cx,
        );
    }

    fn open_dialog(
        &mut self,
        state: DialogState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.link_picker_open = false;
        let (name, icon, color, target) = match &state {
            DialogState::NewNotebook { .. } => {
                (String::new(), "notebook".to_string(), String::new(), String::new())
            }
            DialogState::RenameNotebook { id } => {
                let nb = self.data.notebooks.iter().find(|b| &b.id == id);
                (
                    nb.map(|b| b.name.clone()).unwrap_or_default(),
                    nb.map(|b| b.icon.clone()).unwrap_or_else(|| "notebook".into()),
                    String::new(),
                    String::new(),
                )
            }
            DialogState::NewTag => (
                String::new(),
                String::new(),
                TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string(),
                String::new(),
            ),
            DialogState::RenameTag { id } => {
                let tag = self.data.tags.iter().find(|t| &t.id == id);
                (
                    tag.map(|t| t.name.clone()).unwrap_or_default(),
                    String::new(),
                    tag.map(|t| t.color.clone()).unwrap_or_else(|| TAG_COLORS[0].1.to_string()),
                    String::new(),
                )
            }
            DialogState::DeleteNotebook { id } => {
                let nb = self.data.notebooks.iter().find(|b| &b.id == id);
                (
                    nb.map(|b| b.name.clone()).unwrap_or_default(),
                    nb.map(|b| b.icon.clone()).unwrap_or_else(|| "notebook".into()),
                    String::new(),
                    String::new(),
                )
            }
            DialogState::DeleteTag { id } => {
                let tag = self.data.tags.iter().find(|t| &t.id == id);
                (
                    tag.map(|t| t.name.clone()).unwrap_or_default(),
                    String::new(),
                    tag.map(|t| t.color.clone()).unwrap_or_else(|| TAG_COLORS[0].1.to_string()),
                    String::new(),
                )
            }
            DialogState::EmptyTrash | DialogState::ResetDemo => (String::new(), String::new(), String::new(), String::new()),
            DialogState::ImportBackup { .. } => (String::new(), String::new(), String::new(), String::new()),
            DialogState::DeleteForever { .. } => {
                (String::new(), String::new(), String::new(), String::new())
            }
            DialogState::MoveNotes { ids, mode } => {
                let first = ids.first();
                let fallback_book = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| b.id == self.data.settings.lastBookId)
                    .map(|b| b.id.clone())
                    .or_else(|| self.data.notebooks.first().map(|b| b.id.clone()))
                    .unwrap_or_default();
                let target = if *mode == MoveMode::Restore {
                    first
                        .and_then(|id| {
                            self.data
                                .notes
                                .iter()
                                .find(|n| &n.id == id)
                                .and_then(|n| n.trashedFromBookId.clone())
                        })
                        .filter(|b| self.data.notebooks.iter().any(|nb| &nb.id == b))
                        .unwrap_or_else(|| fallback_book.clone())
                } else {
                    first
                        .and_then(|id| {
                            self.data
                                .notes
                                .iter()
                                .find(|n| &n.id == id)
                                .map(|n| n.bookId.clone())
                        })
                        .filter(|b| self.data.notebooks.iter().any(|nb| &nb.id == b))
                        .unwrap_or_else(|| fallback_book.clone())
                };
                let _ = target.clone();
                (String::new(), String::new(), String::new(), target)
            }
        };
        self.settings_open = false;
        self.dialog = Some(state);
        self.dialog_name = name;
        self.dialog_icon = icon;
        self.dialog_color = color;
        self.dialog_target = target;
        self.dialog_error = None;
        self.dialog_all_selected = matches!(
            &self.dialog,
            Some(DialogState::RenameNotebook { .. }) | Some(DialogState::RenameTag { .. })
        );
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.dialog_error = None;
        cx.notify();
    }

    fn dialog_submit_enabled(&self) -> bool {
        match &self.dialog {
            Some(DialogState::NewNotebook { .. }) | Some(DialogState::RenameNotebook { .. }) => {
                !self.dialog_name.trim().is_empty()
            }
            Some(DialogState::NewTag) | Some(DialogState::RenameTag { .. }) => {
                !clean_tag_name(&self.dialog_name).is_empty()
            }
            Some(DialogState::DeleteForever { ids }) => !ids.is_empty(),
            Some(DialogState::MoveNotes { ids, .. }) => !ids.is_empty() && !self.dialog_target.is_empty(),
            _ => true,
        }
    }

    fn dialog_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => {
                self.close_dialog(cx);
            }
            "enter" => {
                if self.dialog_submit_enabled() {
                    self.submit_dialog(window, cx);
                }
            }
            "backspace" => {
                if self.dialog_all_selected {
                    self.dialog_name.clear();
                    self.dialog_all_selected = false;
                } else {
                    self.dialog_name.pop();
                }
                self.dialog_error = None;
                cx.notify();
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command && ks.key == "a" {
                    self.dialog_all_selected = true;
                    cx.notify();
                    return;
                }
                if command && ks.key == "v" {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let clean = text.replace(['\n', '\r'], " ");
                        if self.dialog_all_selected {
                            self.dialog_name.clear();
                            self.dialog_all_selected = false;
                        }
                        self.dialog_name.push_str(&clean);
                        self.dialog_error = None;
                        cx.notify();
                    }
                    return;
                }
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    if self.dialog_all_selected {
                        self.dialog_name.clear();
                        self.dialog_all_selected = false;
                    }
                    self.dialog_name.push_str(text);
                    self.dialog_error = None;
                    cx.notify();
                }
            }
        }
    }

    fn submit_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.dialog.clone() else {
            return;
        };
        match dialog {
            DialogState::NewNotebook { parent_id } => {
                let name = self.dialog_name.clone();
                let icon = self.dialog_icon.clone();
                if self.create_notebook(&name, parent_id, &icon, window, cx).is_some() {
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                }
            }
            DialogState::RenameNotebook { id } => {
                let name = self.dialog_name.clone();
                let icon = self.dialog_icon.clone();
                if self.rename_notebook(&id, &name, &icon) {
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                } else {
                    self.dialog_error = Some("Notebook name can’t be empty.".into());
                    cx.notify();
                }
            }
            DialogState::DeleteNotebook { id } => {
                if self.delete_notebook(&id, window, cx) {
                    self.close_dialog(cx);
                }
            }
            DialogState::NewTag => {
                let name = clean_tag_name(&self.dialog_name);
                let color = self.dialog_color.clone();
                if name.is_empty() {
                    self.dialog_error = Some("Tag name can’t be empty.".into());
                    cx.notify();
                    return;
                }
                if self.data.tags.iter().any(|t| t.name.eq_ignore_ascii_case(&name)) {
                    self.dialog_error = Some("A tag with that name already exists.".into());
                    cx.notify();
                    return;
                }
                if let Some(id) = self.create_tag(&name, &color) {
                    self.view = View::Tag(id.clone());
                    self.search.clear();
                    self.search_global = true;
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                    self.push_toast(format!("Tag “{name}” created"), ToastKind::Success, cx);
                    let _ = id;
                }
            }
            DialogState::RenameTag { id } => {
                let name = clean_tag_name(&self.dialog_name);
                let color = self.dialog_color.clone();
                if name.is_empty() {
                    self.dialog_error = Some("Tag name can’t be empty.".into());
                    cx.notify();
                    return;
                }
                if self
                    .data
                    .tags
                    .iter()
                    .any(|t| t.id != id && t.name.eq_ignore_ascii_case(&name))
                {
                    self.dialog_error = Some("A tag with that name already exists.".into());
                    cx.notify();
                    return;
                }
                if self.rename_tag(&id, &name) {
                    if !color.is_empty() {
                        self.set_tag_color(&id, &color, cx);
                    }
                    self.close_dialog(cx);
                    self.restore_focus_after_dialog(window, cx);
                } else {
                    self.dialog_error = Some("A tag with that name already exists.".into());
                    cx.notify();
                }
            }
            DialogState::DeleteTag { id } => {
                self.delete_tag(&id, window, cx);
                self.close_dialog(cx);
            }
            DialogState::EmptyTrash => {
                self.empty_trash(window, cx);
                self.close_dialog(cx);
            }
            DialogState::DeleteForever { ids } => {
                let targets: Vec<String> = ids
                    .into_iter()
                    .filter(|id| self.data.notes.iter().any(|n| &n.id == id))
                    .collect();
                if targets.is_empty() {
                    self.dialog_error = Some("Nothing to delete.".into());
                    cx.notify();
                    return;
                }
                self.delete_notes_forever(targets, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
            }
            DialogState::MoveNotes { ids, mode } => {
                let valid_books: HashSet<String> =
                    self.data.notebooks.iter().map(|b| b.id.clone()).collect();
                let target = self.dialog_target.clone();
                if !valid_books.contains(&target) {
                    self.dialog_error = Some("Choose a notebook.".into());
                    cx.notify();
                    return;
                }
                let targets: Vec<String> = ids
                    .into_iter()
                    .filter(|id| {
                        self.data.notes.iter().any(|n| {
                            &n.id == id
                                && !n.isTemplate
                                && n.deletedAt.is_some() == (mode == MoveMode::Restore)
                        })
                    })
                    .collect();
                if targets.is_empty() {
                    self.dialog_error = Some("Nothing to move.".into());
                    cx.notify();
                    return;
                }
                match mode {
                    MoveMode::Move => {
                        self.move_notes_to_book(targets, &target, window, cx)
                    }
                    MoveMode::Restore => {
                        self.restore_notes(targets, Some(target), window, cx)
                    }
                }
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
            }
            DialogState::ImportBackup { data, .. } => {
                self.data = *data;
                self.persist();
                self.view = View::All;
                self.search.clear();
                self.search_global = true;
                let first = self
                    .data
                    .notes
                    .iter()
                    .find(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .map(|n| n.id.clone());
                self.select_note(first, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
                self.push_toast("Backup restored", ToastKind::Success, cx);
            }
            DialogState::ResetDemo => {
                self.data = data::seed_data();
                self.persist();
                self.view = View::All;
                self.search.clear();
                self.search_global = true;
                let first = self
                    .data
                    .notes
                    .iter()
                    .find(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .map(|n| n.id.clone());
                self.select_note(first, window, cx);
                self.close_dialog(cx);
                self.restore_focus_after_dialog(window, cx);
                self.push_toast("Workspace reset to demo content", ToastKind::Success, cx);
            }
        }
    }

    fn restore_focus_after_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let body_focus = self.body_editor.read(cx).focus_handle_ref().clone();
        let title_focus = self.title_editor.read(cx).focus_handle_ref().clone();
        let trashed = self
            .selected_note_id
            .as_ref()
            .and_then(|id| self.data.notes.iter().find(|n| &n.id == id))
            .map(|n| n.deletedAt.is_some())
            .unwrap_or(true);
        window.focus(if trashed { &title_focus } else { &body_focus }, cx);
    }

    fn dialog_meta(&self, dialog: &DialogState) -> (String, String, LucideIcon, String, bool, bool) {
        match dialog {
            DialogState::NewNotebook { parent_id } => {
                let subtitle = match parent_id {
                    Some(pid) => format!("Inside {}", notebook_path(&self.data, pid)),
                    None => "At the top level of your sidebar".to_string(),
                };
                (
                    "New Notebook".into(),
                    subtitle,
                    LucideIcon::FolderPlus,
                    "Create Notebook".into(),
                    false,
                    !self.dialog_name.trim().is_empty(),
                )
            }
            DialogState::RenameNotebook { id } => {
                let name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| &b.id == id)
                    .map(|b| b.name.clone())
                    .unwrap_or_else(|| "Notebook".into());
                (
                    "Rename Notebook".into(),
                    name,
                    LucideIcon::Pencil,
                    "Save Changes".into(),
                    false,
                    !self.dialog_name.trim().is_empty(),
                )
            }
            DialogState::DeleteNotebook { id } => {
                let name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| &b.id == id)
                    .map(|b| b.name.clone())
                    .unwrap_or_else(|| "notebook".into());
                (
                    format!("Delete “{name}”?"),
                    String::new(),
                    LucideIcon::Trash2,
                    "Delete Notebook".into(),
                    true,
                    true,
                )
            }
            DialogState::NewTag => (
                "New Tag".into(),
                String::new(),
                LucideIcon::Hash,
                "Create Tag".into(),
                false,
                !clean_tag_name(&self.dialog_name).is_empty(),
            ),
            DialogState::RenameTag { id } => {
                let name = self
                    .data
                    .tags
                    .iter()
                    .find(|t| &t.id == id)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "Tag".into());
                (
                    "Edit Tag".into(),
                    name,
                    LucideIcon::Pencil,
                    "Save Changes".into(),
                    false,
                    !clean_tag_name(&self.dialog_name).is_empty(),
                )
            }
            DialogState::DeleteTag { id } => {
                let name = self
                    .data
                    .tags
                    .iter()
                    .find(|t| &t.id == id)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "tag".into());
                (
                    format!("Delete tag “{name}”?"),
                    String::new(),
                    LucideIcon::Trash2,
                    "Delete Tag".into(),
                    true,
                    true,
                )
            }
            DialogState::EmptyTrash => (
                "Empty Trash?".into(),
                String::new(),
                LucideIcon::Trash2,
                "Empty Trash".into(),
                true,
                true,
            ),
            DialogState::DeleteForever { ids } => {
                let (title, label) = if ids.len() == 1 {
                    ("Delete Note Permanently?".to_string(), "Delete Permanently".to_string())
                } else {
                    (
                        format!("Delete {} Notes Permanently?", ids.len()),
                        format!("Delete {} Notes", ids.len()),
                    )
                };
                (title, String::new(), LucideIcon::TriangleAlert, label, true, true)
            }
            DialogState::MoveNotes { ids, mode } => {
                let count = ids.len();
                let title = match mode {
                    MoveMode::Move => {
                        if count == 1 {
                            "Move Note to Notebook".to_string()
                        } else {
                            format!("Move {count} Notes")
                        }
                    }
                    MoveMode::Restore => {
                        if count == 1 {
                            "Restore Note to Notebook".to_string()
                        } else {
                            format!("Restore {count} Notes")
                        }
                    }
                };
                let label = match mode {
                    MoveMode::Move => {
                        if count == 1 {
                            "Move Note".to_string()
                        } else {
                            format!("Move {count} Notes")
                        }
                    }
                    MoveMode::Restore => {
                        if count == 1 {
                            "Restore Note".to_string()
                        } else {
                            format!("Restore {count} Notes")
                        }
                    }
                };
                (
                    title,
                    if ids.is_empty() {
                        String::new()
                    } else {
                        format!("Choose a destination for {}", self.summarize_titles(ids))
                    },
                    LucideIcon::FolderInput,
                    label,
                    false,
                    !ids.is_empty() && !self.dialog_target.is_empty(),
                )
            }
            DialogState::ResetDemo => (
                "Reset Workspace to Demo Content?".into(),
                String::new(),
                LucideIcon::RotateCcw,
                "Reset Workspace".into(),
                true,
                true,
            ),
            DialogState::ImportBackup { path, .. } => (
                "Restore This Backup?".into(),
                path.clone(),
                LucideIcon::Database,
                "Restore Backup".into(),
                true,
                true,
            ),
        }
    }

    fn summarize_titles(&self, ids: &[String]) -> String {
        let names: Vec<String> = ids
            .iter()
            .take(3)
            .map(|id| format!("“{}”", self.note_title_for(id)))
            .collect();
        if ids.len() <= 3 {
            names.join(", ")
        } else {
            format!("{} and {} more", names.join(", "), ids.len() - 3)
        }
    }

    fn dialog_input(
        &self,
        id: &'static str,
        placeholder: &str,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.dialog_focus.is_focused(window);
        let selected = self.dialog_all_selected && !self.dialog_name.is_empty();
        let bg = if selected {
            theme.accent_soft()
        } else {
            theme.input()
        };
        div()
            .id(id)
            .track_focus(&self.dialog_focus)
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.dialog_focus, cx);
                this.dialog_all_selected = false;
                cx.notify();
            }))
            .on_key_down(cx.listener(Self::dialog_key_down))
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(32.))
            .px(px(10.))
            .rounded(px(7.))
            .bg(bg)
            .border_1()
            .border_color(if focused {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .child(if self.dialog_name.is_empty() {
                div()
                    .text_size(px(12.5))
                    .text_color(theme.text_3())
                    .child(placeholder.to_string())
            } else {
                div()
                    .text_size(px(12.5))
                    .text_color(theme.text())
                    .child(self.dialog_name.clone())
            })
            .into_any_element()
    }

    fn dialog_icon_picker(
        &self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut grid = div()
            .id("dialog-icon-grid")
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .p(px(6.))
            .rounded(px(9.))
            .bg(theme.code())
            .border_1()
            .border_color(theme.border_subtle());
        for choice in NOTEBOOK_ICON_KEYS {
            let active = choice.key == self.dialog_icon;
            let key = choice.key;
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("dialog-icon-{key}")))
                    .size(px(30.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if active {
                        theme.accent_text()
                    } else {
                        theme.text_2()
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(lucide(notebook_icon(key)).size(px(16.)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_icon = key.to_string();
                        cx.notify();
                    })),
            );
        }
        grid.into_any_element()
    }

    fn dialog_color_picker(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut grid = div()
            .id("dialog-color-grid")
            .flex()
            .flex_wrap()
            .gap(px(9.))
            .p(px(2.));
        for (_, value) in TAG_COLORS {
            let active = value == self.dialog_color;
            let value = value.to_string();
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("dialog-color-{value}")))
                    .size(px(26.))
                    .rounded_full()
                    .bg(parse_hex_color(&value).unwrap_or(theme.accent()))
                    .border_1()
                    .border_color(if active {
                        theme.text()
                    } else {
                        theme.border_subtle()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(if active {
                        lucide(LucideIcon::Check)
                            .size(px(13.))
                            .text_color(rgba(0xFFFFFFFF))
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_color = value.clone();
                        cx.notify();
                    })),
            );
        }
        grid.into_any_element()
    }

    fn dialog_book_list(
        &self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = div()
            .id("dialog-book-list")
            .flex()
            .flex_col()
            .gap(px(1.))
            .p(px(4.))
            .rounded(px(9.))
            .bg(theme.code())
            .border_1()
            .border_color(theme.border_subtle())
            .overflow_y_scroll()
            .max_h(px(270.));
        for (depth, nb) in self.books_flat() {
            let selected = self.dialog_target == nb.id;
            let path = if depth > 0 {
                notebook_path(&self.data, &nb.id)
                    .rsplit_once(" / ")
                    .map(|(parent, _)| parent.to_string())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let id = nb.id.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("dialog-book-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .pl(px(8. + depth as f32 * 14.))
                    .bg(if selected {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(
                        div()
                            .size(px(13.))
                            .rounded_full()
                            .border_1()
                            .border_color(if selected { theme.accent() } else { theme.border_strong() })
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(if selected {
                                lucide(LucideIcon::Check)
                                    .size(px(10.))
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(lucide(nb_icon(nb)).size(px(14.)).text_color(theme.text_2()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .text_size(px(12.5))
                            .text_color(theme.text())
                            .child(nb.name.clone()),
                    )
                    .child(if path.is_empty() {
                        div()
                    } else {
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.text_3())
                            .child(path)
                    })
                    .child(if selected {
                        div()
                    } else {
                        div()
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog_target = id.clone();
                        this.dialog_error = None;
                        cx.notify();
                    })),
            );
        }
        list.into_any_element()
    }

    fn dialog_body(
        &self,
        dialog: &DialogState,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let error = |theme: &Theme| -> Option<Div> {
            self.dialog_error
                .as_ref()
                .map(|msg| {
                    div()
                        .text_size(px(12.))
                        .text_color(theme.danger_text())
                        .child(msg.clone())
                })
        };
        match dialog {
            DialogState::NewNotebook { .. } | DialogState::RenameNotebook { .. } => {
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("NAME"),
                            )
                            .child(self.dialog_input(
                                "dialog-name-input",
                                "e.g. Reading list",
                                theme,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("ICON"),
                            )
                            .child(self.dialog_icon_picker(theme, cx)),
                    );
                if let Some(err) = error(theme) {
                    body = body.child(err);
                }
                body.into_any_element()
            }
            DialogState::NewTag | DialogState::RenameTag { .. } => {
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("NAME"),
                            )
                            .child(self.dialog_input(
                                "dialog-tag-name-input",
                                "e.g. research",
                                theme,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_3())
                                    .child("COLOR"),
                            )
                            .child(self.dialog_color_picker(theme, cx)),
                    );
                if let Some(err) = error(theme) {
                    body = body.child(err);
                }
                body.into_any_element()
            }
            DialogState::DeleteNotebook { id } => {
                let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == id) else {
                    return div().into_any_element();
                };
                let ids = search::notebook_tree_ids(&self.data.notebooks, &nb.id);
                let child_count = ids.len().saturating_sub(1);
                let note_count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| !n.isTemplate && ids.contains(&n.bookId))
                    .count();
                let template_count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| n.isTemplate && ids.contains(&n.bookId))
                    .count();
                let remaining: Vec<&data::Notebook> = self
                    .data
                    .notebooks
                    .iter()
                    .filter(|b| !ids.contains(&b.id))
                    .collect();
                let fallback: Option<String> = nb
                    .parentId
                    .as_deref()
                    .filter(|p| remaining.iter().any(|b| b.id == *p))
                    .map(|p| p.to_string())
                    .or_else(|| remaining.iter().find(|b| b.parentId.is_none()).map(|b| b.id.clone()))
                    .or_else(|| remaining.first().map(|b| b.id.clone()));
                let fallback_name = fallback
                    .and_then(|f| {
                        self.data
                            .notebooks
                            .iter()
                            .find(|b| b.id == f)
                            .map(|b| b.name.clone())
                    })
                    .unwrap_or_else(|| "a notebook".into());
                let mut text = String::new();
                if child_count > 0 {
                    text.push_str(&format!(
                        "This also deletes {child_count} nested {}. ",
                        if child_count == 1 { "notebook" } else { "notebooks" }
                    ));
                }
                if note_count > 0 {
                    text.push_str(&format!(
                        "Its {note_count} {} will not be deleted — they move to “{fallback_name}”.",
                        if note_count == 1 { "note" } else { "notes" }
                    ));
                } else {
                    text.push_str("The notebook is empty, so no notes are affected.");
                }
                if template_count > 0 {
                    text.push_str(&format!(
                        " {} custom {} will move to the default notebook.",
                        template_count,
                        if template_count == 1 { "template" } else { "templates" }
                    ));
                }
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(text)
                    .into_any_element()
            }
            DialogState::DeleteTag { id } => {
                let count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| !n.isTemplate && n.tags.iter().any(|t| t == id))
                    .count();
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(format!(
                        "The tag is removed from {} {}. The notes themselves are kept.",
                        count,
                        if count == 1 { "note" } else { "notes" }
                    ))
                    .into_any_element()
            }
            DialogState::EmptyTrash => {
                let count = self
                    .data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                    .count();
                div()
                    .text_size(px(13.))
                    .line_height(relative(1.6))
                    .text_color(theme.text_2())
                    .child(format!(
                        "All {count} note{} in Trash will be deleted permanently. This cannot be undone.",
                        if count == 1 { "" } else { "s" }
                    ))
                    .into_any_element()
            }
            DialogState::DeleteForever { ids } => {
                let targets: Vec<String> = ids
                    .iter()
                    .filter(|id| self.data.notes.iter().any(|n| &n.id == *id))
                    .cloned()
                    .collect();
                let count = targets.len();
                let text = if count == 1 {
                    format!(
                        "“{}” will be gone for good. This cannot be undone.",
                        self.note_title_for(&ids[0])
                    )
                } else {
                    format!(
                        "These {count} notes will be gone for good. This cannot be undone."
                    )
                };
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .text_color(theme.text_2())
                            .child(text),
                    );
                if count > 1 {
                    let mut list = div()
                        .id("dialog-note-list")
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .px(px(12.))
                        .py(px(8.))
                        .max_h(px(140.))
                        .overflow_y_scroll()
                        .rounded(px(8.))
                        .bg(theme.code())
                        .border_1()
                        .border_color(theme.border_subtle())
                        .text_size(px(12.5))
                        .line_height(relative(1.6))
                        .text_color(theme.text_2());
                    for (i, id) in targets.iter().take(6).enumerate() {
                        let title = self.note_title_for(id);
                        list = list.child(
                            div().child(title)
                                .id(SharedString::from(format!("dialog-target-note-{i}"))),
                        );
                    }
                    if count > 6 {
                        list = list.child(
                            div()
                                .text_color(theme.text_3())
                                .child(format!("…and {} more", count - 6)),
                        );
                    }
                    body = body.child(list);
                }
                body.into_any_element()
            }
            DialogState::MoveNotes { ids, mode } => {
                let count = ids.len();
                let list = self.dialog_book_list(theme, cx);
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(list);
                let target_name = self
                    .data
                    .notebooks
                    .iter()
                    .find(|b| b.id == self.dialog_target)
                    .map(|b| notebook_path(&self.data, &b.id))
                    .unwrap_or_else(|| "notebook".into());
                if *mode == MoveMode::Move {
                    body = body.child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(format!(
                                "The notes will be filed under “{target_name}”."
                            )),
                        );
                } else {
                    body = body.child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(format!(
                                "{count} {} selected. Choose where they should live.",
                                if count == 1 { "note is" } else { "notes are" }
                            )),
                        );
                }
                body.into_any_element()
            }
            DialogState::ImportBackup { data, path } => {
                let live = data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
                    .count();
                let templates = data
                    .notes
                    .iter()
                    .filter(|n| n.isTemplate && n.deletedAt.is_none())
                    .count();
                let trashed = data
                    .notes
                    .iter()
                    .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
                    .count();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .text_color(theme.text_2())
                            .child(
                                "This replaces everything currently in your workspace — notebooks, tags, notes, templates and preferences — with the contents of:",
                            ),
                    )
                    .child(
                        div()
                            .id("backup-file")
                            .w_full()
                            .px(px(10.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .bg(theme.code())
                            .border_1()
                            .border_color(theme.border_subtle())
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(path.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{live} notes")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{templates} templates")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{trashed} in Trash")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{} notebooks", data.notebooks.len())),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!("{} tags", data.tags.len())),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.55))
                            .text_color(theme.text_3())
                            .child(
                                "A backup of the current data file is kept automatically as data.backup.json before it is overwritten.",
                            ),
                    )
                    .into_any_element()
            }
            DialogState::ResetDemo => div()
                .text_size(px(13.))
                .line_height(relative(1.6))
                .text_color(theme.text_2())
                .child(
                    "Every notebook, tag, note and custom template in this workspace will be replaced by the original sample content. Your preferences are reset too. This cannot be undone.",
                )
                .into_any_element(),
        }
    }

    fn render_tag_editor(
        &self,
        note: &Note,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let note_id = note.id.clone();
        let attached: Vec<data::Tag> = note
            .tags
            .iter()
            .filter_map(|id| self.data.tags.iter().find(|t| &t.id == id).cloned())
            .collect();
        let mut row = div()
            .relative()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(3.));
        for tag in &attached {
            let color = parse_hex_color(&tag.color).unwrap_or(theme.accent());
            let tag_id = tag.id.clone();
            let name = tag.name.clone();
            let remove_note = note_id.clone();
            row = row.child(
                div()
                    .h(px(22.))
                    .pl(px(8.))
                    .pr(px(3.))
                    .rounded(px(6.))
                    .bg(color)
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(0xFFFFFFFF))
                    .child(name)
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
                            .child(lucide(LucideIcon::X).size(px(11.)).text_color(rgba(0xFFFFFFCC)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.remove_tag_from_note(&remove_note, &tag_id, window, cx);
                            })),
                    ),
            );
        }
        row = row.child(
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
                .when(note.tags.is_empty(), |el| el.child("Tag"))
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.open_tag_popover_at(event.position(), window, cx);
                })),
        );
        let mut editor = div().relative().child(row);
        if self.tag_popover_open && self.selected_note_id.as_deref() == Some(note.id.as_str()) {
            let pos = self.tag_popover_pos;
            let popover = self.render_tag_popover(theme, cx);
            editor = editor.child(
                deferred(anchored()
                    .position(pos)
                    .offset(point(px(0.), px(8.)))
                    .child(popover))
                .with_priority(1),
            );
        }
        editor.into_any_element()
    }

    fn open_tag_popover_at(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tag_popover_pos = pos;
        self.tag_popover_query.clear();
        self.tag_popover_active = 0;
        self.tag_popover_open = true;
        window.focus(&self.tag_popover_focus, cx);
        cx.notify();
    }

    fn close_tag_popover(&mut self, cx: &mut Context<Self>) {
        self.tag_popover_open = false;
        self.tag_popover_query.clear();
        self.tag_popover_active = 0;
        cx.notify();
    }

    fn tag_popover_tags(&self) -> Vec<data::Tag> {
        let Some(note_id) = self.selected_note_id.clone() else {
            return Vec::new();
        };
        let Some(note) = self
            .data
            .notes
            .iter()
            .find(|n| n.id == note_id && n.deletedAt.is_none())
        else {
            return Vec::new();
        };
        let query = clean_tag_name(&self.tag_popover_query).to_lowercase();
        self.data
            .tags
            .iter()
            .filter(|t| !note.tags.contains(&t.id))
            .filter(|t| query.is_empty() || t.name.to_lowercase().contains(&query))
            .take(8)
            .cloned()
            .collect()
    }

    fn tag_popover_can_create(&self) -> bool {
        let query = clean_tag_name(&self.tag_popover_query);
        !query.is_empty()
            && !self
                .data
                .tags
                .iter()
                .any(|t| t.name.eq_ignore_ascii_case(&query))
    }

    fn commit_tag_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note_id) = self.selected_note_id.clone() else {
            self.close_tag_popover(cx);
            return;
        };
        let query = clean_tag_name(&self.tag_popover_query);
        if query.is_empty() {
            return;
        }
        let tags = self.tag_popover_tags();
        let chosen = if !tags.is_empty() {
            tags.get(self.tag_popover_active.min(tags.len() - 1))
                .map(|t| t.id.clone())
        } else if self.tag_popover_can_create() {
            self.create_tag(
                &query,
                &TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1,
            )
        } else {
            None
        };
        if let Some(id) = chosen {
            self.add_tag_to_note(&note_id, &id);
            self.close_tag_popover(cx);
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
    }

    fn commit_tag_popover_color(
        &mut self,
        name: &str,
        color: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = clean_tag_name(name);
        if query.is_empty() {
            self.close_tag_popover(cx);
            return;
        }
        let Some(note_id) = self.selected_note_id.clone() else {
            self.close_tag_popover(cx);
            return;
        };
        if let Some(id) = self.create_tag(&query, color) {
            self.add_tag_to_note(&note_id, &id);
            self.close_tag_popover(cx);
            self.push_toast(format!("Tag “{query}” created"), ToastKind::Success, cx);
            let focus = self.body_editor.read(cx).focus_handle_ref().clone();
            window.focus(&focus, cx);
        }
    }

    fn tag_popover_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => self.close_tag_popover(cx),
            "enter" => self.commit_tag_popover(window, cx),
            "arrow_down" | "down" => {
                let count = self.tag_popover_tags().len()
                    + usize::from(self.tag_popover_can_create());
                if count == 0 {
                    return;
                }
                self.tag_popover_active = (self.tag_popover_active + 1) % count;
                cx.notify();
            }
            "arrow_up" | "up" => {
                let count = self.tag_popover_tags().len()
                    + usize::from(self.tag_popover_can_create());
                if count == 0 {
                    return;
                }
                self.tag_popover_active = (self.tag_popover_active + count - 1) % count;
                cx.notify();
            }
            "backspace" => {
                self.tag_popover_query.pop();
                self.tag_popover_active = 0;
                cx.notify();
            }
            _ => {
                let command = ks.modifiers.platform || ks.modifiers.control;
                if command && ks.key == "v" {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.tag_popover_query
                            .push_str(&text.replace(['\n', '\r'], " "));
                        self.tag_popover_active = 0;
                        cx.notify();
                    }
                    return;
                }
                if command || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.tag_popover_query.push_str(text);
                    self.tag_popover_active = 0;
                    cx.notify();
                }
            }
        }
    }

    fn render_tag_popover(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let tags = self.tag_popover_tags();
        let can_create = self.tag_popover_can_create();
        let active = self.tag_popover_active.min(tags.len().saturating_sub(1));
        let mut popover = div()
            .id("tag-popover")
            .track_focus(&self.tag_popover_focus)
            .on_key_down(cx.listener(Self::tag_popover_key_down))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_tag_popover(cx)))
            .flex()
            .flex_col()
            .gap(px(1.))
            .w(px(264.))
            .p(px(6.))
            .rounded(px(10.))
            .bg(theme.elevated())
            .border_1()
            .border_color(theme.border_strong())
            .shadow_lg()
            .occlude();
        popover = popover.child(
            div()
                .id("tag-popover-input")
                .track_focus(&self.tag_popover_focus)
                .flex()
                .items_center()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(theme.input())
                .border_1()
                .border_color(theme.border_subtle())
                .text_size(px(12.5))
                .text_color(if self.tag_popover_query.is_empty() {
                    theme.text_3()
                } else {
                    theme.text()
                })
                .child(if self.tag_popover_query.is_empty() {
                    "Find or create a tag…".to_string()
                } else {
                    self.tag_popover_query.clone()
                }),
        );
        if tags.is_empty() && !can_create {
            popover = popover.child(
                div()
                    .px(px(8.))
                    .py(px(8.))
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child(if self.tag_popover_query.trim().is_empty() {
                        "No more tags — type to create one".to_string()
                    } else {
                        "Tag already added".to_string()
                    }),
            );
        }
        for (i, tag) in tags.iter().enumerate() {
            let selected = i == active;
            let id = tag.id.clone();
            popover = popover.child(
                div()
                    .id(SharedString::from(format!("tag-popover-item-{i}")))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(if selected {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(12.5))
                    .text_color(theme.text())
                    .child(
                        div()
                            .w(px(9.))
                            .h(px(9.))
                            .rounded_full()
                            .bg(parse_hex_color(&tag.color).unwrap_or(theme.accent())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .child(tag.name.clone()),
                    )
                    .child(if selected {
                        lucide(LucideIcon::Check)
                            .size(px(13.))
                            .text_color(theme.accent_text())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let note_id = this.selected_note_id.clone().unwrap_or_default();
                        this.add_tag_to_note(&note_id, &id);
                        this.close_tag_popover(cx);
                        let focus = this.body_editor.read(cx).focus_handle_ref().clone();
                        window.focus(&focus, cx);
                    })),
            );
        }
        if can_create {
            let query = clean_tag_name(&self.tag_popover_query);
            let index = tags.len();
            popover = popover.child(
                div()
                    .id(SharedString::from(format!("tag-popover-create-{index}")))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(if index == active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(12.5))
                    .text_color(theme.text())
                    .child(
                        lucide(LucideIcon::Plus)
                            .size(px(13.))
                            .text_color(theme.accent_text()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_ellipsis()
                            .child(format!("Create “{query}”")),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.commit_tag_popover(window, cx);
                    })),
            );
            popover = popover.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(5.))
                    .px(px(4.))
                    .py(px(3.))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.text_3())
                            .child("Create with color"),
                    ),
            );
            for (_, value) in TAG_COLORS {
                let color = value.to_string();
                let name = query.clone();
                popover = popover.child(
                    div()
                        .id(SharedString::from(format!("tag-popover-swatch-{color}")))
                        .size(px(18.))
                        .rounded_full()
                        .bg(parse_hex_color(&color).unwrap_or(theme.accent()))
                        .border_1()
                        .border_color(theme.border_subtle())
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.hover_strong()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.commit_tag_popover_color(&name, &color, window, cx);
                        })),
                );
            }
        }
        popover = popover.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(4.))
                .py(px(4.))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_3())
                        .child("↵ add · esc close"),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.accent_text())
                        .id("tag-popover-manage")
                        .cursor_pointer()
                        .hover(|s| s.underline())
                        .child("Manage tags…")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_tag_popover(cx);
                            this.open_dialog(DialogState::NewTag, window, cx);
                        })),
                ),
        );
        popover.into_any_element()
    }

    fn open_palette_with_query(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_query = query.to_string();
        self.palette_selected = 0;
        window.focus(&self.palette_focus, cx);
        cx.notify();
    }

    fn open_menu(
        &mut self,
        entries: Vec<MenuEntry>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.link_picker_open = false;
        self.settings_open = false;
        self.menu = Some(AppMenu {
            x: position.x.into(),
            y: position.y.into(),
            entries,
        });
        self.menu_active = None;
        self.tag_popover_open = false;
        window.focus(&self.menu_focus, cx);
        cx.notify();
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.menu_active = None;
        cx.notify();
    }

    fn note_by_id(&self, id: &str) -> Option<Note> {
        self.data.notes.iter().find(|n| &n.id == id).cloned()
    }

    fn note_to_markdown_text(&self, note: &Note) -> String {
        let tag_names: Vec<String> = note
            .tags
            .iter()
            .filter_map(|id| self.data.tags.iter().find(|t| &t.id == id).map(|t| t.name.clone()))
            .collect();
        let path = notebook_path(&self.data, &note.bookId);
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        let yaml = |value: &str| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""));
        let mut lines = vec!["---".to_string()];
        lines.push(format!("title: {}", yaml(title)));
        lines.push(format!("notebook: {}", yaml(&path)));
        lines.push(format!(
            "tags: [{}]",
            tag_names.iter().map(|t| yaml(t)).collect::<Vec<_>>().join(", ")
        ));
        lines.push(format!("status: {}", note.status));
        if note.pinned {
            lines.push("pinned: true".into());
        }
        lines.push(format!("created: {}", format_iso(note.createdAt)));
        lines.push(format!("updated: {}", format_iso(note.updatedAt)));
        lines.push("---".into());
        lines.push(String::new());
        let body = note.body.replace("\r\n", "\n");
        let first_line = body.trim_start().split('\n').next().unwrap_or("").trim().to_lowercase();
        if first_line != format!("# {}", title).to_lowercase() {
            lines.push(format!("# {title}"));
            lines.push(String::new());
        }
        lines.push(body);
        lines.join("\n").trim_end().to_string() + "\n"
    }

    fn copy_text_to_clipboard(
        &mut self,
        text: String,
        message: &str,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.push_toast(message.to_string(), ToastKind::Success, cx);
    }

    fn run_menu_action(
        &mut self,
        action: MenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            MenuAction::SetView(view) => self.set_view(view, window, cx),
            MenuAction::NewNoteInBook(book) => {
                self.view = View::Notebook(book.clone());
                self.search.clear();
                self.search_global = true;
                self.create_note(window, cx);
            }
            MenuAction::TogglePin(id) => {
                if self.selected_note_id.as_deref() != Some(id.as_str()) {
                    self.select_note(Some(id), window, cx);
                }
                self.toggle_pin(cx);
            }
            MenuAction::DuplicateNote(id) => {
                if self.selected_note_id.as_deref() != Some(id.as_str()) {
                    self.select_note(Some(id), window, cx);
                }
                self.duplicate_note(window, cx);
            }
            MenuAction::MoveNotesDialog { ids, mode } => {
                self.open_dialog(DialogState::MoveNotes { ids, mode }, window, cx);
            }
            MenuAction::TrashNotes(ids) => self.trash_notes(ids, window, cx),
            MenuAction::RestoreNotes(ids) => self.restore_notes(ids, None, window, cx),
            MenuAction::DeleteForeverDialog { ids } => {
                self.open_dialog(DialogState::DeleteForever { ids }, window, cx);
            }
            MenuAction::SetStatus { note_id, status } => {
                if self.selected_note_id.as_deref() != Some(note_id.as_str()) {
                    self.select_note(Some(note_id), window, cx);
                }
                self.set_status(&status, cx);
            }
            MenuAction::SetNoteBook { note_id, book_id } => {
                let select_id = note_id.clone();
                if self.selected_note_id.as_deref() != Some(note_id.as_str()) {
                    self.select_note(Some(select_id), window, cx);
                }
                self.move_notes_to_book(vec![note_id], &book_id, window, cx);
            }
            MenuAction::SetTagColor { tag_id, color } => self.set_tag_color(&tag_id, &color, cx),
            MenuAction::AddTagToNote { note_id, tag_id } => {
                self.add_tag_to_note(&note_id, &tag_id);
                cx.notify();
            }
            MenuAction::RemoveTagFromNote { note_id, tag_id } => {
                self.remove_tag_from_note(&note_id, &tag_id, window, cx);
            }
            MenuAction::CopyNoteLink(id) => {
                if let Some(note) = self.note_by_id(&id) {
                    let link = format!(
                        "[{}](inkwell://note/{})",
                        if note.title.trim().is_empty() { "Untitled" } else { note.title.trim() },
                        note.id
                    );
                    self.copy_text_to_clipboard(link, "Note link copied", cx);
                }
            }
            MenuAction::CopyNoteMarkdown(id) => {
                if let Some(note) = self.note_by_id(&id) {
                    let markdown = self.note_to_markdown_text(&note);
                    self.copy_text_to_clipboard(markdown, "Note copied as Markdown", cx);
                }
            }
            MenuAction::ExportNoteMarkdown(id) => self.export_note(&id, true, cx),
            MenuAction::ExportNoteHtml(id) => self.export_note(&id, false, cx),
            MenuAction::ToggleDistractionFree => {
                self.toggle_distraction_free(&ToggleDistractionFree, window, cx);
            }
            MenuAction::ToggleBookCollapsed(id) => {
                let next = !self
                    .data
                    .settings
                    .collapsedBooks
                    .get(&id)
                    .copied()
                    .unwrap_or(false);
                self.data
                    .settings
                    .collapsedBooks
                    .insert(id, next);
                self.persist();
                cx.notify();
            }
            MenuAction::EmptyTrash => self.open_dialog(DialogState::EmptyTrash, window, cx),
            MenuAction::NewSubNotebook(parent) => {
                self.open_dialog(DialogState::NewNotebook { parent_id: Some(parent) }, window, cx);
            }
            MenuAction::RenameNotebook(id) => {
                self.open_dialog(DialogState::RenameNotebook { id }, window, cx);
            }
            MenuAction::DeleteNotebook(id) => {
                self.open_dialog(DialogState::DeleteNotebook { id }, window, cx);
            }
            MenuAction::RenameTag(id) => self.open_dialog(DialogState::RenameTag { id }, window, cx),
            MenuAction::DeleteTag(id) => self.open_dialog(DialogState::DeleteTag { id }, window, cx),
            MenuAction::NewTag => self.open_dialog(DialogState::NewTag, window, cx),
            MenuAction::TemplatePicker(note_id) => {
                self.open_template_picker(window, cx);
                let target_is_note = self
                    .note_by_id(&note_id)
                    .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                    .unwrap_or(false);
                if target_is_note {
                    self.template_picker_target = Some(note_id);
                }
            }
            MenuAction::CreateFromTemplate(key) => {
                self.create_note_from_template_key(&key, window, cx);
            }
            MenuAction::ApplyTemplateToCurrent(key) => {
                let target = self.selected_note_id.clone().filter(|id| {
                    self.note_by_id(id)
                        .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                        .unwrap_or(false)
                });
                match target {
                    Some(note_id) => {
                        self.open_template_picker(window, cx);
                        self.template_picker_target = Some(note_id);
                    }
                    None => self.create_note_from_template_key(&key, window, cx),
                }
            }
            MenuAction::ForkTemplate(key) => self.fork_template(&key, window, cx),
            MenuAction::DuplicateTemplate(note_id) => self.duplicate_template(&note_id, window, cx),
            MenuAction::DeleteTemplate(note_id) => self.delete_template(&note_id, window, cx),
            MenuAction::OpenWorkspace(id) => self.open_workspace(id, window, cx),
            MenuAction::ExitWorkspace => self.exit_workspace(window, cx),
        }
    }

    fn menu_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        let entries = match &self.menu {
            Some(menu) => menu.entries.clone(),
            None => return,
        };
        let nav = menu_navigable(&entries);
        match ks.key.as_str() {
            "escape" => self.close_menu(cx),
            "enter" => {
                let Some(idx) = self.menu_active.filter(|i| nav.contains(i)) else {
                    return;
                };
                let action = match entries.get(idx) {
                    Some(MenuEntry::Item {
                        action: Some(action),
                        disabled: false,
                        ..
                    }) => Some(action.clone()),
                    _ => None,
                };
                if let Some(action) = action {
                    self.close_menu(cx);
                    self.run_menu_action(action, window, cx);
                }
            }
            "arrow_down" | "down" => {
                if nav.is_empty() {
                    return;
                }
                let current = self.menu_active.unwrap_or(0);
                let pos = nav
                    .iter()
                    .position(|i| *i == current)
                    .map(|p| (p + 1) % nav.len())
                    .unwrap_or(0);
                self.menu_active = Some(nav[pos]);
                cx.notify();
            }
            "arrow_up" | "up" => {
                if nav.is_empty() {
                    return;
                }
                let current = self.menu_active.unwrap_or(0);
                let pos = nav
                    .iter()
                    .position(|i| *i == current)
                    .map(|p| (p + nav.len() - 1) % nav.len())
                    .unwrap_or(0);
                self.menu_active = Some(nav[pos]);
                cx.notify();
            }
            "home" => {
                if let Some(first) = nav.first() {
                    self.menu_active = Some(*first);
                    cx.notify();
                }
            }
            "end" => {
                if let Some(last) = nav.last() {
                    self.menu_active = Some(*last);
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    fn render_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(menu) = &self.menu else {
            return div().into_any_element();
        };
        let theme = self.current_theme();
        let mut items: Vec<AnyElement> = Vec::new();
        for (index, entry) in menu.entries.iter().enumerate() {
            match entry {
                MenuEntry::Separator => {
                    items.push(
                        div()
                            .h(px(1.))
                            .mx(px(6.))
                            .my(px(4.))
                            .bg(theme.border_subtle())
                            .into_any_element(),
                    );
                }
                MenuEntry::Swatches { tag_id, active } => {
                    let tag_id = tag_id.clone();
                    let active = active.clone();
                    let mut row = div()
                        .id("menu-swatches")
                        .flex()
                        .flex_wrap()
                        .gap(px(7.))
                        .px(px(9.))
                        .py(px(6.));
                    for (_, value) in TAG_COLORS {
                        let value = value.to_string();
                        let is_active = active == value;
                        let tid = tag_id.clone();
                        let color = value.clone();
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("menu-swatch-{value}")))
                                .size(px(22.))
                                .rounded_full()
                                .bg(parse_hex_color(&value).unwrap_or(theme.accent()))
                                .border_1()
                                .border_color(if is_active {
                                    theme.text()
                                } else {
                                    theme.border_subtle()
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(if is_active {
                                    lucide(LucideIcon::Check)
                                        .size(px(12.))
                                        .text_color(rgba(0xFFFFFFFF))
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_tag_color(&tid, &color, cx);
                                    this.close_menu(cx);
                                })),
                        );
                    }
                    items.push(row.into_any_element());
                }
                MenuEntry::Item {
                    label,
                    icon,
                    dot_color,
                    hint,
                    checked,
                    disabled,
                    danger,
                    action,
                } => {
                    let action = action.clone();
                    let disabled = *disabled;
                    let danger = *danger;
                    let checked = *checked;
                    let label = label.clone();
                    let hint = hint.clone();
                    let icon = *icon;
                    let dot = *dot_color;
                    let active = self.menu_active == Some(index);
                    items.push(
                        div()
                            .id(SharedString::from(format!("menu-item-{index}")))
                            .w_full()
                            .h(px(28.))
                            .px(px(6.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .bg(if active {
                                theme.accent()
                            } else {
                                rgba(0x00000000)
                            })
                            .text_color(if disabled {
                                theme.text_4()
                            } else if active {
                                theme.accent_contrast()
                            } else if danger {
                                theme.danger_text()
                            } else {
                                theme.text()
                            })
                            .cursor_pointer()
                            .hover(|s| {
                                if !disabled {
                                    s.bg(theme.hover())
                                } else {
                                    s
                                }
                            })
                            .on_mouse_move(cx.listener(move |this, _, _, cx| {
                                this.menu_active = Some(index);
                                cx.notify();
                            }))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if disabled {
                                    return;
                                }
                                this.close_menu(cx);
                                if let Some(action) = action.clone() {
                                    this.run_menu_action(action, window, cx);
                                }
                            }))
                            .child(match icon {
                                Some(icon) => lucide(icon)
                                    .size(px(15.))
                                    .text_color(if danger {
                                        theme.danger_text()
                                    } else {
                                        theme.text_2()
                                    })
                                    .into_any_element(),
                                None => div().into_any_element(),
                            })
                            .child(match dot {
                                Some(color) => div()
                                    .w(px(8.))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(color)
                                    .into_any_element(),
                                None => div().into_any_element(),
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(12.5))
                                    .text_ellipsis()
                                    .child(label),
                            )
                            .child(match hint {
                                Some(hint) => div()
                                    .text_size(px(11.))
                                    .text_color(theme.text_3())
                                    .child(hint)
                                    .into_any_element(),
                                None => div().into_any_element(),
                            })
                            .child(if checked {
                                lucide(LucideIcon::Check)
                                    .size(px(14.))
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        div()
            .absolute()
            .left(px(menu.x))
            .top(px(menu.y))
            .child(
                div()
                    .id("context-menu")
                    .w(px(280.))
                    .flex()
                    .flex_col()
                    .p(px(4.))
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(10.))
                    .track_focus(&self.menu_focus)
                    .on_key_down(cx.listener(Self::menu_key_down))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_menu(cx)))
                    .children(items),
            )
            .into_any_element()
    }

    fn open_note_context_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_ids.contains(&note_id.to_string()) {
            self.select_note(Some(note_id.to_string()), window, cx);
        }
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let ids = self.selected_ids.clone();
        let live_ids: Vec<String> = ids
            .iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| n.id == **id && n.deletedAt.is_none() && !n.isTemplate)
            })
            .cloned()
            .collect();
        let trashed_ids: Vec<String> = ids
            .iter()
            .filter(|id| {
                self.data
                    .notes
                    .iter()
                    .any(|n| n.id == **id && n.deletedAt.is_some())
            })
            .cloned()
            .collect();
        let mut entries: Vec<MenuEntry> = Vec::new();
        if note.deletedAt.is_some() {
            let count = trashed_ids.len();
            entries.push(menu_entry(
                if count == 1 {
                    "Restore Note".to_string()
                } else {
                    format!("Restore {count} Notes")
                },
                Some(LucideIcon::RotateCcw),
                MenuAction::RestoreNotes(trashed_ids.clone()),
                false,
            ));
            entries.push(menu_entry(
                "Restore to Notebook…",
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: trashed_ids.clone(),
                    mode: MoveMode::Restore,
                },
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                if count == 1 {
                    "Delete Permanently…".to_string()
                } else {
                    format!("Delete {count} Notes Permanently…")
                },
                Some(LucideIcon::Trash2),
                MenuAction::DeleteForeverDialog { ids: trashed_ids },
                true,
            ));
        } else {
            let pinned = note.pinned;
            entries.push(menu_entry(
                if pinned {
                    "Unpin Note"
                } else {
                    "Pin Note"
                },
                Some(if pinned {
                    LucideIcon::PinOff
                } else {
                    LucideIcon::Pin
                }),
                MenuAction::TogglePin(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Duplicate Note",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateNote(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            let count = live_ids.len();
            entries.push(menu_entry(
                if count == 1 {
                    "Move to Notebook…".to_string()
                } else {
                    format!("Move {count} Notes to Notebook…")
                },
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: live_ids.clone(),
                    mode: MoveMode::Move,
                },
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                "Use Template…",
                Some(LucideIcon::FileText),
                MenuAction::TemplatePicker(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                "Copy Note Link",
                Some(LucideIcon::Link2),
                MenuAction::CopyNoteLink(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Copy as Markdown",
                Some(LucideIcon::ClipboardCopy),
                MenuAction::CopyNoteMarkdown(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Export as Markdown…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteMarkdown(note_id.to_string()),
                false,
            ));
            entries.push(menu_entry(
                "Export as HTML…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteHtml(note_id.to_string()),
                false,
            ));
            entries.push(menu_separator());
            entries.push(menu_entry(
                if count == 1 {
                    "Move to Trash".to_string()
                } else {
                    format!("Move {count} Notes to Trash")
                },
                Some(LucideIcon::Trash2),
                MenuAction::TrashNotes(live_ids),
                true,
            ));
        }
        self.open_menu(entries, position, window, cx);
    }

    fn open_notebook_context_menu(
        &mut self,
        notebook_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(nb) = self.data.notebooks.iter().find(|b| &b.id == notebook_id).cloned() else {
            return;
        };
        let disabled = self.data.notebooks.len() <= 1;
        let entries = vec![
            menu_entry(
                "Open Notebook",
                Some(LucideIcon::BookOpen),
                MenuAction::SetView(View::Notebook(notebook_id.to_string())),
                false,
            ),
            menu_entry(
                if self.data.settings.workspaceId.as_deref() == Some(notebook_id) {
                    "Exit Workspace"
                } else {
                    "Open as Workspace"
                },
                Some(LucideIcon::BookOpen),
                if self.data.settings.workspaceId.as_deref() == Some(notebook_id) {
                    MenuAction::ExitWorkspace
                } else {
                    MenuAction::OpenWorkspace(notebook_id.to_string())
                },
                false,
            ),
            menu_entry(
                "New Note in Notebook",
                Some(LucideIcon::SquarePen),
                MenuAction::NewNoteInBook(notebook_id.to_string()),
                false,
            ),
            menu_entry(
                "New Sub-notebook…",
                Some(LucideIcon::FolderPlus),
                MenuAction::NewSubNotebook(notebook_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Rename…",
                Some(LucideIcon::Pencil),
                MenuAction::RenameNotebook(notebook_id.to_string()),
                false,
            ),
            menu_separator(),
            MenuEntry::Item {
                label: "Delete Notebook…".to_string(),
                icon: Some(LucideIcon::Trash2),
                dot_color: None,
                hint: None,
                checked: false,
                disabled,
                danger: true,
                action: Some(MenuAction::DeleteNotebook(notebook_id.to_string())),
            },
        ];
        let _ = nb;
        self.open_menu(entries, position, window, cx);
    }

    fn open_tag_context_menu(
        &mut self,
        tag_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tag) = self.data.tags.iter().find(|t| &t.id == tag_id).cloned() else {
            return;
        };
        let entries = vec![
            menu_entry(
                format!("Show notes tagged #{}", tag.name),
                Some(LucideIcon::Search),
                MenuAction::SetView(View::Tag(tag_id.to_string())),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Rename…",
                Some(LucideIcon::Pencil),
                MenuAction::RenameTag(tag_id.to_string()),
                false,
            ),
            MenuEntry::Swatches {
                tag_id: tag_id.to_string(),
                active: tag.color.clone(),
            },
            menu_separator(),
            menu_entry(
                "Delete Tag…",
                Some(LucideIcon::Trash2),
                MenuAction::DeleteTag(tag_id.to_string()),
                true,
            ),
        ];
        self.open_menu(entries, position, window, cx);
    }

    fn open_note_more_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let pinned = note.pinned;
        let entries = vec![
            menu_entry(
                if pinned {
                    "Unpin Note"
                } else {
                    "Pin Note"
                },
                Some(if pinned {
                    LucideIcon::PinOff
                } else {
                    LucideIcon::Pin
                }),
                MenuAction::TogglePin(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Duplicate Note",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateNote(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Move to Notebook…",
                Some(LucideIcon::FolderInput),
                MenuAction::MoveNotesDialog {
                    ids: vec![note_id.to_string()],
                    mode: MoveMode::Move,
                },
                false,
            ),
            menu_separator(),
            menu_entry(
                "Use Template…",
                Some(LucideIcon::FileText),
                MenuAction::TemplatePicker(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_entry(
                "Copy Note Link",
                Some(LucideIcon::Link2),
                MenuAction::CopyNoteLink(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Copy as Markdown",
                Some(LucideIcon::ClipboardCopy),
                MenuAction::CopyNoteMarkdown(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Export as Markdown…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteMarkdown(note_id.to_string()),
                false,
            ),
            menu_entry(
                "Export as HTML…",
                Some(LucideIcon::FileDown),
                MenuAction::ExportNoteHtml(note_id.to_string()),
                false,
            ),
            menu_separator(),
            menu_check(
                "Distraction-Free Mode",
                Some(LucideIcon::Eye),
                None,
                self.distraction_free,
                MenuAction::ToggleDistractionFree,
            ),
            menu_separator(),
            menu_entry(
                "Move to Trash",
                Some(LucideIcon::Trash2),
                MenuAction::TrashNotes(vec![note_id.to_string()]),
                true,
            ),
        ];
        self.open_menu(entries, position, window, cx);
    }

    fn open_status_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let theme = self.current_theme();
        let mut entries: Vec<MenuEntry> = vec![menu_check(
            "No status",
            None,
            Some(theme.text_3()),
            note.status == "none",
            MenuAction::SetStatus {
                note_id: note_id.to_string(),
                status: "none".to_string(),
            },
        )];
        for status in STATUS_ORDER {
            entries.push(menu_check(
                status_label(status),
                None,
                Some(status_color(&theme, status)),
                note.status == status,
                MenuAction::SetStatus {
                    note_id: note_id.to_string(),
                    status: status.to_string(),
                },
            ));
        }
        self.open_menu(entries, position, window, cx);
    }

    fn open_notebook_meta_menu(
        &mut self,
        note_id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let current = note.bookId.clone();
        let mut entries: Vec<MenuEntry> = Vec::new();
        for (depth, nb) in self.books_flat() {
            let label = if depth == 0 {
                nb.name.clone()
            } else {
                notebook_path(&self.data, &nb.id)
            };
            entries.push(MenuEntry::Item {
                label,
                icon: Some(nb_icon(nb)),
                dot_color: None,
                hint: None,
                checked: nb.id == current,
                disabled: false,
                danger: false,
                action: Some(MenuAction::SetNoteBook {
                    note_id: note_id.to_string(),
                    book_id: nb.id.clone(),
                }),
            });
        }
        entries.push(menu_separator());
        entries.push(menu_entry(
            "New Notebook…",
            Some(LucideIcon::FolderPlus),
            MenuAction::NewSubNotebook(current),
            false,
        ));
        self.open_menu(entries, position, window, cx);
    }

    fn template_entries(&self) -> Vec<templates::TemplateEntry> {
        templates::list_all_templates(&self.data.notes, &self.data.tags)
    }

    fn ensure_tag(&mut self, name: &str) -> String {
        let clean = clean_tag_name(name);
        if let Some(tag) = self
            .data
            .tags
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&clean))
        {
            return tag.id.clone();
        }
        let id = self.new_tag_id();
        let color = TAG_COLORS[self.data.tags.len() % TAG_COLORS.len()].1.to_string();
        self.data.tags.push(data::Tag {
            id: id.clone(),
            name: clean,
            color,
        });
        id
    }

    fn create_note_from_template_key(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries = self.template_entries();
        let Some(entry) = entries.iter().find(|e| e.key == key).cloned() else {
            return;
        };
        let ts = now_ms();
        let title_source = if entry.new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            entry.new_title.clone()
        };
        let title = templates::render_template_text(&title_source, ts);
        let body = templates::process_template_text(&entry.body, Some(&title), ts);
        let candidate = match &self.view {
            View::Notebook(id) => id.clone(),
            _ => self.data.settings.lastBookId.clone(),
        };
        let book_id = if self
            .data
            .notebooks
            .iter()
            .any(|b| b.id.as_str() == candidate.as_str())
        {
            candidate
        } else {
            self.data
                .notebooks
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_default()
        };
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        let note = Note {
            id: id.clone(),
            title: title.trim().to_string(),
            body,
            bookId: book_id.clone(),
            tags: tag_ids,
            status: entry.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: false,
            trashedFromBookId: None,
        };
        let created_title = note.title.clone();
        self.data.notes.push(note);
        self.data.settings.lastBookId = book_id.clone();
        self.view = View::Notebook(book_id);
        self.search.clear();
        self.search_global = true;
        self.select_note(Some(id), window, cx);
        self.persist();
        self.push_toast(
            format!("Created “{created_title}”"),
            ToastKind::Success,
            cx,
        );
    }

    fn open_template_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.template_picker_open = true;
        self.template_picker_active = 0;
        self.template_picker_query.clear();
        self.template_picker_target = None;
        self.menu = None;
        window.focus(&self.template_picker_focus, cx);
        cx.notify();
    }

    fn close_template_picker(&mut self, cx: &mut Context<Self>) {
        self.template_picker_open = false;
        cx.notify();
    }

    fn picker_entries(&self) -> Vec<(String, templates::TemplateEntry)> {
        let query = self.template_picker_query.trim().to_lowercase();
        let entries = self.template_entries();
        if query.is_empty() {
            let mut rows: Vec<(String, templates::TemplateEntry)> = Vec::new();
            let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
            for key in &self.data.settings.recentTemplates {
                if let Some(entry) = entries.iter().find(|entry| &entry.key == key)
                    && seen.insert(entry.key.clone())
                {
                    rows.push(("Recent".to_string(), entry.clone()));
                }
            }
            for entry in entries {
                if seen.contains(&entry.key) {
                    continue;
                }
                rows.push((entry.category.clone(), entry));
            }
            rows
        } else {
            entries
                .into_iter()
                .filter(|entry| {
                    entry.name.to_lowercase().contains(&query)
                        || entry.description.to_lowercase().contains(&query)
                        || entry.category.to_lowercase().contains(&query)
                        || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
                })
                .map(|entry| (entry.category.clone(), entry))
                .collect()
        }
    }

    fn push_recent_template(&mut self, key: &str) {
        let list = &mut self.data.settings.recentTemplates;
        list.retain(|existing| existing != key);
        list.insert(0, key.to_string());
        list.truncate(6);
    }

    fn new_note_id(&self) -> String {
        let ts = now_ms();
        let mut id = format!("note-{ts:x}");
        let mut n = 1;
        while self.data.notes.iter().any(|x| x.id == id) {
            id = format!("note-{ts:x}-{n}");
            n += 1;
        }
        id
    }

    fn default_book_id(&self) -> String {
        let candidate = match &self.view {
            View::Notebook(id) => id.clone(),
            _ => self.data.settings.lastBookId.clone(),
        };
        if self
            .data
            .notebooks
            .iter()
            .any(|b| b.id.as_str() == candidate.as_str())
        {
            candidate
        } else {
            self.data
                .notebooks
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_default()
        }
    }

    fn create_empty_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ts = now_ms();
        let id = self.new_note_id();
        let note = Note {
            id: id.clone(),
            title: "Untitled template".to_string(),
            body: String::new(),
            bookId: self.default_book_id(),
            tags: Vec::new(),
            status: "none".to_string(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: true,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.view = View::Templates;
        self.selected_ids = vec![id.clone()];
        self.selected_note_id = Some(id.clone());
        self.load_note(Some(id), window, cx);
        self.persist();
        self.push_toast("Custom template created", ToastKind::Success, cx);
        cx.notify();
    }

    fn fork_template(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        if entry.kind == "custom" {
            return;
        }
        let ts = now_ms();
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let id = self.new_note_id();
        let note = Note {
            id: id.clone(),
            title: entry.name.clone(),
            body: entry.body.clone(),
            bookId: self.default_book_id(),
            tags: tag_ids,
            status: entry.status.clone(),
            pinned: false,
            createdAt: ts,
            updatedAt: ts,
            deletedAt: None,
            isTemplate: true,
            trashedFromBookId: None,
        };
        self.data.notes.push(note);
        self.persist();
        self.push_toast(
            format!("Forked “{}” as a custom template", entry.name),
            ToastKind::Success,
            cx,
        );
        let _ = window;
    }

    fn duplicate_template(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self
            .data
            .notes
            .iter()
            .find(|note| note.id == note_id && note.isTemplate)
            .cloned()
        else {
            return;
        };
        let ts = now_ms();
        let id = self.new_note_id();
        let title = if src.title.trim().is_empty() {
            "Untitled template copy".to_string()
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
            isTemplate: true,
            trashedFromBookId: None,
        };
        let pos = self
            .data
            .notes
            .iter()
            .position(|note| note.id == note_id)
            .map(|i| i + 1)
            .unwrap_or(0);
        self.data.notes.insert(pos.min(self.data.notes.len()), copy);
        self.persist();
        self.push_toast("Template duplicated", ToastKind::Success, cx);
        let _ = window;
    }

    fn delete_template(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self
            .data
            .notes
            .iter()
            .find(|note| note.id == note_id && note.isTemplate)
            .cloned()
        else {
            return;
        };
        self.data.notes.retain(|note| note.id != note_id);
        if self.selected_note_id.as_deref() == Some(note_id) {
            self.selected_note_id = None;
            self.selected_ids.clear();
            self.load_note(None, window, cx);
        }
        self.persist();
        self.push_toast(
            format!("Deleted template “{}”", src.title.trim()),
            ToastKind::Success,
            cx,
        );
    }

    fn open_template_context_menu(
        &mut self,
        key: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        let mut items: Vec<MenuEntry> = vec![
            menu_entry(
                "Create Note from Template",
                Some(LucideIcon::FilePlus),
                MenuAction::CreateFromTemplate(entry.key.clone()),
                false,
            ),
            menu_entry(
                "Apply to This Note",
                Some(LucideIcon::SquarePen),
                MenuAction::ApplyTemplateToCurrent(entry.key.clone()),
                false,
            ),
            menu_separator(),
        ];
        if entry.kind == "builtin" {
            items.push(menu_entry(
                "Customize (Save as Custom Template)…",
                Some(LucideIcon::Pencil),
                MenuAction::ForkTemplate(entry.key.clone()),
                false,
            ));
        } else if let Some(note_id) = entry.note_id.clone() {
            items.push(menu_entry(
                "Duplicate Template",
                Some(LucideIcon::Copy),
                MenuAction::DuplicateTemplate(note_id.clone()),
                false,
            ));
            items.push(menu_entry(
                "Delete Template…",
                Some(LucideIcon::Trash2),
                MenuAction::DeleteTemplate(note_id),
                true,
            ));
        }
        self.open_menu(items, position, window, cx);
    }

    fn apply_template_to_note(
        &mut self,
        note_id: &str,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self
            .template_entries()
            .into_iter()
            .find(|entry| entry.key == key)
        else {
            return;
        };
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        if note.deletedAt.is_some() || note.isTemplate {
            return;
        }
        let ts = now_ms();
        let mut tag_ids = Vec::new();
        for name in &entry.tags {
            tag_ids.push(self.ensure_tag(name));
        }
        let mut merged_tags = note.tags.clone();
        for id in tag_ids {
            if !merged_tags.contains(&id) {
                merged_tags.push(id);
            }
        }
        let title_source = if entry.new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            entry.new_title.clone()
        };
        let new_title = if note.title.trim().is_empty() {
            templates::render_template_text(&title_source, ts)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            note.title.clone()
        };
        let body_title = if new_title.trim().is_empty() {
            entry.name.clone()
        } else {
            new_title.clone()
        };
        let body = templates::process_template_text(&entry.body, Some(&body_title), ts);
        let merged_status = if note.status != "none" {
            note.status.clone()
        } else if entry.status != "none" && STATUS_ORDER.contains(&entry.status.as_str()) {
            entry.status.clone()
        } else {
            "none".to_string()
        };
        if let Some(note) = self.data.notes.iter_mut().find(|note| note.id == note_id) {
            note.title = new_title;
            note.body = body;
            note.tags = merged_tags;
            note.status = merged_status;
            note.updatedAt = ts;
        }
        self.push_recent_template(key);
        self.persist();
        self.select_note(Some(note_id.to_string()), window, cx);
        self.push_toast(
            format!("Applied template “{}”", entry.name),
            ToastKind::Success,
            cx,
        );
    }

    fn template_picker_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries: Vec<templates::TemplateEntry> = self
            .picker_entries()
            .into_iter()
            .map(|(_, entry)| entry)
            .collect();
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => self.close_template_picker(cx),
            "enter" => {
                let create_new = ks.modifiers.platform || ks.modifiers.control;
                let Some(entry) = entries
                    .get(self.template_picker_active.min(entries.len().saturating_sub(1)))
                else {
                    return;
                };
                let key = entry.key.clone();
                let target = if create_new {
                    None
                } else {
                    self.template_picker_target.clone()
                };
                self.close_template_picker(cx);
                match target {
                    Some(note_id)
                        if self
                            .note_by_id(&note_id)
                            .map(|note| note.deletedAt.is_none() && !note.isTemplate)
                            .unwrap_or(false) =>
                    {
                        self.apply_template_to_note(&note_id, &key, window, cx);
                    }
                    _ => self.create_note_from_template_key(&key, window, cx),
                }
            }
            "backspace" => {
                self.template_picker_query.pop();
                self.template_picker_active = 0;
                cx.notify();
            }
            "arrow_down" | "down" => {
                if !entries.is_empty() {
                    self.template_picker_active =
                        (self.template_picker_active + 1) % entries.len();
                    cx.notify();
                }
            }
            "arrow_up" | "up" => {
                if !entries.is_empty() {
                    self.template_picker_active =
                        (self.template_picker_active + entries.len() - 1) % entries.len();
                    cx.notify();
                }
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.template_picker_query.push_str(text);
                    self.template_picker_active = 0;
                    cx.notify();
                }
            }
        }
    }

    fn render_template_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.template_picker_open {
            return div();
        }
        let theme = self.current_theme();
        let entries = self.picker_entries();
        let selected_index = self.template_picker_active.min(entries.len().saturating_sub(1));
        let selected = entries.get(selected_index).map(|(_, entry)| entry.clone());
        let target_title = self
            .template_picker_target
            .as_ref()
            .and_then(|id| self.note_by_id(id))
            .map(|note| {
                if note.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    note.title.trim().to_string()
                }
            })
            .unwrap_or_default();
        let mut list_rows: Vec<AnyElement> = Vec::new();
        let mut last_category = String::new();
        for (index, (group, entry)) in entries.iter().enumerate() {
            if *group != last_category {
                list_rows.push(
                    div()
                        .w_full()
                        .px(px(6.))
                        .py(px(8.))
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_3())
                        .child(group.to_uppercase())
                        .into_any_element(),
                );
                last_category = group.clone();
            }
            let active = index == selected_index;
            let name = entry.name.clone();
            let description = entry.description.clone();
            let meta = format!(
                "{} · {} · {}",
                entry.category,
                status_label(&entry.status),
                entry.tags.join(", ")
            );
            list_rows.push(
                div()
                    .id(SharedString::from(format!("template-picker-row-{index}")))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(7.))
                    .bg(if active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.template_picker_active = index;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme.accent_text())
                                    .child(if entry.kind == "custom" { "Custom" } else { "Built-in" }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_3())
                            .child(meta),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(relative(1.35))
                            .text_color(theme.text_2())
                            .child(
                                if description.chars().count() > 160 {
                                    format!("{}…", description.chars().take(160).collect::<String>())
                                } else {
                                    description
                                },
                            ),
                    )
                    .into_any_element(),
            );
        }
        if entries.is_empty() {
            list_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .px(px(20.))
                    .py(px(40.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child(lucide(LucideIcon::Search).size(px(20.)))
                    .child(if self.template_picker_query.trim().is_empty() {
                        "No templates yet — create one with the + button or fork a built-in.".to_string()
                    } else {
                        format!("No templates match “{}”", self.template_picker_query)
                    })
                    .into_any_element(),
            );
        }
        let preview = match &selected {
            Some(entry) => {
                let blocks = parse_preview_body(&self.data, &entry.body);
                let mut tasks = 0usize;
                let children =
                    self.render_blocks(&blocks, &theme, theme.text_2(), false, false, cx, &mut tasks);
                let body = div()
                    .id("template-picker-preview-body")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(16.))
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .children(children);
                let badges = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_3())
                            .child(if entry.kind == "custom" { "Custom" } else { "Built-in" }),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .text_color(theme.text_3())
                            .child(entry.category.clone()),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(theme.code_header())
                            .text_size(px(10.))
                            .text_color(theme.text_3())
                            .child(status_label(&entry.status)),
                    );
                div()
                    .flex()
                    .flex_col()
                    .h_full()
                    .border_l_1()
                    .border_color(theme.border_subtle())
                    .bg(theme.list())
                    .child(
                        div()
                            .flex_none()
                            .px(px(16.))
                            .py(px(14.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child(entry.name.clone()),
                            )
                            .child(badges)
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(relative(1.45))
                                    .text_color(theme.text_3())
                                    .child(entry.description.clone()),
                            ),
                    )
                    .child(body)
                    .into_any_element()
            }
            None => div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .text_color(theme.text_3())
                .child(lucide(LucideIcon::LayoutTemplate).size(px(26.)))
                .child("Select a template to preview it")
                .into_any_element(),
        };
        let create_key = selected.as_ref().map(|entry| entry.key.clone());
        let apply_key = selected.as_ref().map(|entry| entry.key.clone());
        let apply_target = self.template_picker_target.clone();
        let target_is_some = apply_target.is_some();
        let create_button = div()
            .id(SharedString::from("template-picker-create-button"))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(7.))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.accent_contrast())
            .bg(theme.accent())
            .hover(|s| s.bg(theme.accent()))
            .on_click(cx.listener(move |this, _event, window, cx| {
                let Some(key) = create_key.clone() else {
                    return;
                };
                this.close_template_picker(cx);
                this.create_note_from_template_key(&key, window, cx);
            }))
            .child("Create New Note");
        let mut actions = vec![
            div()
                .id(SharedString::from("template-picker-cancel-button"))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(7.))
                .text_size(px(12.))
                .text_color(theme.text_2())
                .hover(|s| s.bg(theme.hover()))
                .on_click(cx.listener(|this, _event, _, cx| this.close_template_picker(cx)))
                .child("Cancel")
                .into_any_element(),
        ];
        if let (Some(key), Some(note_id)) = (apply_key, apply_target) {
            actions.push(
                div()
                    .id(SharedString::from("template-picker-apply-button"))
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(7.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text())
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _event, window, cx| {
                        this.close_template_picker(cx);
                        this.apply_template_to_note(&note_id, &key, window, cx);
                    }))
                    .child("Apply to This Note")
                    .into_any_element(),
            );
        }
        actions.push(create_button.into_any_element());
        let footer = div()
            .flex_none()
            .h(px(50.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(16.))
            .border_t_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(11.5))
                    .line_height(relative(1.4))
                    .text_color(theme.text_3())
                    .child(if target_is_some {
                        format!(
                            "Applying to “{}” — Enter applies, Mod+Enter creates a new note.",
                            target_title
                        )
                    } else {
                        "A new note will be created from the template — Mod+Enter always creates a new note.".to_string()
                    }),
            )
            .child(div().flex().items_center().gap(px(8.)).children(actions));
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_template_picker(cx)))
            .child(
                div()
                    .id("template-picker-card")
                    .w(px(900.))
                    .max_w_full()
                    .h(px(580.))
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(13.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        lucide(LucideIcon::LayoutTemplate)
                                            .size(px(17.))
                                            .text_color(theme.accent_text()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text())
                                            .child("Use Template"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("template-picker-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::X).size(px(15.)))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_template_picker(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(9.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                lucide(LucideIcon::Search)
                                    .size(px(14.))
                                    .text_color(theme.text_3()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.))
                                    .text_color(if self.template_picker_query.is_empty() {
                                        theme.text_3()
                                    } else {
                                        theme.text()
                                    })
                                    .child(if self.template_picker_query.is_empty() {
                                        "Search templates…".to_string()
                                    } else {
                                        self.template_picker_query.clone()
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme.text_3())
                                    .child("Esc to close"),
                            ),
                    )
                    .child(
                        div()
                            .id("template-picker-body")
                            .flex_1()
                            .min_h(px(0.))
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .id("template-picker-list")
                                    .w(px(400.))
                                    .flex_shrink_0()
                                    .h_full()
                                    .overflow_y_scroll()
                                    .px(px(8.))
                                    .py(px(6.))
                                    .track_focus(&self.template_picker_focus)
                                    .on_key_down(cx.listener(Self::template_picker_key_down))
                                    .children(list_rows),
                            )
                            .child(preview),
                    )
                    .child(footer),
            )
    }

    fn filtered_link_notes(&self) -> Vec<Note> {
        let query = self.link_picker_query.trim().to_lowercase();
        self.data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .filter(|n| {
                query.is_empty()
                    || n.title.to_lowercase().contains(&query)
                    || n.body.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    fn open_link_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.link_picker_open = true;
        self.link_picker_query.clear();
        self.link_picker_active = 0;
        self.menu = None;
        window.focus(&self.link_picker_focus, cx);
        cx.notify();
    }

    fn close_link_picker(&mut self, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        cx.notify();
    }

    fn link_picker_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let notes = self.filtered_link_notes();
        let ks = &event.keystroke;
        match ks.key.as_str() {
            "escape" => self.close_link_picker(cx),
            "enter" => {
                let Some(note) = notes
                    .get(self.link_picker_active.min(notes.len().saturating_sub(1)))
                else {
                    return;
                };
                let id = note.id.clone();
                self.close_link_picker(cx);
                self.insert_note_link(&id, window, cx);
            }
            "backspace" => {
                self.link_picker_query.pop();
                self.link_picker_active = 0;
                cx.notify();
            }
            "arrow_down" | "down" => {
                if !notes.is_empty() {
                    self.link_picker_active = (self.link_picker_active + 1) % notes.len();
                    cx.notify();
                }
            }
            "arrow_up" | "up" => {
                if !notes.is_empty() {
                    self.link_picker_active =
                        (self.link_picker_active + notes.len() - 1) % notes.len();
                    cx.notify();
                }
            }
            _ => {
                if ks.modifiers.platform || ks.modifiers.control || ks.modifiers.alt {
                    return;
                }
                if let Some(text) = &ks.key_char {
                    self.link_picker_query.push_str(text);
                    self.link_picker_active = 0;
                    cx.notify();
                }
            }
        }
    }

    fn insert_note_link(&mut self, note_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        let text = format!("[[{title}]]");
        self.body_editor
            .update(cx, |ed, cx| ed.insert_text(&text, window, cx));
        let focus = self.body_editor.read(cx).focus_handle_ref().clone();
        window.focus(&focus, cx);
        cx.notify();
    }

    fn render_link_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.link_picker_open {
            return div();
        }
        let theme = self.current_theme();
        let notes = self.filtered_link_notes();
        let active = self.link_picker_active.min(notes.len().saturating_sub(1));
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, note) in notes.iter().enumerate() {
            let is_active = index == active;
            let id = note.id.clone();
            let title = note.title.clone();
            let book = self
                .data
                .notebooks
                .iter()
                .find(|b| b.id == note.bookId)
                .map(|b| b.name.clone())
                .unwrap_or_default();
            rows.push(
                div()
                    .id(SharedString::from(format!("link-picker-row-{index}")))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(7.))
                    .bg(if is_active {
                        theme.accent_soft()
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(|s| s.bg(theme.hover()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.close_link_picker(cx);
                        this.insert_note_link(&id, window, cx);
                    }))
                    .child(
                        lucide(LucideIcon::FileText)
                            .size(px(14.))
                            .text_color(theme.text_3()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(theme.text())
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme.text_3())
                                    .child(book),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if notes.is_empty() {
            rows.push(
                div()
                    .px(px(16.))
                    .py(px(28.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(theme.text_3())
                    .child("No notes match")
                    .into_any_element(),
            );
        }
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_link_picker(cx)))
            .child(
                div()
                    .id("link-picker-card")
                    .w(px(520.))
                    .max_w_full()
                    .h(px(420.))
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(13.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child("Link to note"),
                            )
                            .child(
                                div()
                                    .id("link-picker-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::X).size(px(15.)))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_link_picker(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(9.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                lucide(LucideIcon::Search)
                                    .size(px(14.))
                                    .text_color(theme.text_3()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.))
                                    .text_color(if self.link_picker_query.is_empty() {
                                        theme.text_3()
                                    } else {
                                        theme.text()
                                    })
                                    .child(if self.link_picker_query.is_empty() {
                                        "Search notes…".to_string()
                                    } else {
                                        self.link_picker_query.clone()
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme.text_3())
                                    .child("Esc to close"),
                            ),
                    )
                    .child(
                        div()
                            .id("link-picker-list")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .px(px(8.))
                            .py(px(6.))
                            .track_focus(&self.link_picker_focus)
                            .on_key_down(cx.listener(Self::link_picker_key_down))
                            .children(rows),
                    ),
            )
    }

    fn run_shortcut(
        &mut self,
        id: ShortcutId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.palette_open {
            if id == ShortcutId::Palette {
                self.toggle_palette(&TogglePalette, window, cx);
            }
            return;
        }
        if self.dialog.is_some()
            || self.menu.is_some()
            || self.settings_open
            || self.template_picker_open
            || self.link_picker_open
        {
            return;
        }
        let in_body = self.body_editor.read(cx).focus_handle_ref().is_focused(window);
        let in_title = self.title_editor.read(cx).focus_handle_ref().is_focused(window);
        let text_focused = in_body
            || in_title
            || self.search_focus.is_focused(window)
            || self.dialog_focus.is_focused(window)
            || self.tag_popover_focus.is_focused(window)
            || self.palette_focus.is_focused(window)
            || self.menu_focus.is_focused(window);
        let editor_focused = in_body;
        let not_editable = !text_focused;
        match id {
            ShortcutId::NewNote => self.create_note(window, cx),
            ShortcutId::NewNotebook => {
                self.open_dialog(DialogState::NewNotebook { parent_id: None }, window, cx);
            }
            ShortcutId::Palette => self.toggle_palette(&TogglePalette, window, cx),
            ShortcutId::TemplatePicker => self.open_template_picker(window, cx),
            ShortcutId::Settings => self.open_settings(window, cx),
            ShortcutId::ToggleSidebar => {
                self.data.settings.sidebarVisible = !self.data.settings.sidebarVisible;
                self.persist();
                if !self.data.settings.sidebarVisible {
                    let focus = self.body_editor.read(cx).focus_handle_ref().clone();
                    window.focus(&focus, cx);
                }
                cx.notify();
            }
            ShortcutId::DistractionFree => {
                self.toggle_distraction_free(&ToggleDistractionFree, window, cx)
            }
            ShortcutId::ToggleAppearance => self.toggle_appearance(window, cx),
            ShortcutId::AllNotes => self.set_view(View::All, window, cx),
            ShortcutId::TemplatesView => self.set_view(View::Templates, window, cx),
            ShortcutId::TrashView => self.set_view(View::Trash, window, cx),
            ShortcutId::SearchFocus => {
                window.focus(&self.search_focus, cx);
                cx.notify();
            }
            ShortcutId::SearchGlobal => {
                self.search_global = !self.search_global;
                cx.notify();
            }
            ShortcutId::TogglePreview => self.set_editor_mode(EditorMode::Preview, window, cx),
            ShortcutId::Split => self.set_editor_mode(EditorMode::Split, window, cx),
            ShortcutId::Save => {
                self.persist();
                self.push_toast("Workspace saved", ToastKind::Success, cx);
            }
            ShortcutId::CopyLink => {
                if let Some(note) = self.selected_note().cloned() {
                    let link = format!(
                        "[{}](inkwell://note/{})",
                        if note.title.trim().is_empty() {
                            "Untitled"
                        } else {
                            note.title.trim()
                        },
                        note.id
                    );
                    cx.write_to_clipboard(ClipboardItem::new_string(link));
                    self.push_toast("Note link copied", ToastKind::Success, cx);
                }
            }
            ShortcutId::Bold => {
                if editor_focused {
                    self.apply_format(FormatKind::Bold, window, cx);
                }
            }
            ShortcutId::Italic => {
                if editor_focused {
                    self.apply_format(FormatKind::Italic, window, cx);
                }
            }
            ShortcutId::Strike => {
                if editor_focused {
                    self.apply_format(FormatKind::Strike, window, cx);
                }
            }
            ShortcutId::Code => {
                if editor_focused {
                    self.apply_format(FormatKind::Code, window, cx);
                }
            }
            ShortcutId::CodeBlock => {
                if editor_focused {
                    self.apply_format(FormatKind::CodeBlock, window, cx);
                }
            }
            ShortcutId::Link => {
                if editor_focused {
                    self.apply_format(FormatKind::Link, window, cx);
                }
            }
            ShortcutId::H1 => {
                if editor_focused {
                    self.apply_format(FormatKind::H1, window, cx);
                }
            }
            ShortcutId::H2 => {
                if editor_focused {
                    self.apply_format(FormatKind::H2, window, cx);
                }
            }
            ShortcutId::H3 => {
                if editor_focused {
                    self.apply_format(FormatKind::H3, window, cx);
                }
            }
            ShortcutId::H4 => {
                if editor_focused {
                    self.apply_format(FormatKind::H4, window, cx);
                }
            }
            ShortcutId::Ul => {
                if editor_focused {
                    self.apply_format(FormatKind::Ul, window, cx);
                }
            }
            ShortcutId::Ol => {
                if editor_focused {
                    self.apply_format(FormatKind::Ol, window, cx);
                }
            }
            ShortcutId::Task => {
                if editor_focused {
                    self.apply_format(FormatKind::Task, window, cx);
                }
            }
            ShortcutId::Quote => {
                if editor_focused {
                    self.apply_format(FormatKind::Quote, window, cx);
                }
            }
            ShortcutId::Pin => {
                if not_editable {
                    if let Some(note) = self.selected_note().cloned()
                        && note.deletedAt.is_none()
                        && !note.isTemplate
                    {
                        self.toggle_pin(cx);
                    }
                }
            }
            ShortcutId::Duplicate => {
                if not_editable {
                    if let Some(note) = self.selected_note()
                        && !note.isTemplate
                    {
                        self.duplicate_note(window, cx);
                    }
                }
            }
            ShortcutId::Trash => {
                if not_editable {
                    if let Some(note) = self.selected_note()
                        && note.deletedAt.is_none()
                        && !note.isTemplate
                    {
                        self.trash_selected(window, cx);
                    }
                }
            }
            ShortcutId::SelectAll => {
                if not_editable {
                    self.select_all_visible(window, cx);
                }
            }
            ShortcutId::Back => {
                if not_editable {
                    self.navigate_history(false, window, cx);
                }
            }
            ShortcutId::Forward => {
                if not_editable {
                    self.navigate_history(true, window, cx);
                }
            }
        }
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.link_picker_open = false;
        self.settings_open = true;
        window.focus(&self.settings_focus, cx);
        cx.notify();
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_open = false;
        cx.notify();
    }

    fn set_settings_tab(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.settings_tab = tab;
        cx.notify();
    }

    fn apply_theme(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(theme) = theme::find(id) else {
            return;
        };
        if theme.is_dark() {
            self.data.settings.lastThemeByAppearance.dark = id.to_string();
        } else {
            self.data.settings.lastThemeByAppearance.light = id.to_string();
        }
        self.data.settings.themeId = id.to_string();
        self.persist();
        self.refresh_editor_configs(window, cx);
        cx.notify();
    }

    fn toggle_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current_dark = theme::find(&self.data.settings.themeId)
            .map(|t| t.is_dark())
            .unwrap_or(true);
        let target = if current_dark {
            self.data.settings.lastThemeByAppearance.light.clone()
        } else {
            self.data.settings.lastThemeByAppearance.dark.clone()
        };
        if !target.is_empty() {
            self.apply_theme(&target, window, cx);
        }
    }

    fn refresh_editor_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.persist();
        self.refresh_editor_configs(window, cx);
        cx.notify();
    }

    fn set_editor_font(&mut self, font: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorFont = font.to_string();
        self.refresh_editor_settings(window, cx);
    }

    fn cycle_editor_font(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = match self.data.settings.editorFont.as_str() {
            "sans" => "serif",
            "serif" => "mono",
            _ => "sans",
        };
        self.set_editor_font(next, window, cx);
    }

    fn set_editor_size(&mut self, size: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorFontSize = size.clamp(10, 24);
        self.refresh_editor_settings(window, cx);
    }

    fn cycle_editor_size(&mut self, delta: i32, window: &mut Window, cx: &mut Context<Self>) {
        let size = self.data.settings.editorFontSize + delta as i64;
        self.set_editor_size(size, window, cx);
    }

    fn set_editor_line_height(&mut self, line_height: f64, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.editorLineHeight = (line_height * 10.0).round() / 10.0;
        self.data.settings.editorLineHeight = self.data.settings.editorLineHeight.clamp(1.0, 2.5);
        self.refresh_editor_settings(window, cx);
    }

    fn cycle_editor_line_height(
        &mut self,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lh = self.data.settings.editorLineHeight + delta as f64 * 0.1;
        self.set_editor_line_height(lh, window, cx);
    }

    fn toggle_setting_flag(
        &mut self,
        flag: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match flag {
            "showLineNumbers" => self.data.settings.showLineNumbers = !self.data.settings.showLineNumbers,
            "lineWrapping" => self.data.settings.lineWrapping = !self.data.settings.lineWrapping,
            "showToolbar" => self.data.settings.showToolbar = !self.data.settings.showToolbar,
            "spellcheck" => self.data.settings.spellcheck = !self.data.settings.spellcheck,
            "sidebarVisible" => {
                self.data.settings.sidebarVisible = !self.data.settings.sidebarVisible
            }
            _ => {}
        }
        self.refresh_editor_settings(window, cx);
    }

    fn set_default_status(&mut self, status: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.defaultStatus = status.to_string();
        self.refresh_editor_settings(window, cx);
    }

    fn cycle_default_status(&mut self, direction: i32, window: &mut Window, cx: &mut Context<Self>) {
        let order = ["none", "active", "onHold", "completed", "dropped"];
        let current = self
            .data
            .settings
            .defaultStatus
            .as_str();
        let idx = order
            .iter()
            .position(|s| *s == current)
            .unwrap_or(0) as i32;
        let next = order[((idx + direction + order.len() as i32) % order.len() as i32) as usize];
        self.set_default_status(next, window, cx);
    }

    fn set_sort_order(&mut self, order: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.data.settings.sortOrder = order.to_string();
        self.refresh_editor_settings(window, cx);
    }

    fn cycle_sort_order(&mut self, direction: i32, window: &mut Window, cx: &mut Context<Self>) {
        let order = ["updated", "created", "title"];
        let current = self.data.settings.sortOrder.as_str();
        let idx = order.iter().position(|s| *s == current).unwrap_or(0) as i32;
        let next = order[((idx + direction + order.len() as i32) % order.len() as i32) as usize];
        self.set_sort_order(next, window, cx);
    }

    fn parse_backup(text: &str) -> Result<PersistedData, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| e.to_string())?;
        let data = value
            .get("data")
            .cloned()
            .unwrap_or(value);
        serde_json::from_value(data).map_err(|e| e.to_string())
    }

    fn export_backup(&mut self, _cx: &mut Context<Self>) -> Result<Option<String>, String> {
        let days = now_ms().div_euclid(86_400_000);
        let (y, m, d) = civil_from_days(days);
        let filename = format!("inkwell-backup-{y:04}-{m:02}-{d:02}.json");
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&filename)
            .save_file()
        else {
            return Ok(None);
        };
        let payload = serde_json::json!({
            "version": 1,
            "app": "inkwell",
            "exportedAt": format_iso(now_ms()),
            "data": self.data,
        });
        let text = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(Some(path.display().to_string()))
    }

    fn import_backup_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Inkwell backup", &["json"])
            .pick_file()
        else {
            return;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                self.push_toast(
                    format!("Could not read backup: {err}"),
                    ToastKind::Error,
                    cx,
                );
                return;
            }
        };
        match Self::parse_backup(&text) {
            Ok(data) => {
                self.open_dialog(
                    DialogState::ImportBackup {
                        data: Box::new(data),
                        path: path.display().to_string(),
                    },
                    window,
                    cx,
                );
            }
            Err(err) => {
                self.push_toast(
                    format!("Could not read backup: {err}"),
                    ToastKind::Error,
                    cx,
                );
            }
        }
    }

    fn export_note(&mut self, note_id: &str, markdown: bool, cx: &mut Context<Self>) {
        let Some(note) = self.note_by_id(note_id) else {
            return;
        };
        let (content, ext, label) = if markdown {
            (self.note_to_markdown_text(&note), "md", "Markdown")
        } else {
            (self.note_to_html(&note), "html", "HTML")
        };
        let default_name = safe_filename(&note.title, ext);
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, &content) {
            Ok(_) => {
                self.push_toast(format!("Exported as {label}"), ToastKind::Success, cx)
            }
            Err(err) => self.push_toast(format!("Export failed: {err}"), ToastKind::Error, cx),
        }
    }

    fn note_to_html(&self, note: &Note) -> String {
        let mut body = String::new();
        let options = pulldown_cmark::Options::ENABLE_TABLES
            | pulldown_cmark::Options::ENABLE_STRIKETHROUGH
            | pulldown_cmark::Options::ENABLE_TASKLISTS
            | pulldown_cmark::Options::ENABLE_MATH
            | pulldown_cmark::Options::ENABLE_FOOTNOTES;
        pulldown_cmark::html::push_html(
            &mut body,
            pulldown_cmark::Parser::new_ext(&note.body, options),
        );
        let theme = self.current_theme();
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        format!(
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>\n  body {{ font-family: -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, Helvetica, Arial, sans-serif; color: {}; background: {}; max-width: 780px; margin: 40px auto; padding: 0 24px 80px; line-height: 1.7; }}\n  h1,h2,h3,h4,h5,h6 {{ color: {}; line-height: 1.3; }}\n  code {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 90%; background: {}; padding: 2px 5px; border-radius: 4px; }}\n  pre {{ background: {}; padding: 14px 16px; border-radius: 8px; overflow: auto; }}\n  pre code {{ background: none; padding: 0; }}\n  blockquote {{ border-left: 3px solid {}; margin: 0; padding-left: 14px; color: {}; }}\n  table {{ border-collapse: collapse; width: 100%; }}\n  th,td {{ border: 1px solid {}; padding: 6px 10px; text-align: left; }}\n</style>\n</head>\n<body>\n<h1>{}</h1>\n{}\n</body>\n</html>\n",
            html_escape(title),
            rgba_hex(theme.text()),
            rgba_hex(theme.editor()),
            rgba_hex(theme.text()),
            rgba_hex(theme.code()),
            rgba_hex(theme.code()),
            rgba_hex(theme.accent()),
            rgba_hex(theme.text_2()),
            rgba_hex(theme.border_subtle()),
            html_escape(title),
            body
        )
    }



    fn import_markdown_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md"])
            .pick_files()
        else {
            return;
        };
        if paths.is_empty() {
            return;
        }
        self.import_markdown_paths(paths, window, cx);
    }

    fn import_markdown_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let mut paths = Vec::new();
        collect_markdown_files(&folder, &mut paths);
        if paths.is_empty() {
            self.push_toast(
                "No Markdown files found in that folder".to_string(),
                ToastKind::Error,
                cx,
            );
            return;
        }
        self.import_markdown_paths(paths, window, cx);
    }

    fn notebook_id_by_path(&self, path: &str) -> Option<String> {
        let normalized = path.trim();
        self.data
            .notebooks
            .iter()
            .find(|b| notebook_path(&self.data, &b.id) == normalized)
            .map(|b| b.id.clone())
            .or_else(|| {
                let lower = normalized.to_lowercase();
                self.data
                    .notebooks
                    .iter()
                    .find(|b| notebook_path(&self.data, &b.id).to_lowercase() == lower)
                    .map(|b| b.id.clone())
            })
    }

    fn import_markdown_paths(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let default_book = self.default_book_id();
        let mut created: Vec<(String, String)> = Vec::new();
        for path in paths {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let (fm_title, tag_names, fm_status, fm_notebook, body) =
                parse_import_frontmatter(&text);
            let fallback = std::path::Path::new(&path)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Untitled".to_string());
            let title = fm_title.or_else(|| first_h1(&body)).unwrap_or(fallback);
            let book_id = fm_notebook
                .as_deref()
                .and_then(|p| self.notebook_id_by_path(p))
                .unwrap_or_else(|| default_book.clone());
            let mut tag_ids = Vec::new();
            for name in &tag_names {
                tag_ids.push(self.ensure_tag(name));
            }
            let status = fm_status
                .filter(|status| STATUS_ORDER.contains(&status.as_str()))
                .unwrap_or_else(|| self.data.settings.defaultStatus.clone());
            let ts = now_ms();
            let id = self.new_note_id();
            self.data.notes.push(Note {
                id: id.clone(),
                title: title.trim().to_string(),
                body,
                bookId: book_id.clone(),
                tags: tag_ids,
                status,
                pinned: false,
                createdAt: ts,
                updatedAt: ts,
                deletedAt: None,
                isTemplate: false,
                trashedFromBookId: None,
            });
            created.push((id, book_id));
        }
        let Some((first_id, first_book)) = created.first().cloned() else {
            return;
        };
        self.data.settings.lastBookId = first_book.clone();
        self.view = View::Notebook(first_book);
        self.search.clear();
        self.search_global = true;
        self.select_note(Some(first_id), window, cx);
        self.persist();
        self.push_toast(
            if created.len() == 1 {
                "Imported 1 note".to_string()
            } else {
                format!("Imported {} notes", created.len())
            },
            ToastKind::Success,
            cx,
        );
    }

    fn setting_row(&self, theme: &Theme, label: &str, control: impl IntoElement) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .py(px(10.))
            .border_b_1()
            .border_color(theme.border_subtle())
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.text())
                    .child(label.to_string()),
            )
            .child(control)
    }

    fn setting_button(
        &self,
        theme: &Theme,
        label: &str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(SharedString::from(format!("setting-btn-{}", label.replace(' ', "-"))))
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .gap(px(5.))
            .bg(theme.hover())
            .text_size(px(12.))
            .text_color(theme.text())
            .cursor_pointer()
            .hover(|s| s.bg(theme.hover_strong()))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _event: &gpui::ClickEvent, window, cx| {
                on_click(this, window, cx);
            }))
    }

    fn theme_button(
        &self,
        theme: &Theme,
        active: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = theme.id.clone();
        let name = theme.name.clone();
        let dark = theme.is_dark();
        div()
            .id(SharedString::from(format!("settings-theme-{id}")))
            .w(px(148.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(8.))
            .border_1()
            .border_color(if active {
                theme.accent()
            } else {
                theme.border_subtle()
            })
            .bg(if active {
                theme.accent_soft()
            } else {
                theme.code()
            })
            .cursor_pointer()
            .hover(|s| s.border_color(theme.accent()))
            .child(
                div()
                    .flex()
                    .gap(px(3.))
                    .child(
                        div()
                            .h(px(18.))
                            .flex_1()
                            .rounded(px(4.))
                            .bg(theme.sidebar),
                    )
                    .child(
                        div()
                            .h(px(18.))
                            .flex_1()
                            .rounded(px(4.))
                            .bg(theme.list),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text())
                            .child(name),
                    )
                    .child(
                        div()
                            .size(px(7.))
                            .rounded_full()
                            .bg(if dark { theme.text_2() } else { theme.accent() }),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_theme(&id, window, cx);
            }))
    }

    fn render_settings_content(
        &self,
        tab: SettingsTab,
        theme: &Theme,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let live = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_none() && !n.isTemplate)
            .count();
        let trashed = self
            .data
            .notes
            .iter()
            .filter(|n| n.deletedAt.is_some() && !n.isTemplate)
            .count();
        let templates = self
            .data
            .notes
            .iter()
            .filter(|n| n.isTemplate && n.deletedAt.is_none())
            .count();
        match tab {
            SettingsTab::General => div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(self.setting_row(
                    theme,
                    "Notes",
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child(format!(
                            "{live} active · {templates} templates · {trashed} in Trash"
                        )),
                ))
                .child(self.setting_row(
                    theme,
                    "Notebooks & tags",
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child(format!("{} notebooks · {} tags", self.data.notebooks.len(), self.data.tags.len())),
                ))
                .child(self.setting_row(
                    theme,
                    "Sidebar",
                    self.setting_button(
                        theme,
                        if self.data.settings.sidebarVisible {
                            "Hide sidebar"
                        } else {
                            "Show sidebar"
                        },
                        |this, window, cx| {
                            this.data.settings.sidebarVisible =
                                !this.data.settings.sidebarVisible;
                            this.refresh_editor_settings(window, cx);
                        },
                        cx,
                    )
                    .into_any_element(),
                ))
                .child(self.setting_row(
                    theme,
                    "Appearance",
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme.text_2())
                                .child(
                                    theme::find(&self.data.settings.themeId)
                                        .map(|t| t.name.clone())
                                        .unwrap_or_default(),
                                ),
                        )
                        .child(
                            self.setting_button(
                                theme,
                                "Toggle appearance",
                                |this, window, cx| this.toggle_appearance(window, cx),
                                cx,
                            )
                            .into_any_element(),
                        ),
                ))
                .child(self.setting_row(
                    theme,
                    "Data file",
                    div()
                        .text_size(px(11.))
                        .font_family("Menlo")
                        .text_color(theme.text_3())
                        .text_ellipsis()
                        .child(crate::persist::data_path().display().to_string()),
                ))
                .into_any_element(),
            SettingsTab::Appearance => {
                let themes = theme::themes();
                let mut grid = div()
                    .id("settings-theme-grid")
                    .flex()
                    .flex_wrap()
                    .gap(px(8.));
                for t in &themes {
                    let active = t.id == self.data.settings.themeId;
                    grid = grid.child(self.theme_button(t, active, cx));
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child("Theme"),
                    )
                    .child(grid)
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.5))
                            .text_color(theme.text_3())
                            .child(
                                "The theme applies immediately. The last used theme for each appearance is remembered.",
                            ),
                    )
                    .into_any_element()
            }
            SettingsTab::Editing => {
                let font_label = match self.data.settings.editorFont.as_str() {
                    "sans" => "Sans",
                    "serif" => "Serif",
                    _ => "Mono",
                };
                let mode_label = match self.data.settings.editorMode.as_str() {
                    "split" => "Split",
                    "preview" => "Preview",
                    _ => "Edit",
                };
                let default_label = match self.data.settings.defaultStatus.as_str() {
                    "active" => "Active",
                    "onHold" => "On Hold",
                    "completed" => "Completed",
                    "dropped" => "Dropped",
                    _ => "No status",
                };
                let sort_label = match self.data.settings.sortOrder.as_str() {
                    "created" => "Created",
                    "title" => "Title",
                    _ => "Last updated",
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.setting_row(
                        theme,
                        "Editor font",
                        self.setting_button(
                            theme,
                            font_label,
                            |this, window, cx| this.cycle_editor_font(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Font size",
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                self.setting_button(
                                    theme,
                                    "−",
                                    |this, window, cx| this.cycle_editor_size(-1, window, cx),
                                    cx,
                                )
                                .into_any_element(),
                            )
                            .child(
                                div()
                                    .min_w(px(28.))
                                    .text_center()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(self.data.settings.editorFontSize.to_string()),
                            )
                            .child(
                                self.setting_button(
                                    theme,
                                    "+",
                                    |this, window, cx| this.cycle_editor_size(1, window, cx),
                                    cx,
                                )
                                .into_any_element(),
                            ),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line height",
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                self.setting_button(
                                    theme,
                                    "−",
                                    |this, window, cx| {
                                        this.cycle_editor_line_height(-1, window, cx)
                                    },
                                    cx,
                                )
                                .into_any_element(),
                            )
                            .child(
                                div()
                                    .min_w(px(28.))
                                    .text_center()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(format!(
                                        "{:.1}",
                                        self.data.settings.editorLineHeight
                                    )),
                            )
                            .child(
                                self.setting_button(
                                    theme,
                                    "+",
                                    |this, window, cx| {
                                        this.cycle_editor_line_height(1, window, cx)
                                    },
                                    cx,
                                )
                                .into_any_element(),
                            ),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line numbers",
                        self.setting_button(
                            theme,
                            if self.data.settings.showLineNumbers {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("showLineNumbers", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Line wrapping",
                        self.setting_button(
                            theme,
                            if self.data.settings.lineWrapping {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("lineWrapping", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Format toolbar",
                        self.setting_button(
                            theme,
                            if self.data.settings.showToolbar {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("showToolbar", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Spellcheck",
                        self.setting_button(
                            theme,
                            if self.data.settings.spellcheck {
                                "On"
                            } else {
                                "Off"
                            },
                            |this, window, cx| {
                                this.toggle_setting_flag("spellcheck", window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Editor mode",
                        self.setting_button(
                            theme,
                            mode_label,
                            |this, _window, cx| {
                                let mode = if this.data.settings.editorMode == "split" {
                                    "edit"
                                } else if this.data.settings.editorMode == "preview" {
                                    "split"
                                } else {
                                    "preview"
                                };
                                this.data.settings.editorMode = mode.to_string();
                                this.persist();
                                cx.notify();
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Default status",
                        self.setting_button(
                            theme,
                            default_label,
                            |this, window, cx| {
                                this.cycle_default_status(1, window, cx)
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Sort order",
                        self.setting_button(
                            theme,
                            sort_label,
                            |this, window, cx| this.cycle_sort_order(1, window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .into_any_element()
            }
            SettingsTab::Keymap => {
                let rows: [(&str, &str, &str); 20] = [
                    ("⌘N", "Ctrl N", "New note"),
                    ("⌘⇧N", "Ctrl Shift N", "New notebook"),
                    ("⌘K", "Ctrl K", "Command palette"),
                    ("⌘T", "Ctrl T", "Template picker"),
                    ("⌘,", "Ctrl ,", "Settings"),
                    ("⌘/", "Ctrl /", "Toggle sidebar"),
                    ("⌘⇧D", "Ctrl Shift D", "Distraction-free"),
                    ("⌘1 / ⌘2 / ⌘3", "Ctrl 1 / 2 / 3", "All notes / Templates / Trash"),
                    ("⌘⇧F", "Ctrl Shift F", "Focus search"),
                    ("⌘E", "Ctrl E", "Preview"),
                    ("⌘P", "Ctrl P", "Split preview"),
                    ("⌘S", "Ctrl S", "Save workspace"),
                    ("⌥⌘L", "Ctrl Alt L", "Copy note link"),
                    ("⌘⇧P", "Ctrl Shift P", "Pin / unpin note"),
                    ("⌘D", "Ctrl D", "Duplicate note"),
                    ("⌘⌫", "Ctrl Backspace", "Move to Trash"),
                    ("⌘A", "Ctrl A", "Select all notes"),
                    ("⌘← / ⌘→", "Alt + ← / →", "Back / forward"),
                    ("⌘B / ⌘I / ⌘⇧X", "Ctrl B / I / Shift X", "Bold / italic / strikethrough"),
                    ("⌘⇧C / ⌥⌘C", "Ctrl Shift C / Alt Ctrl C", "Code / code block"),
                ];
                let mut list = div()
                    .id("settings-keymap")
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .overflow_y_scroll()
                    .max_h(px(380.));
                for (mac, other, action) in rows {
                    let keys = if cfg!(target_os = "macos") {
                        mac
                    } else {
                        other
                    };
                    list = list.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .py(px(6.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .font_family("Menlo")
                                    .text_size(px(11.))
                                    .text_color(theme.accent_text())
                                    .child(keys.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_2())
                                    .child(action.to_string()),
                            ),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text())
                            .child("Keyboard shortcuts"),
                    )
                    .child(list)
                    .into_any_element()
            }
            SettingsTab::Data => {
                let data_path = crate::persist::data_path().display().to_string();
                let backup_path = crate::persist::backup_path().display().to_string();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_2())
                            .child("Backup and restore your workspace. Backups are JSON files next to the data file."),
                    )
                    .child(self.setting_row(
                        theme,
                        "Export backup",
                        self.setting_button(
                            theme,
                            "Export Backup…",
                            |this, _window, cx| {
                                match this.export_backup(cx) {
                                    Ok(Some(path)) => this.push_toast(
                                        format!("Backup exported: {path}"),
                                        ToastKind::Success,
                                        cx,
                                    ),
                                    Ok(None) => {}
                                    Err(err) => this.push_toast(
                                        format!("Export failed: {err}"),
                                        ToastKind::Error,
                                        cx,
                                    ),
                                }
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import backup",
                        self.setting_button(
                            theme,
                            "Import Backup…",
                            |this, window, cx| this.import_backup_dialog(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import Markdown",
                        self.setting_button(
                            theme,
                            "Import Markdown files…",
                            |this, window, cx| this.import_markdown_files(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Import Folder",
                        self.setting_button(
                            theme,
                            "Import Folder…",
                            |this, window, cx| this.import_markdown_folder(window, cx),
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Data file",
                        div()
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(data_path),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Automatic backup",
                        div()
                            .text_size(px(11.))
                            .font_family("Menlo")
                            .text_color(theme.text_3())
                            .text_ellipsis()
                            .child(backup_path),
                    ))
                    .child(self.setting_row(
                        theme,
                        "Reset workspace",
                        self.setting_button(
                            theme,
                            "Reset Workspace…",
                            |this, window, cx| {
                                this.open_dialog(DialogState::ResetDemo, window, cx);
                            },
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .into_any_element()
            }
            SettingsTab::About => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text())
                        .child("Inkwell"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .child("A completely native Rust/GPUI desktop notebook."),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_3())
                        .child("Version 0.1.0 · built with GPUI, pulldown-cmark and syntect."),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_family("Menlo")
                        .text_color(theme.text_3())
                        .child(crate::persist::data_path().display().to_string()),
                )
                .into_any_element(),
        }
    }

    fn render_settings(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if !self.settings_open {
            return div();
        }
        let theme = self.current_theme();
        let tabs = [
            SettingsTab::General,
            SettingsTab::Appearance,
            SettingsTab::Editing,
            SettingsTab::Keymap,
            SettingsTab::Data,
            SettingsTab::About,
        ];
        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for tab in tabs {
            let active = self.settings_tab == tab;
            let id = tab.label();
            tab_buttons.push(
                div()
                    .id(SharedString::from(format!("settings-tab-{id}")))
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(6.))
                    .text_size(px(12.5))
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(if active { theme.text() } else { theme.text_2() })
                    .bg(if active { theme.active_neutral() } else { rgba(0x00000000) })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()))
                    .child(tab.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_settings_tab(tab, cx);
                    }))
                    .into_any_element(),
            );
        }
        let content = self.render_settings_content(self.settings_tab, &theme, window, cx);
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_settings(cx)))
            .child(
                div()
                    .id("settings-card")
                    .w(px(760.))
                    .max_w_full()
                    .h(px(560.))
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .track_focus(&self.settings_focus)
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "escape" {
                            this.close_settings(cx);
                        }
                    }))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.))
                            .py(px(14.))
                            .border_b_1()
                            .border_color(theme.border_subtle())
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text())
                                    .child("Settings"),
                            )
                            .child(
                                div()
                                    .id("settings-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::X).size(px(15.)))
                                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
                            ),
                    )
                    .child(
                        div()
                            .id("settings-tabs")
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .w(px(190.))
                            .px(px(10.))
                            .py(px(12.))
                            .overflow_y_scroll()
                            .children(tab_buttons),
                    )
                    .child(
                        div()
                            .id("settings-content")
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_y_scroll()
                            .px(px(20.))
                            .py(px(12.))
                            .child(content),
                    ),
            )
    }

    fn render_dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.current_theme();
        let Some(dialog) = self.dialog.clone() else {
            return div();
        };
        let (heading, subtitle, icon, submit_label, danger, disabled) =
            self.dialog_meta(&dialog);
        let body = self.dialog_body(&dialog, &theme, window, cx);
        let cancel_id = "dialog-cancel";
        let submit_id = "dialog-submit";
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(rgba(0x00000080))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.close_dialog(cx);
            }))
            .child(
                div()
                    .id("dialog-card")
                    .w(px(460.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .bg(theme.elevated())
                    .border_1()
                    .border_color(theme.border())
                    .shadow_lg()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_start()
                            .gap(px(11.))
                            .px(px(20.))
                            .py(px(16.))
                            .child(
                                div()
                                    .size(px(30.))
                                    .rounded(px(8.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme.hover())
                                    .text_color(if danger {
                                        theme.danger_text()
                                    } else {
                                        theme.text_2()
                                    })
                                    .child(lucide(icon).size(px(17.))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(px(15.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .line_height(relative(1.35))
                                                    .text_color(theme.text())
                                                    .child(heading),
                                            )
                                            .child(if subtitle.is_empty() {
                                                div()
                                            } else {
                                                div()
                                                    .text_size(px(12.))
                                                    .line_height(relative(1.45))
                                                    .text_color(theme.text_3())
                                                    .child(subtitle)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("dialog-close")
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.text_3())
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                                    .child(lucide(LucideIcon::X).size(px(15.)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close_dialog(cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("dialog-body")
                            .flex_none()
                            .overflow_y_scroll()
                            .px(px(20.))
                            .py(px(4.))
                            .child(body),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_end()
                            .flex_wrap()
                            .gap(px(8.))
                            .px(px(20.))
                            .py(px(16.))
                            .child(
                                div()
                                    .id(cancel_id)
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
                                    .hover(|s| s.bg(theme.hover_strong()))
                                    .child("Cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close_dialog(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id(submit_id)
                                    .h(px(32.))
                                    .px(px(13.))
                                    .rounded(px(7.))
                                    .bg(if danger { theme.danger() } else { theme.accent() })
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if danger { rgba(0xFFFFFFFF) } else { theme.accent_contrast() })
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .opacity(if disabled { 0.5 } else { 1.0 })
                                    .hover(|s| {
                                        if !disabled {
                                            if danger {
                                                s.bg(theme.danger())
                                            } else {
                                                s.bg(theme.accent())
                                            }
                                        } else {
                                            s
                                        }
                                    })
                                    .child(submit_label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if !disabled {
                                            this.submit_dialog(window, cx);
                                        }
                                    })),
                            ),
                    ),
            )
    }

    fn render_toasts(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.current_theme();
        if self.toasts.is_empty() {
            return div().into_any_element();
        }
        let mut stack = div()
            .absolute()
            .right(px(16.))
            .bottom(px(16.))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(8.))
            .max_w(px(380.));
        for toast in &self.toasts {
            let id = toast.id;
            let message = toast.message.clone();
            let icon = match toast.kind {
                ToastKind::Success => LucideIcon::CircleCheck,
                ToastKind::Error => LucideIcon::TriangleAlert,
                ToastKind::Info => LucideIcon::Info,
            };
            let color = match toast.kind {
                ToastKind::Success => theme.success(),
                ToastKind::Error => theme.danger_text(),
                ToastKind::Info => theme.text_2(),
            };
            let mut toast_element = div()
                .id(format!("toast-{id}"))
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(10.))
                .bg(theme.elevated())
                .border_1()
                .border_color(theme.border())
                .shadow_md()
                .child(lucide(icon).size(px(16.)).flex_shrink_0().text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(12.5))
                        .line_height(relative(1.4))
                        .text_color(theme.text())
                        .child(message),
                )
                .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                    this.dismiss_toast(id, cx);
                }));
            let toast_action: Option<(String, ToastAction)> = toast.action.clone();
            if let Some((label, action)) = toast_action {
                let id_action = id;
                let payload = action;
                toast_element = toast_element.child(
                    div()
                        .id("toast-action")
                        .h(px(24.))
                        .px(px(9.))
                        .rounded(px(6.))
                        .bg(theme.accent_soft())
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.accent_text())
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.hover_strong()))
                        .child(label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.dismiss_toast(id_action, cx);
                            this.run_toast_action(payload.clone(), window, cx);
                        })),
                );
            }
            toast_element = toast_element.child(
                div()
                    .id("toast-close")
                    .size(px(20.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.text_3())
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.hover()).text_color(theme.text()))
                    .child(lucide(LucideIcon::X).size(px(13.)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dismiss_toast(id, cx);
                    })),
            );
            stack = stack.child(toast_element);
        }
        stack.into_any_element()
    }
}

impl Render for InkwellShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            if self.data.settings.sidebarVisible {
                root = root.child(self.render_sidebar(cx));
            }
            root = root.child(self.render_list(window, cx));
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
        if self.menu.is_some() {
            root = root.child(self.render_menu(cx));
        }
        if self.settings_open {
            root = root.child(self.render_settings(window, cx));
        }
        if self.template_picker_open {
            root = root.child(self.render_template_picker(cx));
        }
        if self.link_picker_open {
            root = root.child(self.render_link_picker(cx));
        }
        if self.dialog.is_some() {
            root = root.child(self.render_dialog(window, cx));
        }
        root = root.child(self.render_toasts(cx));
        root
    }
}

impl InkwellShell {
    fn new_note_action(&mut self, _: &NewNote, window: &mut Window, cx: &mut Context<Self>) {
        self.create_note(window, cx);
    }

    fn open_settings_action(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(window, cx);
    }
}

macro_rules! bind_mod {
    ($cx:expr, $id:expr, $key:literal) => {
        if cfg!(target_os = "macos") {
            bind_run($cx, $id, concat!("cmd-", $key));
        } else {
            bind_run($cx, $id, concat!("ctrl-", $key));
        }
    };
    ($cx:expr, $id:expr, $key:literal, shift) => {
        if cfg!(target_os = "macos") {
            bind_run($cx, $id, concat!("cmd-shift-", $key));
        } else {
            bind_run($cx, $id, concat!("ctrl-shift-", $key));
        }
    };
    ($cx:expr, $id:expr, $key:literal, alt) => {
        if cfg!(target_os = "macos") {
            bind_run($cx, $id, concat!("cmd-alt-", $key));
        } else {
            bind_run($cx, $id, concat!("ctrl-alt-", $key));
        }
    };
    ($cx:expr, $id:expr, $key:literal, shift, alt) => {
        if cfg!(target_os = "macos") {
            bind_run($cx, $id, concat!("cmd-shift-alt-", $key));
        } else {
            bind_run($cx, $id, concat!("ctrl-shift-alt-", $key));
        }
    };
}

fn bind_run(cx: &mut App, id: ShortcutId, keystroke: &'static str) {
    cx.bind_keys([KeyBinding::new(keystroke, RunShortcut { id }, None)]);
}

fn bind_shortcuts(cx: &mut App) {
    bind_mod!(cx, ShortcutId::NewNote, "n");
    bind_mod!(cx, ShortcutId::NewNotebook, "n", shift);
    bind_mod!(cx, ShortcutId::Palette, "k");
    bind_mod!(cx, ShortcutId::TemplatePicker, "t");
    bind_mod!(cx, ShortcutId::Settings, "comma");
    bind_mod!(cx, ShortcutId::ToggleSidebar, "/");
    bind_mod!(cx, ShortcutId::DistractionFree, "d", shift);
    bind_mod!(cx, ShortcutId::ToggleAppearance, "t", alt);
    bind_mod!(cx, ShortcutId::AllNotes, "1");
    bind_mod!(cx, ShortcutId::TemplatesView, "2");
    bind_mod!(cx, ShortcutId::TrashView, "3");
    bind_mod!(cx, ShortcutId::SearchFocus, "f", shift);
    bind_mod!(cx, ShortcutId::SearchGlobal, "f", shift, alt);
    bind_mod!(cx, ShortcutId::TogglePreview, "e");
    bind_mod!(cx, ShortcutId::Split, "p");
    bind_mod!(cx, ShortcutId::Save, "s");
    bind_mod!(cx, ShortcutId::CopyLink, "l", alt);
    // Editor formatting (active while the body editor has focus).
    bind_mod!(cx, ShortcutId::Bold, "b");
    bind_mod!(cx, ShortcutId::Italic, "i");
    bind_mod!(cx, ShortcutId::Strike, "x", shift);
    bind_mod!(cx, ShortcutId::Code, "c", shift);
    bind_mod!(cx, ShortcutId::CodeBlock, "c", alt);
    bind_mod!(cx, ShortcutId::Link, "k", shift);
    bind_mod!(cx, ShortcutId::H1, "1", alt);
    bind_mod!(cx, ShortcutId::H2, "2", alt);
    bind_mod!(cx, ShortcutId::H3, "3", alt);
    bind_mod!(cx, ShortcutId::H4, "4", alt);
    bind_mod!(cx, ShortcutId::Ul, "8", shift);
    bind_mod!(cx, ShortcutId::Ol, "7", shift);
    bind_mod!(cx, ShortcutId::Task, "9", shift);
    bind_mod!(cx, ShortcutId::Quote, "period", shift);
    // Note list / browsing (only when not editing).
    bind_mod!(cx, ShortcutId::Pin, "p", shift);
    bind_mod!(cx, ShortcutId::Duplicate, "d");
    bind_mod!(cx, ShortcutId::Trash, "backspace");
    bind_mod!(cx, ShortcutId::SelectAll, "a");
    if cfg!(target_os = "macos") {
        bind_run(cx, ShortcutId::Back, "cmd-left");
        bind_run(cx, ShortcutId::Forward, "cmd-right");
    } else {
        bind_run(cx, ShortcutId::Back, "alt-left");
        bind_run(cx, ShortcutId::Forward, "alt-right");
    }
}

fn run() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            editor::bind_keys(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-comma", OpenSettings, None),
                KeyBinding::new("ctrl-comma", OpenSettings, None),
            ]);
            bind_shortcuts(cx);
            let bounds = Bounds::centered(None, size(px(1360.), px(880.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(1000.), px(640.))),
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

#[cfg(test)]
mod import_frontmatter_tests {
    use super::parse_import_frontmatter;

    #[test]
    fn parses_frontmatter_title_tags_status_and_notebook() {
        let text = "---
title: Imported
tags: [rust, notes]
status: active
notebook: Inbox
---
# Body

Text.
";
        let (title, tags, status, notebook, body) = parse_import_frontmatter(text);
        assert_eq!(title.as_deref(), Some("Imported"));
        assert_eq!(tags, vec!["rust", "notes"]);
        assert_eq!(status.as_deref(), Some("active"));
        assert_eq!(notebook.as_deref(), Some("Inbox"));
        assert!(body.starts_with("# Body"));
    }

    #[test]
    fn parses_block_list_tags_and_no_frontmatter() {
        let text = "Some text
";
        let (title, tags, status, notebook, body) = parse_import_frontmatter(text);
        assert_eq!(title, None);
        assert!(tags.is_empty());
        assert_eq!(status, None);
        assert_eq!(notebook, None);
        assert_eq!(body, text);

        let with_block = "---
tags:
  - one
  - two
---
Body
";
        let (_, tags, _, _, body) = parse_import_frontmatter(with_block);
        assert_eq!(tags, vec!["one", "two"]);
        assert_eq!(body, "Body
");
    }
}
