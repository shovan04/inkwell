use super::*;

impl InkwellShell {
    pub(super) fn parse_backup(text: &str) -> Result<PersistedData, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| e.to_string())?;
        let data = value
            .get("data")
            .cloned()
            .unwrap_or(value);
        serde_json::from_value(data).map_err(|e| e.to_string())
    }

    pub(super) fn export_backup(&mut self, _cx: &mut Context<Self>) -> Result<Option<String>, String> {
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

    pub(super) fn import_backup_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    pub(super) fn export_note(&mut self, note_id: &str, markdown: bool, cx: &mut Context<Self>) {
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

    pub(super) fn note_to_html(&self, note: &Note) -> String {
        let mut body = String::new();
        let options = pulldown_cmark::Options::ENABLE_TABLES
            | pulldown_cmark::Options::ENABLE_STRIKETHROUGH
            | pulldown_cmark::Options::ENABLE_TASKLISTS
            | pulldown_cmark::Options::ENABLE_MATH
            | pulldown_cmark::Options::ENABLE_FOOTNOTES;
        let markdown = crate::attachments::portable_markdown(&note.body, &self.data.attachments);
        pulldown_cmark::html::push_html(
            &mut body,
            pulldown_cmark::Parser::new_ext(&markdown, options),
        );
        let theme = self.current_theme();
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        format!(
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>\n  body {{ font-family: -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, Helvetica, Arial, sans-serif; color: {}; background: {}; max-width: 780px; margin: 40px auto; padding: 0 24px 80px; line-height: 1.7; }}\n  h1,h2,h3,h4,h5,h6 {{ color: {}; line-height: 1.3; }}\n  code {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 90%; background: {}; padding: 2px 5px; border-radius: 4px; }}\n  pre {{ background: {}; padding: 14px 16px; border-radius: 8px; overflow: auto; }}\n  pre code {{ background: none; padding: 0; }}\n  blockquote {{ border-left: 3px solid {}; margin: 0; padding-left: 14px; color: {}; }}\n  img {{ max-width: 100%; height: auto; }}\n  table {{ border-collapse: collapse; width: 100%; }}\n  th,td {{ border: 1px solid {}; padding: 6px 10px; text-align: left; }}\n</style>\n</head>\n<body>\n<h1>{}</h1>\n{}\n</body>\n</html>\n",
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



    pub(super) fn import_markdown_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    pub(super) fn import_markdown_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    pub(super) fn notebook_id_by_path(&self, path: &str) -> Option<String> {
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

    pub(super) fn import_markdown_paths(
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
}
