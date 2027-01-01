mod transfer;
mod link_picker;
mod template_actions;
mod menus;
mod menubar;
mod tags;
mod dialogs;
mod organize;
mod navigation;
mod notes;
mod sidebar;
mod note_list;
mod markdown;
mod rich_preview;
mod editor_view;
mod overlays;
mod settings;
mod shortcuts;

use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Div, Entity, FocusHandle, FontWeight,
    HighlightStyle, KeyBinding, KeyDownEvent, MouseButton, Point, Render, Rgba, SharedString,
    ScrollHandle, StyledText, Subscription, TitlebarOptions, Window, Pixels,
    WindowBounds, WindowOptions, actions, anchored, deferred, div, point, prelude::*, px, relative,
    rgb, rgba, size,
};
use gpui_icons::{LucideAssetSource, LucideIcon, lucide};
use gpui_platform::application;

use crate::{data, editor, highlight, preview, search, templates, theme};

use data::{Note, PersistedData, civil_from_days};
use editor::{EditorConfig, FormatKind, TextEditor};
use highlight::Span as HighlightSpan;
use preview::{Block, Inline};
use theme::Theme;

#[cfg(target_os = "macos")]
const TRAFFIC_LIGHT_LEFT: f32 = 8.;

fn header_left_padding(window: &Window, leftmost: bool, padding: f32) -> Pixels {
    #[cfg(target_os = "macos")]
    if leftmost && !window.is_fullscreen() && !window.is_simple_fullscreen() {
        // The native buttons are 14 pt across with 23 pt between origins.
        return px(padding.max(TRAFFIC_LIGHT_LEFT + 2. * 23. + 14. + 10.));
    }
    let _ = (window, leftmost);
    px(padding)
}

fn icon_tooltip(theme: &Theme, label: &'static str) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + use<> {
    let theme = theme.clone();
    move |_, cx| cx.new(|_| IconTooltip { theme: theme.clone(), label }).into()
}

struct IconTooltip {
    theme: Theme,
    label: &'static str,
}

impl IconTooltip {
    fn label(theme: &Theme, label: &'static str) -> Div {
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(5.))
            .border_1()
            .border_color(theme.border())
            .bg(theme.elevated())
            .text_color(theme.text())
            .text_size(px(12.))
            .whitespace_nowrap()
            .child(label)
    }
}

impl Render for IconTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Self::label(&self.theme, self.label)
    }
}

/// Floating label shown when an icon-only control has keyboard focus.
/// Positioned above-left of the control's bottom-left corner, in window
/// coordinates, so it stays inside the window and near the control.
fn focus_icon_tooltip(
    theme: &Theme,
    label: &'static str,
    bottom_left: (f32, f32),
) -> AnyElement {
    let theme = theme.clone();
    deferred(
        anchored()
            .anchor(gpui::Anchor::BottomRight)
            .position(point(px(bottom_left.0 - 4.), px(bottom_left.1 - 4.)))
            .snap_to_window()
            .child(IconTooltip::label(&theme, label)),
    )
    .into_any_element()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShortcutId {
    NewNote,
    NewNotebook,
    Palette,
    TemplatePicker,
    Settings,
    ToggleSidebar,
    ToggleNoteList,
    DistractionFree,
    ToggleAppearance,
    AllNotes,
    TemplatesView,
    TrashView,
    SearchFocus,
    SearchGlobal,
    FindInNote,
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
    DeletePermanently,
    SelectAll,
    Fullscreen,
    Minimize,
    Zoom,
    BringAllToFront,
}

actions!(
    inkwell,
    [
        TogglePalette,
        DismissPalette,
        NewNote,
        ToggleDistractionFree,
        OpenSettings,
        Quit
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

fn icon_color(icon: LucideIcon, size: f32, color: Rgba) -> impl gpui::IntoElement {
    lucide(icon).size(px(size)).text_color(color)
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
pub(crate) enum View {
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
pub(crate) enum EditorMode {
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
pub(crate) enum MoveMode {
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
    Plugins,
    About,
}

impl SettingsTab {
    fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Editing => "Editing",
            SettingsTab::Keymap => "Keymap",
            SettingsTab::Data => "Data & Backup",
            SettingsTab::Plugins => "Plugins",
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
    ManageTags,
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

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum MenuAction {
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
    ImportBackup,
    ImportMarkdownFiles,
    ImportMarkdownFolder,
    ExportBackup,
    CloseWindow,
    SetEditorMode(EditorMode),
    OpenNote(String),
    OpenNotebook(String),
    ManageTags,
    SetBackupInterval(u64),
    SetEditorFont(&'static str),
    SetDefaultStatus(&'static str),
    SetSortOrder(&'static str),
}

#[derive(Debug, Clone, PartialEq, gpui::Action)]
#[action(namespace = inkwell, no_json)]
pub struct AppMenuAction(pub MenuAction);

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

/// Delete the word before the end of `text` (Option-Delete semantics).
fn delete_last_word(text: &mut String) {
    while text.chars().next_back().is_some_and(|c| c.is_whitespace()) {
        text.pop();
    }
    while text.chars().next_back().is_some_and(|c| !c.is_whitespace()) {
        text.pop();
    }
}

/// Apply the standard macOS deletion keystrokes to one of the app's simple
/// single-line text fields (search, dialog names, palette and picker queries).
///
/// These fields keep their caret at the end of the value, so the
/// delete-to-beginning-of-line shortcuts clear the whole field. Returns
/// `true` when the keystroke was a deletion and has been applied.
fn apply_field_deletion(text: &mut String, ks: &gpui::Keystroke) -> bool {
    let command = ks.modifiers.platform || ks.modifiers.control;
    match ks.key.as_str() {
        "backspace" => {
            if command {
                text.clear();
            } else if ks.modifiers.alt {
                delete_last_word(text);
            } else {
                text.pop();
            }
            true
        }
        "delete" => {
            // Forward delete removes nothing at the end of the buffer, but the
            // Command/Option variants still clear the field, as on macOS.
            if command || ks.modifiers.alt {
                text.clear();
                true
            } else {
                false
            }
        }
        _ => false,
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
    dialog_editor: Entity<TextEditor>,
    dialog_icon: String,
    dialog_color: String,
    dialog_target: String,
    dialog_error: Option<String>,
    dialog_focus: FocusHandle,
    toasts: Vec<Toast>,
    toast_counter: u64,
    tag_popover_open: bool,
    tag_popover_query: String,
    tag_popover_active: usize,
    tag_popover_pos: Point<Pixels>,
    tag_editor: Entity<TextEditor>,
    last_backup: Option<i64>,
    backup_error: Option<String>,
    menu: Option<AppMenu>,
    menu_active: Option<usize>,
    menu_focus: FocusHandle,
    native_menu_sig: u64,
    settings_open: bool,
    settings_tab: SettingsTab,
    settings_focus: FocusHandle,
    settings_scroll: ScrollHandle,
    template_selected_key: Option<String>,
    template_picker_open: bool,
    template_picker_active: usize,
    template_picker_focus: FocusHandle,
    template_picker_scroll: ScrollHandle,
    template_picker_query: String,
    template_picker_target: Option<String>,
    link_picker_open: bool,
    link_picker_query: String,
    link_picker_active: usize,
    link_picker_focus: FocusHandle,
    link_picker_scroll: ScrollHandle,
    editor_mode: EditorMode,
    distraction_free: bool,
    title_editor: Entity<TextEditor>,
    body_editor: Entity<TextEditor>,
    pin_focus: FocusHandle,
    mode_focus: [FocusHandle; 3],
    more_focus: FocusHandle,
    preview_cache: Option<(String, Vec<Block>)>,
    preview_scroll: ScrollHandle,
    diagram_zoom: HashMap<u64, f32>,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    palette_focus: FocusHandle,
    palette_scroll: ScrollHandle,
    search_focus: FocusHandle,
    list_focus: FocusHandle,
    find_open: bool,
    find_query: String,
    find_focus: FocusHandle,
    sidebar_scroll: ScrollHandle,
    note_list_scroll: ScrollHandle,
    editor_scroll: ScrollHandle,
    overlay_return_focus: Option<FocusHandle>,
    overlay_focus_pending: bool,
    caret_scroll_pending: bool,
    last_caret_key: (usize, usize, usize, usize),
    root_focus: FocusHandle,
    sidebar_footer_focus: [FocusHandle; 3],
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
        let list_focus = cx.focus_handle();
        let find_focus = cx.focus_handle();
        let dialog_focus = cx.focus_handle();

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

        let mut tag_config = EditorConfig::title(theme::find(&data.settings.themeId).unwrap_or_else(|| theme::find("midnight").unwrap()), None);
        tag_config.font_size = px(12.5);
        tag_config.line_height = px(20.);
        tag_config.font_weight = FontWeight::NORMAL;
        tag_config.placeholder = "Find or create a tag…".into();
        let tag_editor = cx.new(|cx| TextEditor::new(tag_config, "", cx));
        let mut dialog_config = EditorConfig::title(theme::find(&data.settings.themeId).unwrap_or_else(|| theme::find("midnight").unwrap()), None);
        dialog_config.font_size = px(12.5);
        dialog_config.line_height = px(20.);
        dialog_config.font_weight = FontWeight::NORMAL;
        dialog_config.placeholder = "Name".into();
        let dialog_editor = cx.new(|cx| TextEditor::new(dialog_config, "", cx));
        let dialog_sub = cx.observe(&dialog_editor, |this, editor, cx| {
            if this.dialog.is_some() {
                let name = editor.read(cx).content().to_string();
                if this.dialog_name != name {
                    this.dialog_name = name;
                    this.dialog_error = None;
                    cx.notify();
                }
            }
        });
        let tag_sub = cx.observe(&tag_editor, |this, editor, cx| {
            let query = editor.read(cx).content().to_string();
            if this.tag_popover_open && this.tag_popover_query != query {
                this.tag_popover_query = query;
                this.tag_popover_active = 0;
                cx.notify();
            }
        });
        let title_sub = cx.observe(&title_editor, |this, editor, cx| {
            this.on_title_changed(editor, cx);
        });
        let body_sub = cx.observe(&body_editor, |this, editor, cx| {
            this.on_body_changed(editor, cx);
        });

        if selected_note_id.is_some() && !read_only && editor_mode != EditorMode::Preview {
            window.focus(&body_focus, cx);
        } else {
            window.focus(&root_focus, cx);
        }

        // The task uses a weak entity reference and stops when the window closes.
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |shell, cx| shell.check_automatic_backup(cx)).is_err() { break; }
                cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
            }
        }).detach();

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
            preview_scroll: ScrollHandle::new(),
            diagram_zoom: HashMap::new(),
            dialog: None,
            dialog_name: String::new(),
            dialog_editor,
            dialog_icon: String::new(),
            dialog_color: String::new(),
            dialog_target: String::new(),
            dialog_error: None,
            dialog_focus,
            toasts: Vec::new(),
            toast_counter: 0,
            tag_popover_open: false,
            tag_popover_query: String::new(),
            tag_popover_active: 0,
            tag_popover_pos: point(px(0.), px(0.)),
            tag_editor,
            last_backup: crate::persist::latest_snapshot(),
            backup_error: None,
            menu: None,
            menu_active: None,
            menu_focus,
            native_menu_sig: 0,
            settings_open: false,
            settings_tab: SettingsTab::General,
            settings_focus,
            settings_scroll: ScrollHandle::new(),
            template_selected_key: None,
            template_picker_open: false,
            template_picker_active: 0,
            template_picker_focus,
            template_picker_scroll: ScrollHandle::new(),
            template_picker_query: String::new(),
            template_picker_target: None,
            link_picker_open: false,
            link_picker_query: String::new(),
            link_picker_active: 0,
            link_picker_focus,
            link_picker_scroll: ScrollHandle::new(),
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_focus,
            palette_scroll: ScrollHandle::new(),
            search_focus,
            list_focus,
            find_open: false,
            find_query: String::new(),
            find_focus,
            sidebar_scroll: ScrollHandle::new(),
            note_list_scroll: ScrollHandle::new(),
            editor_scroll: ScrollHandle::new(),
            overlay_return_focus: None,
            overlay_focus_pending: false,
            caret_scroll_pending: false,
            last_caret_key: (0, 0, 0, 0),
            root_focus,
            sidebar_footer_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            pin_focus: cx.focus_handle().tab_stop(true),
            mode_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            more_focus: cx.focus_handle().tab_stop(true),
            _subscriptions: vec![title_sub, body_sub, tag_sub, dialog_sub],
        }
    }

    fn current_theme(&self) -> Theme {
        theme::find(&self.data.settings.themeId)
            .unwrap_or_else(|| theme::find("midnight").unwrap())
    }

    fn persist(&self) {
        crate::persist::save(&self.data);
    }

    fn any_overlay_open(&self) -> bool {
        self.palette_open
            || self.settings_open
            || self.template_picker_open
            || self.link_picker_open
            || self.dialog.is_some()
            || self.menu.is_some()
    }

    /// Remember what had focus before an overlay opened so closing it can
    /// return the user to the control that launched it.
    fn capture_overlay_focus(&mut self, window: &Window, cx: &App) {
        let overlay_focused = self.palette_focus.is_focused(window)
            || self.settings_focus.contains_focused(window, cx)
            || self.template_picker_focus.is_focused(window)
            || self.link_picker_focus.is_focused(window)
            || self.dialog_focus.is_focused(window)
            || self.menu_focus.is_focused(window);
        if !overlay_focused {
            let current = window.focused(cx).or_else(|| {
                if self.body_editor.read(cx).is_focused(window) {
                    Some(self.body_editor.read(cx).focus_handle_ref().clone())
                } else if self.title_editor.read(cx).is_focused(window) {
                    Some(self.title_editor.read(cx).focus_handle_ref().clone())
                } else if self.search_focus.is_focused(window) {
                    Some(self.search_focus.clone())
                } else if self.list_focus.is_focused(window) {
                    Some(self.list_focus.clone())
                } else {
                    None
                }
            });
            if let Some(focused) = current {
                self.overlay_return_focus = Some(focused);
            }
        }
    }

    /// Focusing a handle before its element has been mounted is a no-op, so
    /// overlays request focus for the frame after they first render.
    fn focus_after_open(&mut self, handle: FocusHandle, window: &Window, cx: &mut Context<Self>) {
        cx.defer_in(window, move |_this, window, cx| {
            window.focus(&handle, cx);
        });
    }

    fn restore_overlay_focus_if_pending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.overlay_focus_pending {
            return;
        }
        self.overlay_focus_pending = false;
        if self.settings_open && self.menu.is_none() && self.menu_focus.is_focused(window) {
            window.focus(&self.settings_focus, cx);
            return;
        }
        if self.any_overlay_open() {
            return;
        }
        // An action that ran while closing the overlay may already have moved
        // focus somewhere useful (a new note's title, the editor after a note
        // switch, the search field). Keep that instead of pulling focus back.
        if self.title_editor.read(cx).is_focused(window)
            || self.body_editor.read(cx).is_focused(window)
            || self.search_focus.is_focused(window)
            || self.list_focus.is_focused(window)
        {
            self.overlay_return_focus = None;
            return;
        }
        let target = self.overlay_return_focus.take().unwrap_or_else(|| {
            if self.selected_note().is_some_and(|note| note.deletedAt.is_none()) {
                self.body_editor.read(cx).focus_handle_ref().clone()
            } else {
                self.list_focus.clone()
            }
        });
        window.focus(&target, cx);
    }

    /// Keep the editor caret inside the scroll viewport after typing, clicking,
    /// or moving with the keyboard. Called during render, when bounds from the
    /// previous frame are available.
    fn scroll_caret_into_view(&mut self, cx: &mut Context<Self>) {
        if !self.caret_scroll_pending {
            return;
        }
        let Some((caret, line_height)) = self.body_editor.read(cx).caret_geometry() else {
            return;
        };
        let viewport = self.editor_scroll.bounds();
        if viewport.size.height <= px(1.) {
            return;
        }
        let offset = self.editor_scroll.offset();
        let margin = px(12.);
        // Caret geometry is already in window coordinates, including scrolling.
        let visible_top = viewport.top();
        let visible_bottom = viewport.bottom() - margin;
        if caret.y >= visible_top + margin && caret.y + line_height <= visible_bottom {
            self.caret_scroll_pending = false;
            return;
        }
        // The first frames do not know the content height yet. Keep the
        // request pending until the scroll range is real, otherwise the caret
        // request would be clamped to zero and silently dropped.
        if self.editor_scroll.max_offset().y <= px(0.) {
            return;
        }
        let mut next_y = offset.y;
        if caret.y < visible_top + margin {
            next_y += (visible_top + margin) - caret.y;
        } else if caret.y + line_height > visible_bottom {
            next_y -= (caret.y + line_height) - visible_bottom;
        }
        next_y = next_y.min(px(0.));
        if next_y != offset.y {
            self.editor_scroll
                .set_offset(point(offset.x, next_y));
        }
        self.caret_scroll_pending = false;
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

    fn open_palette_with_query(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.capture_overlay_focus(window, cx);
        self.palette_open = true;
        self.palette_query = query.to_string();
        self.palette_selected = 0;
        self.palette_scroll.scroll_to_item(0);
        let focus = self.palette_focus.clone();
        self.focus_after_open(focus, window, cx);
        cx.notify();
    }


}

impl Render for InkwellShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.restore_overlay_focus_if_pending(window, cx);
        let menu_sig = self.native_menu_signature(window);
        if menu_sig != self.native_menu_sig && self.menu.is_none() {
            self.native_menu_sig = menu_sig;
            cx.set_menus(self.native_menus(window));
        }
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "tab"
                    && !this.any_overlay_open()
                    && !this.distraction_free
                    && this.data.settings.sidebarVisible
                {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.notify();
                }
            }))
            .on_action(cx.listener(Self::toggle_palette))
            .on_action(cx.listener(Self::dismiss_palette))
            .on_action(cx.listener(Self::new_note_action))
            .on_action(cx.listener(Self::toggle_distraction_free))
            .on_action(cx.listener(|this, action: &RunShortcut, window, cx| {
                this.run_shortcut(action.id, window, cx);
            }))
            .on_action(cx.listener(|this, action: &AppMenuAction, window, cx| {
                this.run_menu_action(action.0.clone(), window, cx);
            }))
            .on_action(cx.listener(Self::open_settings_action))
            .flex()
            .flex_row()
            .bg(bg_app())
            .size_full();

        if !self.distraction_free {
            if self.data.settings.sidebarVisible {
                root = root.child(self.render_sidebar(window, cx));
            }
            if self.data.settings.noteListVisible {
                root = root.child(self.render_list(window, cx));
            }
        }

        let editor = if matches!(self.view, View::Templates) && self.selected_note_id.is_none() {
            let body = self.template_selected_key.as_ref()
                .and_then(|key| self.template_entries().into_iter().find(|entry| &entry.key == key))
                .map(|entry| entry.body).unwrap_or_default();
            let template_blocks = self.preview_blocks_for(&body);
            self.render_template_detail(&template_blocks, window, cx)
        } else {
            self.render_editor(&blocks, window, cx).into_any_element()
        };
        if self.distraction_free {
            let centered = div()
                .w(px(860.))
                .max_w_full()
                .h_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .justify_end()
                        .px(px(12.))
                        .py(px(4.))
                        .child(
                            div()
                                .id("exit-distraction-free")
                                .px(px(8.))
                                .py(px(4.))
                                .rounded(px(5.))
                                .text_size(px(12.))
                                .text_color(self.current_theme().text_2())
                                .cursor_pointer()
                                .child("Exit focus mode")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_distraction_free(&ToggleDistractionFree, window, cx);
                                })),
                        ),
                )
                .child(div().flex_1().min_h(px(0.)).flex().child(editor));
            let strip = if window.is_fullscreen() || window.is_simple_fullscreen() {
                div()
            } else {
                self.chrome_strip(bg_app(), cx)
            };
            root = root
                .flex_col()
                .child(strip)
                .child(div().flex_1().min_h(px(0.)).flex().justify_center().child(centered));
        } else {
            root = root.child(editor);
        }

        if self.palette_open {
            root = root.child(self.render_palette(cx));
        }
        if self.settings_open {
            root = root.child(self.render_settings(window, cx));
        }
        if self.menu.is_some() {
            root = root.child(self.render_menu(window, cx));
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
    /// A full-width, app-owned drag strip for the macOS titlebar area.
    ///
    /// Traffic lights are native and overlay the left edge, so all interactive
    /// elements live below this strip.
    fn chrome_strip(&self, bg: Rgba, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .h(px(28.))
            .bg(bg)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |_, event: &gpui::MouseDownEvent, window, _| {
                    if event.click_count >= 2 {
                        // Native macOS zoom: fills the usable display and restores the
                        // previous frame on the next double-click.
                        window.zoom_window();
                    } else {
                        window.start_window_move();
                    }
                }),
            )
    }
}

impl InkwellShell {
    /// Invisible hit layer for empty header space: dragging moves the window and
    /// a double-click zooms it, while interactive controls stay on top.
    fn header_drag(&self, bg: Rgba, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .bg(bg)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |_, event: &gpui::MouseDownEvent, window, _| {
                    if event.click_count >= 2 {
                        window.zoom_window();
                    } else {
                        window.start_window_move();
                    }
                }),
            )
    }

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
    bind_mod!(cx, ShortcutId::Settings, ",");
    bind_mod!(cx, ShortcutId::ToggleSidebar, "/");
    bind_mod!(cx, ShortcutId::ToggleNoteList, "l", shift);
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-ctrl-f", RunShortcut { id: ShortcutId::Fullscreen }, None),
            KeyBinding::new("cmd-ctrl-m", RunShortcut { id: ShortcutId::Minimize }, None),
            KeyBinding::new("cmd-ctrl-plus", RunShortcut { id: ShortcutId::Zoom }, None),
        ]);
    }
    bind_mod!(cx, ShortcutId::DistractionFree, "d", shift);
    bind_mod!(cx, ShortcutId::ToggleAppearance, "t", alt);
    bind_mod!(cx, ShortcutId::AllNotes, "1");
    bind_mod!(cx, ShortcutId::TemplatesView, "2");
    bind_mod!(cx, ShortcutId::TrashView, "3");
    bind_mod!(cx, ShortcutId::SearchFocus, "f", shift);
    cx.bind_keys([KeyBinding::new("cmd-f", RunShortcut { id: ShortcutId::FindInNote }, None)]);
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
    // Note deletion shortcuts must never run while a text editor has focus.
    let (trash_key, delete_key) = if cfg!(target_os = "macos") {
        ("cmd-backspace", "cmd-alt-backspace")
    } else {
        ("ctrl-backspace", "ctrl-alt-backspace")
    };
    cx.bind_keys([
        KeyBinding::new(trash_key, RunShortcut { id: ShortcutId::Trash }, Some("!Editor")),
        KeyBinding::new(delete_key, RunShortcut { id: ShortcutId::DeletePermanently }, Some("!Editor")),
    ]);
    bind_mod!(cx, ShortcutId::SelectAll, "a");
}

pub(crate) fn run() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            editor::bind_keys(cx);
            bind_shortcuts(cx);
            #[cfg(target_os = "macos")]
            {
                cx.on_action(|_: &Quit, cx| cx.quit());
                cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
                let _window_closed = cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit();
                    }
                });
            }
            let bounds = Bounds::centered(None, size(px(1360.), px(880.)), cx);
            let mut options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1000.), px(640.))),
                ..Default::default()
            };
            #[cfg(target_os = "macos")]
            {
                options.titlebar = Some(TitlebarOptions {
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(TRAFFIC_LIGHT_LEFT), px(12.))),
                    ..Default::default()
                });
                options.app_owns_titlebar_drag = true;
            }
            cx.open_window(
                options,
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
