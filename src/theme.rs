#![allow(dead_code)]

//! Theme definitions (ported from the Electron `themes.ts`).
//!
//! Only the tokens the shell currently consumes are modelled: sidebar, list,
//! editor backgrounds plus text/accent colors. The full token set (syntax
//! colors, status colors, preview colors, etc.) is specified in `UI-GUIDE.md`.

#[derive(Debug, Clone)]
pub struct Theme {
    pub id: String,
    pub sidebar: gpui::Rgba,
    pub list: gpui::Rgba,
    pub editor: gpui::Rgba,
    pub text: gpui::Rgba,
    pub text_2: gpui::Rgba,
    pub text_3: gpui::Rgba,
    pub accent: gpui::Rgba,
}

impl Theme {
    pub fn sidebar(&self) -> gpui::Rgba {
        self.sidebar
    }
    pub fn list(&self) -> gpui::Rgba {
        self.list
    }
    pub fn editor(&self) -> gpui::Rgba {
        self.editor
    }
    pub fn text(&self) -> gpui::Rgba {
        self.text
    }
    pub fn text_2(&self) -> gpui::Rgba {
        self.text_2
    }
    pub fn text_3(&self) -> gpui::Rgba {
        self.text_3
    }
    pub fn accent(&self) -> gpui::Rgba {
        self.accent
    }
}

fn t(id: &str, sidebar: u32, list: u32, editor: u32, text: u32, text_2: u32, text_3: u32, accent: u32) -> Theme {
    Theme {
        id: id.to_string(),
        sidebar: gpui::rgb(sidebar),
        list: gpui::rgb(list),
        editor: gpui::rgb(editor),
        text: gpui::rgb(text),
        text_2: gpui::rgb(text_2),
        text_3: gpui::rgb(text_3),
        accent: gpui::rgb(accent),
    }
}

/// All themes, keyed by id.
pub fn themes() -> Vec<Theme> {
    vec![
        t("midnight", 0x14151b, 0x191b22, 0x1e2029, 0xe6e8ef, 0xa6acbd, 0x70768a, 0x5d7bf5),
        t("graphite", 0x161616, 0x1c1c1c, 0x222222, 0xececec, 0xb4b4b4, 0x7c7c7c, 0xe2a03f),
        t("nord", 0x242933, 0x2a303c, 0x2e3440, 0xeceff4, 0xc0c8d6, 0x8792a6, 0x88c0d0),
        t("everforest", 0x232a2e, 0x293136, 0x2d353b, 0xd3c6aa, 0xb8bcae, 0x859289, 0xa7c080),
        t("paper", 0xf1efe9, 0xf7f5f0, 0xfffdf8, 0x2b2a27, 0x66635c, 0x98948a, 0x4263eb),
        t("solarized-light", 0xeee8d5, 0xf6f1e1, 0xfdf6e3, 0x3b5158, 0x667c82, 0x94a5a7, 0x268bd2),
        t("sepia", 0xede4d3, 0xf4ecdc, 0xfbf5e9, 0x463a2c, 0x7a6a56, 0xa5967f, 0xb25e34),
        t("lilac", 0xecebf5, 0xf3f2fa, 0xfaf9ff, 0x2d2a3e, 0x65617c, 0x9a96b0, 0x6c56d9),
    ]
}

/// Find a theme by id.
pub fn find(id: &str) -> Option<Theme> {
    themes().into_iter().find(|t| t.id == id)
}
