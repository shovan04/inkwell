mod data;
mod persist;
mod theme;

use gpui::{
    App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};
use gpui_icons::{LucideAssetSource, LucideIcon, lucide};
use gpui_platform::application;

// Window/app background (not part of the theme token set).
fn bg_app() -> gpui::Rgba {
    rgb(0x1b1d26)
}

fn icon_16(icon: LucideIcon, theme: &theme::Theme) -> impl gpui::IntoElement {
    lucide(icon).size(px(16.)).text_color(theme.text_2())
}

fn side_row(label: &str, icon: LucideIcon, theme: &theme::Theme) -> impl gpui::IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(icon_16(icon, theme))
        .child(format!("{label}"))
}

fn section_label(label: &str, theme: &theme::Theme) -> impl gpui::IntoElement {
    div().text_sm().text_color(theme.text_2()).child(format!("{label}"))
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

fn nb_row(nb: &data::Notebook, depth: usize, theme: &theme::Theme) -> impl gpui::IntoElement {
    let pl = px(6.0 + depth as f32 * 14.0);
    div()
        .pl(pl)
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(icon_16(nb_icon(nb), theme))
        .child(format!("{}", nb.name))
}

fn tag_row(tag: &data::Tag) -> impl gpui::IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(0x2f9e6e)))
        .child(format!("#{}", tag.name))
}

/// Flatten notebooks with their depth (root = 0, children = parent+1).
fn notebook_depths(data: &data::PersistedData) -> std::collections::HashMap<String, usize> {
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

fn sidebar(data: &data::PersistedData, theme: &theme::Theme) -> impl gpui::IntoElement {
    let depths = notebook_depths(data);
    div()
        .w(px(232.))
        .h_full()
        .bg(theme.sidebar())
        .flex_col()
        .gap_1()
        .child(side_row("All Notes", LucideIcon::Inbox, theme))
        .child(side_row("Pinned", LucideIcon::Star, theme))
        .child(side_row("Templates", LucideIcon::LayoutTemplate, theme))
        .child(side_row("Trash", LucideIcon::Trash, theme))
        .child(section_label("Notebooks", theme))
        .children(data.notebooks.iter().map(|nb| nb_row(nb, depths[&nb.id], theme)))
        .child(section_label("Tags", theme))
        .children(data.tags.iter().map(|t| tag_row(t)))
}

fn note_row(note: &data::Note, data: &data::PersistedData, theme: &theme::Theme) -> impl gpui::IntoElement {
    let nb_name = data
        .notebooks
        .iter()
        .find(|n| n.id == note.bookId)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    let excerpt = note
        .body
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(60)
        .collect::<String>();
    div()
        .w_full()
        .p_1()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().flex().items_center().gap_2().text_sm().child(format!("{}", note.title)))
        .child(div().text_xs().text_color(theme.text_2()).child(format!("{}", excerpt)))
        .child(div().text_xs().text_color(theme.text_3()).child(format!("{} · {} · #{}", note.status, nb_name, note.tags.join(", "))))
}

fn live_notes(data: &data::PersistedData) -> Vec<&data::Note> {
    let mut notes: Vec<&data::Note> = data
        .notes
        .iter()
        .filter(|n| n.deletedAt.is_none())
        .collect();
    notes.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then(b.updatedAt.cmp(&a.updatedAt))
    });
    notes
}

fn list_pane(data: &data::PersistedData, theme: &theme::Theme) -> impl gpui::IntoElement {
    let notes = live_notes(data);
    div()
        .w(px(318.))
        .h_full()
        .bg(theme.list())
        .flex_col()
        .gap_1()
        .child(div()
            .flex()
            .items_center()
            .justify_between()
            .child(format!("All Notes")))
        .children(notes.iter().map(|n| note_row(n, data, theme)))
}

fn editor_pane(theme: &theme::Theme) -> impl gpui::IntoElement {
    div()
        .flex_1()
        .bg(theme.editor())
        .flex_col()
}

struct InkwellShell {
    data: data::PersistedData,
}

impl Render for InkwellShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let data = &self.data;
        // Pick the theme from the loaded settings (fall back to midnight).
        let theme = crate::theme::find(&data.settings.themeId)
            .unwrap_or_else(|| crate::theme::find("midnight").unwrap());
        div()
            .flex()
            .flex_row()
            .bg(bg_app())
            .size_full()
            .child(sidebar(data, &theme))
            .child(list_pane(data, &theme))
            .child(editor_pane(&theme))
    }
}

fn run() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1360.), px(880.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    let data = crate::persist::load();
                    // First run: persist the seed workspace (creates data.json
                    // and data.backup.json).
                    if !crate::persist::data_path().exists() {
                        crate::persist::save(&data);
                    }
                    cx.new(|_| InkwellShell { data })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

fn main() {
    run();
}
