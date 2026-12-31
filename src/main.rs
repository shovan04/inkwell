mod data;
mod editor;
mod highlight;
mod persist;
mod preview;
mod theme;

use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, KeyDownEvent, Render, Window, WindowBounds,
    WindowOptions, actions, anchored, deferred, div, point, prelude::*, px, rgb, size,
};
use gpui_icons::{LucideAssetSource, LucideIcon, lucide};
use gpui_platform::application;

actions!(inkwell, [TogglePalette, DismissPalette]);

// Window/app background (not part of the theme token set).
fn bg_app() -> gpui::Rgba {
    rgb(0x1b1d26)
}

fn icon_16(icon: LucideIcon, theme: &theme::Theme) -> impl gpui::IntoElement {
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
    fn title(&self, data: &data::PersistedData) -> String {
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

fn all_palette_items(data: &data::PersistedData) -> Vec<PaletteItem> {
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

fn filtered_items(data: &data::PersistedData, query: &str) -> Vec<PaletteItem> {
    all_palette_items(data)
        .into_iter()
        .filter(|it| fuzzy_match(query, &it.label))
        .collect()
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

struct InkwellShell {
    data: data::PersistedData,
    view: View,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    palette_focus: FocusHandle,
    root_focus: FocusHandle,
}

impl InkwellShell {
    fn new(data: data::PersistedData, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus = cx.focus_handle();
        let palette_focus = cx.focus_handle();
        window.focus(&root_focus, cx);
        Self {
            data,
            view: View::All,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_focus,
            root_focus,
        }
    }

    fn current_theme(&self) -> theme::Theme {
        theme::find(&self.data.settings.themeId)
            .unwrap_or_else(|| theme::find("midnight").unwrap())
    }

    fn visible_notes(&self) -> Vec<&data::Note> {
        let mut notes: Vec<&data::Note> = match &self.view {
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
        notes.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then(b.updatedAt.cmp(&a.updatedAt))
        });
        notes
    }

    fn toggle_palette(&mut self, _: &TogglePalette, window: &mut Window, cx: &mut Context<Self>) {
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
        if self.palette_open {
            self.close_palette(window, cx);
        }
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
            self.view = item.view.clone();
            self.close_palette(window, cx);
        }
    }

    fn set_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        self.view = view;
        window.focus(&self.root_focus, cx);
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

    fn nav_row(
        &self,
        label: &str,
        icon: LucideIcon,
        view: View,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = self.current_theme();
        let id = format!("nav-{}", label);
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .rounded(px(6.))
            .px_2()
            .py_1()
            .text_color(theme.text_2())
            .child(icon_16(icon, &theme))
            .child(format!("{label}"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn nb_row(
        &self,
        nb: &data::Notebook,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = self.current_theme();
        let pl = px(6.0 + depth as f32 * 14.0);
        let id = format!("nb-{}", nb.id);
        let view = View::Notebook(nb.id.clone());
        div()
            .id(id)
            .pl(pl)
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .rounded(px(6.))
            .py_1()
            .text_color(theme.text_2())
            .child(icon_16(nb_icon(nb), &theme))
            .child(format!("{}", nb.name))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn tag_row(&self, tag: &data::Tag, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let theme = self.current_theme();
        let id = format!("tag-{}", tag.id);
        let view = View::Tag(tag.id.clone());
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .rounded(px(6.))
            .px_2()
            .py_1()
            .text_color(theme.text_2())
            .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(0x2f9e6e)))
            .child(format!("#{}", tag.name))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn note_row(
        &self,
        note: &data::Note,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = self.current_theme();
        let nb_name = self
            .data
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
        let id = format!("note-{}", note.id);
        let view = View::Note(note.id.clone());
        div()
            .id(id)
            .w_full()
            .p_1()
            .flex()
            .flex_col()
            .gap_1()
            .rounded(px(8.))
            .child(div().text_sm().text_color(theme.text()).child(format!("{}", note.title)))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_2())
                    .child(format!("{}", excerpt)),
            )
            .child(
                div().text_xs().text_color(theme.text_3()).child(format!(
                    "{} · {} · #{}",
                    note.status,
                    nb_name,
                    note.tags.join(", ")
                )),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_view(view.clone(), window, cx);
            }))
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let depths = notebook_depths(&self.data);
        div()
            .w(px(232.))
            .h_full()
            .bg(theme.sidebar())
            .flex_col()
            .gap_1()
            .p_2()
            .child(self.nav_row("All Notes", LucideIcon::Inbox, View::All, cx))
            .child(self.nav_row("Pinned", LucideIcon::Star, View::Pinned, cx))
            .child(self.nav_row("Templates", LucideIcon::LayoutTemplate, View::Templates, cx))
            .child(self.nav_row("Trash", LucideIcon::Trash, View::Trash, cx))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_2())
                    .child("Notebooks"),
            )
            .child(
                div().flex().flex_col().gap_1().children(
                    self.data
                        .notebooks
                        .iter()
                        .map(|nb| self.nb_row(nb, depths[&nb.id], cx)),
                ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_2())
                    .child("Tags"),
            )
            .child(
                div().flex().flex_col().gap_1().children(
                    self.data
                        .tags
                        .iter()
                        .map(|t| self.tag_row(t, cx)),
                ),
            )
    }

    fn render_list(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let notes = self.visible_notes();
        div()
            .w(px(318.))
            .h_full()
            .bg(theme.list())
            .flex_col()
            .gap_1()
            .p_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .text_color(theme.text())
                    .child(self.view.title(&self.data)),
            )
            .child(
                div().flex().flex_col().gap_1().children(
                    notes
                        .iter()
                        .map(|n| self.note_row(n, cx)),
                ),
            )
    }

    fn render_editor(&self) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let notes = self.visible_notes();
        let first = notes.first();
        let title = first
            .map(|n| n.title.clone())
            .unwrap_or_else(|| "No note selected".to_string());
        let body = first.map(|n| n.body.clone()).unwrap_or_default();
        div()
            .flex_1()
            .h_full()
            .bg(theme.editor())
            .flex_col()
            .p_4()
            .gap_2()
            .child(div().text_xl().text_color(theme.text()).child(title))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_2())
                    .child(body.chars().take(400).collect::<String>()),
            )
    }

    fn render_palette(&self, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.current_theme();
        let items = filtered_items(&self.data, &self.palette_query);
        let selected = self
            .palette_selected
            .min(items.len().saturating_sub(1));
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
                        .bg(rgb(0x262935))
                        .border_1()
                        .border_color(gpui::rgba(0xffffff14))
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
                                        .text_lg()
                                        .text_color(theme.text())
                                        .child(query_display),
                                ),
                        )
                        .child(
                            div()
                                .border_t_1()
                                .border_color(gpui::rgba(0xffffff0d))
                                .p_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(items.iter().enumerate().map(|(i, item)| {
                                    let is_selected = i == selected;
                                    let bg = if is_selected {
                                        gpui::rgba(0x5d7bf529)
                                    } else {
                                        gpui::rgba(0x00000000)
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
                                        .child(
                                            lucide(item.icon)
                                                .size(px(16.))
                                                .text_color(theme.text_2()),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(theme.text())
                                                .child(item.label.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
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
}

impl Render for InkwellShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .id("root")
            .track_focus(&self.root_focus)
            .on_action(cx.listener(Self::toggle_palette))
            .on_action(cx.listener(Self::dismiss_palette))
            .flex()
            .flex_row()
            .bg(bg_app())
            .size_full()
            .child(self.render_sidebar(cx))
            .child(self.render_list(cx))
            .child(self.render_editor());
        if self.palette_open {
            root.child(self.render_palette(cx))
        } else {
            root
        }
    }
}

fn run() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("cmd-k", TogglePalette, None),
                KeyBinding::new("ctrl-k", TogglePalette, None),
                KeyBinding::new("escape", DismissPalette, None),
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
