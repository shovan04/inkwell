use gpui::{
    App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};
use gpui_icons::{LucideAssetSource, LucideIcon, lucide};
use gpui_platform::application;

fn icon_16(icon: LucideIcon) -> impl gpui::IntoElement {
    lucide(icon).size(px(16.)).text_color(rgb(0xa6acbd))
}

fn nav_row(label: &str, icon: LucideIcon) -> impl gpui::IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(icon_16(icon))
        .child(format!("{label}"))
}

fn note_row(label: &str) -> impl gpui::IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(icon_16(LucideIcon::FileText))
        .child(format!("{label}"))
}

fn sidebar() -> impl gpui::IntoElement {
    div()
        .w(px(232.))
        .h_full()
        .bg(rgb(0x14151b))
        .flex_col()
        .gap_1()
        .child(nav_row("All Notes", LucideIcon::Inbox))
        .child(nav_row("Pinned", LucideIcon::Star))
        .child(nav_row("Templates", LucideIcon::LayoutTemplate))
}

fn list() -> impl gpui::IntoElement {
    div()
        .w(px(318.))
        .h_full()
        .bg(rgb(0x191b22))
        .flex_col()
        .gap_1()
        .child(note_row("Welcome to Inkwell"))
        .child(note_row("Markdown & Live Preview"))
}

fn editor() -> impl gpui::IntoElement {
    div()
        .flex_1()
        .bg(rgb(0x1e2029))
        .flex_col()
        .text_base()
        .child("Editor pane")
}

struct InkwellShell;

impl Render for InkwellShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .bg(rgb(0x1b1d26))
            .size_full()
            .child(sidebar())
            .child(list())
            .child(editor())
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
                |_, cx| cx.new(|_| InkwellShell),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

fn main() {
    run();
}
