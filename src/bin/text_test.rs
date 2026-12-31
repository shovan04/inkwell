use gpui::prelude::*;
use gpui::div;
use gpui::{px, rgb, size, Bounds, Context, Render, Window, WindowBounds, WindowOptions};
use gpui_platform::application;

struct TextTest;

impl TextTest {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for TextTest {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .bg(rgb(0x1E2029))
            .text_color(rgb(0xFFFFFF))
            .text_size(px(32.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(40.))
            .child("Hello GPUI text")
            .child("Second line 123")
    }
}

fn main() {
    application().run(|cx: &mut gpui::App| {
        let bounds = Bounds::centered(None, size(px(800.), px(400.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|cx| TextTest::new(cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
