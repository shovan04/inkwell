//! Native, cached Mermaid and TeX typesetting. No browser or external process.
use super::*;
use std::sync::{Arc, Mutex, OnceLock};

const DPR: f32 = 2.0;

#[derive(Clone, PartialEq, Eq, Hash)]
struct RenderKey {
    kind: &'static str,
    source: String,
    dark: bool,
    foreground: [u8; 3],
    background: [u8; 3],
}

#[derive(Clone)]
struct Rendered {
    image: Arc<gpui::RenderImage>,
    width: f32,
    height: f32,
    descent: f32,
    labels: Vec<DiagramLabel>,
}

#[derive(Clone)]
struct DiagramLabel {
    x: f32,
    y: f32,
    text: String,
    size: f32,
    color: [u8; 3],
    anchor: rusty_mermaid::TextAnchor,
}

#[derive(Clone)]
enum Entry {
    Pending,
    Ready(Rendered),
    Failed,
}

fn cache() -> &'static Mutex<HashMap<RenderKey, Entry>> {
    static CACHE: OnceLock<Mutex<HashMap<RenderKey, Entry>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn rgb_bytes(c: Rgba) -> [u8; 3] {
    [c.r, c.g, c.b].map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn image_from_png(png: &[u8], scale: f32, descent: f32) -> Option<Rendered> {
    let rgba = image::load_from_memory(png).ok()?.into_rgba8();
    let (w, h) = rgba.dimensions();
    let mut bytes = rgba.into_raw();
    // GPUI's RenderImage expects straight BGRA.
    for pixel in bytes.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let frame = image::Frame::new(image::RgbaImage::from_raw(w, h, bytes)?);
    Some(Rendered {
        image: Arc::new(gpui::RenderImage::new(vec![frame])),
        width: w as f32 / scale,
        height: h as f32 / scale,
        descent,
        labels: Vec::new(),
    })
}

fn render_math(key: &RenderKey) -> Option<Rendered> {
    use ratex_layout::{LayoutOptions, layout, to_display_list};
    use ratex_types::{color::Color, math_style::MathStyle};
    let inline = key.kind == "math-inline";
    let font_size = if inline { 15.0 } else { 23.0 };
    let padding = if inline { 1.0 } else { 8.0 };
    let [r, g, b] = key.foreground;
    let options = LayoutOptions {
        style: if inline {
            MathStyle::Text
        } else {
            MathStyle::Display
        },
        color: Color::rgb(r as f32 / 255., g as f32 / 255., b as f32 / 255.),
        ..Default::default()
    };
    let nodes = ratex_parser::parse(&key.source).ok()?;
    let layout = layout(&nodes, &options);
    ratex_layout::validate_layout(&layout).ok()?;
    let descent = padding + layout.depth as f32 * font_size;
    let list = to_display_list(&layout);
    let png = ratex_render::render_to_png(
        &list,
        &ratex_render::RenderOptions {
            font_size,
            padding,
            device_pixel_ratio: DPR,
            background_color: Color::new(0., 0., 0., 0.),
            ..Default::default()
        },
    )
    .ok()?;
    image_from_png(&png, DPR, descent)
}

fn render_mermaid(key: &RenderKey) -> Option<Rendered> {
    use rusty_mermaid::{Color, Theme};
    let color = |[r, g, b]: [u8; 3]| Color::rgb(r, g, b);
    let mut theme = if key.dark {
        Theme::dark()
    } else {
        Theme::light()
    };
    theme.background = color(key.background);
    theme.node_text = color(key.foreground);
    theme.edge_label_text = color(key.foreground);
    theme.edge_label_bg = color(key.background);
    theme.font_size_node = 16.0;
    theme.font_size_label = 15.0;
    theme.font_size_edge_label = 14.0;
    theme.padding = 20.0;
    let scene = rusty_mermaid::render(&key.source, &theme).ok()?;
    let w = scene.width + 2. * theme.padding;
    let h = scene.height + 2. * theme.padding;
    // Bound allocations for malformed or exceptionally large diagrams.
    if !w.is_finite() || !h.is_finite() || w <= 0. || h <= 0. || w > 4096. || h > 4096. {
        return None;
    }
    let scale = (16_000_000.0 / (w * h)).sqrt().min(DPR as f64);
    if scale < 1.0 {
        return None;
    }
    // Render geometry separately. The upstream raster backend scales glyph
    // positions without scaling glyph bitmaps. GPUI text stays crisp at all zooms.
    let mut geometry = rusty_mermaid::Scene::new(scene.width, scene.height);
    let mut labels = Vec::new();
    for element in scene.elements() {
        if let rusty_mermaid::Primitive::Text {
            position,
            content,
            anchor,
            style,
        } = &element.primitive
        {
            let c = style.fill.unwrap_or(theme.node_text);
            labels.push(DiagramLabel {
                x: (position.x + theme.padding) as f32,
                y: (position.y + theme.padding) as f32,
                text: content.clone(),
                size: style.font_size as f32,
                color: [c.r, c.g, c.b],
                anchor: *anchor,
            });
        } else {
            geometry.push(element.primitive.clone());
        }
    }
    let config = rusty_mermaid::raster::RasterConfig { scale, theme };
    let png = rusty_mermaid_core_render(
        rusty_mermaid::raster::RasterRenderer::with_config(config),
        &geometry,
    );
    let mut rendered = image_from_png(&png, scale as f32, 0.)?;
    rendered.labels = labels;
    Some(rendered)
}

fn rusty_mermaid_core_render(
    renderer: rusty_mermaid::raster::RasterRenderer,
    scene: &rusty_mermaid::Scene,
) -> Vec<u8> {
    use rusty_mermaid_core::Renderer;
    renderer.render(scene)
}

fn render(key: &RenderKey) -> Option<Rendered> {
    // Third-party parsers must never take down the editor for malformed notes.
    std::panic::catch_unwind(|| {
        if key.kind == "mermaid" {
            render_mermaid(key)
        } else {
            render_math(key)
        }
    })
    .ok()
    .flatten()
}

impl InkwellShell {
    pub(super) fn rich_content(
        &self,
        kind: &'static str,
        source: &str,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if source.len() > 50_000 {
            return None;
        }
        let key = RenderKey {
            kind,
            source: source.to_string(),
            dark: theme.is_dark(),
            background: rgb_bytes(theme.editor()),
            foreground: rgb_bytes(theme.text()),
        };
        let entry = {
            let mut entries = cache().lock().unwrap();
            if entries.len() >= 128 {
                entries.retain(|_, v| matches!(v, Entry::Pending));
            }
            if let Some(entry) = entries.get(&key) {
                entry.clone()
            } else {
                entries.insert(key.clone(), Entry::Pending);
                let job = key.clone();
                cx.spawn(async move |this, cx| {
                    // Wait briefly for a typing burst to settle. Obsolete diagrams
                    // must not occupy the render queue or replace the current one.
                    if job.kind == "mermaid" {
                        cx.background_executor().timer(std::time::Duration::from_millis(180)).await;
                        let current = this.update(cx, |shell, _| {
                            shell.selected_note().is_some_and(|note| note.body.contains(&job.source))
                        }).unwrap_or(false);
                        if !current {
                            cache().lock().unwrap().remove(&key);
                            return;
                        }
                    }
                    let result = cx
                        .background_executor()
                        .spawn(async move { render(&job) })
                        .await;
                    let entry = result.map(Entry::Ready).unwrap_or(Entry::Failed);
                    cache().lock().unwrap().insert(key, entry);
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
                .detach();
                Entry::Pending
            }
        };
        match entry {
            Entry::Ready(result) if kind == "math-inline" => Some(
                div()
                    .relative()
                    .top(px(result.descent))
                    .flex_shrink_0()
                    .child(
                        gpui::img(result.image)
                            .w(px(result.width))
                            .h(px(result.height)),
                    ),
            ),
            Entry::Ready(result) if kind == "mermaid" => {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                source.hash(&mut hasher);
                let id = hasher.finish();
                let zoom = self.diagram_zoom.get(&id).copied().unwrap_or(1.0);
                let zoom_button = |label: &'static str, factor: f32, cx: &mut Context<Self>| {
                    div()
                        .id(SharedString::from(format!("diagram-zoom-{id}-{label}")))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(4.))
                        .text_size(px(12.))
                        .text_color(theme.text_2())
                        .hover(|s| s.bg(theme.hover()))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let current = this.diagram_zoom.get(&id).copied().unwrap_or(1.0);
                            this.diagram_zoom.insert(
                                id,
                                if factor == 0. {
                                    1.
                                } else {
                                    (current * factor).clamp(0.75, 3.)
                                },
                            );
                            cx.notify();
                        }))
                };
                let controls = div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(3.))
                    .child(zoom_button("−", 0.8, cx))
                    .child(zoom_button("Reset", 0., cx))
                    .child(zoom_button("+", 1.25, cx));
                let mut diagram = div()
                    .relative()
                    .w(px(result.width * zoom))
                    .h(px(result.height * zoom))
                    .child(
                        gpui::img(result.image)
                            .w(px(result.width * zoom))
                            .h(px(result.height * zoom)),
                    );
                for label in result.labels {
                    let font = label.size * zoom;
                    let width = (label
                        .text
                        .lines()
                        .map(|s| s.chars().count())
                        .max()
                        .unwrap_or(1) as f32
                        * font
                        * 1.2)
                        .max(font);
                    let height = label.text.lines().count().max(1) as f32 * font * 1.25;
                    let x = label.x * zoom;
                    let left = match label.anchor {
                        rusty_mermaid::TextAnchor::Start => x,
                        rusty_mermaid::TextAnchor::Middle => x - width / 2.,
                        rusty_mermaid::TextAnchor::End => x - width,
                    };
                    let [r, g, b] = label.color;
                    let text = div()
                        .absolute()
                        .left(px(left))
                        .top(px(label.y * zoom - height / 2.))
                        .w(px(width))
                        .text_size(px(font))
                        .line_height(px(font * 1.25))
                        .font_family(".SystemUIFont")
                        .text_color(rgb((r as u32) << 16 | (g as u32) << 8 | b as u32))
                        .child(label.text);
                    let text = match label.anchor {
                        rusty_mermaid::TextAnchor::Start => text.text_left(),
                        rusty_mermaid::TextAnchor::Middle => text.text_center(),
                        rusty_mermaid::TextAnchor::End => text.text_right(),
                    };
                    diagram = diagram.child(text);
                }
                let scroll = div()
                    .id(("diagram-scroll", id))
                    .w_full()
                    .overflow_x_scroll()
                    .child(diagram);
                Some(div().w_full().py(px(8.)).child(controls).child(scroll))
            }
            Entry::Ready(result) => Some(
                div().w_full().flex().justify_center().py(px(8.)).child(
                    div()
                        .id(("math-scroll", result.image.id.0))
                        .max_w_full()
                        .overflow_x_scroll()
                        .child(
                            gpui::img(result.image)
                                .w(px(result.width))
                                .h(px(result.height)),
                        ),
                ),
            ),
            Entry::Pending if kind == "math-inline" => Some(div().child(source.to_string())),
            Entry::Pending => Some(
                div()
                    .w_full()
                    .py(px(18.))
                    .text_color(theme.text_3())
                    .child("Rendering preview…"),
            ),
            Entry::Failed => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(kind: &'static str, source: &str) -> RenderKey {
        RenderKey {
            kind,
            source: source.into(),
            dark: true,
            foreground: [230, 232, 240],
            background: [34, 37, 45],
        }
    }

    fn visible_pixels(rendered: &Rendered) -> usize {
        rendered
            .image
            .as_bytes(0)
            .unwrap()
            .chunks_exact(4)
            .filter(|p| p[3] > 0)
            .count()
    }

    fn save_if_requested(name: &str, rendered: &Rendered) {
        if let Ok(dir) = std::env::var("INKWELL_RENDER_TEST_DIR") {
            let dimensions = rendered.image.size(0);
            let w = dimensions.width.0 as u32;
            let h = dimensions.height.0 as u32;
            let mut bytes = rendered.image.as_bytes(0).unwrap().to_vec();
            for pixel in bytes.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            image::RgbaImage::from_raw(w, h, bytes)
                .unwrap()
                .save(std::path::Path::new(&dir).join(name))
                .unwrap();
        }
    }

    #[test]
    fn native_math_typesets_inline_and_display() {
        let inline = render(&key("math-inline", "E = mc^2")).expect("inline formula");
        assert!(visible_pixels(&inline) > 30);
        save_if_requested("inline.png", &inline);
        let integral = render(&key("math", r"\int_a^b f(x)\,dx = F(b) - F(a)")).expect("integral");
        assert!(visible_pixels(&integral) > 100);
        save_if_requested("integral.png", &integral);
        let fraction = render(&key("math", r"\frac{-b \pm \sqrt{b^2-4ac}}{2a}")).expect("fraction");
        assert!(visible_pixels(&fraction) > 100);
        save_if_requested("fraction.png", &fraction);
    }

    #[test]
    fn native_mermaid_renders_diagrams_at_logical_size() {
        let diagram = render(&key("mermaid", "flowchart LR\n A[Capture] --> B[Organize]\n B --> C[Write]\n C --> D[Review]\n D -->|new ideas| A")).expect("flowchart");
        assert!(diagram.width > 250. && diagram.height > 60.);
        assert!(diagram.labels.iter().any(|label| label.text == "Capture"));
        assert!(diagram.labels.iter().any(|label| label.text == "Review"));
        save_if_requested("diagram.png", &diagram);
        assert!(render(&key("mermaid", "sequenceDiagram\n Alice->>Bob: Hello")).is_some());
        assert!(render(&key("mermaid", "this is not a diagram")).is_none());
    }
}
