use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;

use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{ClipboardEntry, ClipboardItem, Image, ImageFormat};
use serde::{Deserialize, Serialize};

const IMAGE_PREFIX: &str = "inkwell-attachment:";
const MAX_PASTE_BYTES: usize = 32 * 1024 * 1024;

pub(crate) type Attachments = BTreeMap<String, ImageAttachment>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct ImageAttachment {
    data_url: String,
    #[serde(skip)]
    image: OnceCell<Option<Arc<Image>>>,
}

impl ImageAttachment {
    fn from_image(image: Image) -> Self {
        let data_url = format!(
            "data:{};base64,{}",
            image.format.mime_type(),
            STANDARD.encode(&image.bytes),
        );
        Self {
            data_url,
            image: OnceCell::from(Some(Arc::new(image))),
        }
    }

    pub(crate) fn image(&self) -> Option<Arc<Image>> {
        self.image
            .get_or_init(|| decode_image_url(&self.data_url))
            .clone()
    }
}

fn decode_image_url(url: &str) -> Option<Arc<Image>> {
    let (header, encoded) = url.strip_prefix("data:")?.split_once(',')?;
    let format = ImageFormat::from_mime_type(header.strip_suffix(";base64")?)?;
    if encoded.len() > MAX_PASTE_BYTES.div_ceil(3) * 4 {
        return None;
    }
    let bytes = STANDARD.decode(encoded).ok()?;
    if bytes.is_empty() || bytes.len() > MAX_PASTE_BYTES {
        return None;
    }
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

pub(crate) fn preview_image(url: &str, attachments: &Attachments) -> Option<Arc<Image>> {
    if let Some(id) = url.strip_prefix(IMAGE_PREFIX) {
        attachments.get(id)?.image()
    } else {
        decode_image_url(url)
    }
}

pub(crate) struct ImagePaste {
    pub markdown: String,
    pub attachments: Attachments,
}

pub(crate) fn images_from_clipboard(
    clipboard: &ClipboardItem,
) -> Result<Option<ImagePaste>, String> {
    let mut remaining = MAX_PASTE_BYTES;
    let mut attachments = Attachments::new();
    let mut markdown = Vec::new();

    for entry in &clipboard.entries {
        match entry {
            ClipboardEntry::Image(image) => {
                add_image(
                    image.clone(),
                    "Pasted image",
                    &mut remaining,
                    &mut attachments,
                    &mut markdown,
                )?;
            }
            ClipboardEntry::ExternalPaths(paths) => {
                for path in &paths.0 {
                    let Some(format) = file_format(path) else {
                        continue;
                    };
                    let label = path.file_stem().unwrap_or_default().to_string_lossy();
                    let bytes = read_image_file(path, remaining)
                        .map_err(|err| format!("Could not paste {}: {err}", path.display()))?;
                    let image = Image::from_bytes(format, bytes);
                    add_image(
                        image,
                        &label,
                        &mut remaining,
                        &mut attachments,
                        &mut markdown,
                    )?;
                }
            }
            ClipboardEntry::String(_) => {}
        }
    }

    Ok((!attachments.is_empty()).then(|| ImagePaste {
        markdown: markdown.join("\n\n"),
        attachments,
    }))
}

fn add_image(
    image: Image,
    label: &str,
    remaining: &mut usize,
    attachments: &mut Attachments,
    markdown: &mut Vec<String>,
) -> Result<(), String> {
    if image.bytes.is_empty() {
        return Err("The copied image is empty".into());
    }
    let Some(left) = remaining.checked_sub(image.bytes.len()) else {
        return Err("Images can total up to 32 MB per paste".into());
    };
    *remaining = left;

    let id = uuid::Uuid::new_v4().simple().to_string();
    let label = label
        .replace(['\r', '\n'], " ")
        .replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]");
    markdown.push(format!("![{label}]({IMAGE_PREFIX}{id})"));
    attachments.insert(id, ImageAttachment::from_image(image));
    Ok(())
}

fn read_image_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let metadata = path.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected an image file",
        ));
    }
    if metadata.len() > limit as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "images can total up to 32 MB per paste",
        ));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn file_format(path: &Path) -> Option<ImageFormat> {
    Some(
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => ImageFormat::Png,
            "jpg" | "jpeg" | "jfif" => ImageFormat::Jpeg,
            "webp" => ImageFormat::Webp,
            "gif" => ImageFormat::Gif,
            "svg" => ImageFormat::Svg,
            "bmp" => ImageFormat::Bmp,
            "tif" | "tiff" => ImageFormat::Tiff,
            "ico" => ImageFormat::Ico,
            "pnm" | "pbm" | "ppm" | "pgm" | "pam" => ImageFormat::Pnm,
            _ => return None,
        },
    )
}

/// Embed image data when exporting so a note can be opened independently of the workspace.
pub(crate) fn portable_markdown(markdown: &str, attachments: &Attachments) -> String {
    if attachments.is_empty() || !markdown.contains(IMAGE_PREFIX) {
        return markdown.to_string();
    }
    let mut output = String::new();
    let mut cursor = 0;
    for (event, range) in pulldown_cmark::Parser::new(markdown).into_offset_iter() {
        let pulldown_cmark::Event::Start(pulldown_cmark::Tag::Image { dest_url, .. }) = event
        else {
            continue;
        };
        let Some(image) = dest_url
            .strip_prefix(IMAGE_PREFIX)
            .and_then(|id| attachments.get(id))
        else {
            continue;
        };
        let Some(offset) = markdown[range.clone()].rfind(dest_url.as_ref()) else {
            continue;
        };
        let start = range.start + offset;
        if start < cursor {
            continue;
        }
        output.push_str(&markdown[cursor..start]);
        output.push_str(&image.data_url);
        cursor = start + dest_url.len();
    }
    output.push_str(&markdown[cursor..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data, preview};

    fn sample_png() -> Vec<u8> {
        let mut bytes = io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(2, 3, image::Rgba([80, 130, 180, 255]))
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn clipboard_image_is_renderable_after_workspace_round_trip() {
        let image = Image::from_bytes(ImageFormat::Png, sample_png());
        let paste = images_from_clipboard(&ClipboardItem::new_image(&image))
            .unwrap()
            .unwrap();
        let mut workspace = data::seed_data();
        workspace.attachments = paste.attachments;
        workspace.notes[0].body = paste.markdown;
        let backup = serde_json::to_vec(&workspace).unwrap();
        let workspace: data::PersistedData = serde_json::from_slice(&backup).unwrap();
        let markdown = &workspace.notes[0].body;
        let blocks = preview::parse_markdown(markdown, &|_| None);
        let preview::Block::Paragraph(inlines) = &blocks[0] else {
            panic!("expected image paragraph")
        };
        let url = inlines[0].image.as_deref().unwrap();
        assert_eq!(inlines[0].text, "Pasted image");

        let restored = preview_image(url, &workspace.attachments).unwrap();
        assert_eq!(restored.bytes, image.bytes);
        let render = restored
            .to_image_data(gpui::SvgRenderer::new(Arc::new(())))
            .unwrap();
        assert_eq!(render.size(0).width.0, 2);
        assert_eq!(render.size(0).height.0, 3);

        let exported = portable_markdown(markdown, &workspace.attachments);
        assert!(exported.starts_with("![Pasted image](data:image/png;base64,"));
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, pulldown_cmark::Parser::new(&exported));
        assert!(html.contains("<img src=\"data:image/png;base64,"));
        let code = format!("\x60{markdown}\x60");
        assert_eq!(portable_markdown(&code, &workspace.attachments), code);
    }

    #[test]
    fn copying_an_image_file_embeds_its_bytes_and_escapes_the_filename() {
        let temp = std::env::temp_dir().join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir(&temp).unwrap();
        let path = temp.join("Project [draft].PNG");
        std::fs::write(&path, sample_png()).unwrap();
        let clipboard = ClipboardItem {
            entries: vec![ClipboardEntry::ExternalPaths(gpui::ExternalPaths(
                [path].into_iter().collect(),
            ))],
        };
        let paste = images_from_clipboard(&clipboard).unwrap().unwrap();
        std::fs::remove_dir_all(temp).unwrap();
        assert!(paste.markdown.starts_with("![Project \\[draft\\]]("));
        let blocks = preview::parse_markdown(&paste.markdown, &|_| None);
        let preview::Block::Paragraph(inlines) = &blocks[0] else {
            panic!("expected image paragraph")
        };
        let image =
            preview_image(inlines[0].image.as_deref().unwrap(), &paste.attachments).unwrap();
        assert_eq!(image.bytes, sample_png());
    }

    #[test]
    fn text_clipboard_remains_text() {
        let clipboard = ClipboardItem::new_string("plain text".into());
        assert!(images_from_clipboard(&clipboard).unwrap().is_none());
        assert_eq!(clipboard.text().as_deref(), Some("plain text"));
    }
}
