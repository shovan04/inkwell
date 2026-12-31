#![allow(dead_code)]

//! Theme definitions (ported from the Electron `themes.ts`).
//!
//! All 8 themes with their full token set: shell surfaces, syntax colors,
//! note status colors and preview colors.

use gpui::{Rgba, rgba};

#[derive(Debug, Clone)]
pub struct SyntaxColors {
    pub keyword: Rgba,
    pub string: Rgba,
    pub number: Rgba,
    pub comment: Rgba,
    pub function: Rgba,
    pub variable: Rgba,
    pub r#type: Rgba,
    pub tag: Rgba,
    pub attr: Rgba,
    pub operator: Rgba,
    pub punctuation: Rgba,
    pub heading: Rgba,
    pub link: Rgba,
    pub url: Rgba,
    pub meta: Rgba,
    pub property: Rgba,
    pub literal: Rgba,
    pub inserted: Rgba,
    pub deleted: Rgba,
    pub invalid: Rgba,
}

#[derive(Debug, Clone)]
pub struct StatusColors {
    pub active: Rgba,
    pub on_hold: Rgba,
    pub completed: Rgba,
    pub dropped: Rgba,
}

#[derive(Debug, Clone)]
pub struct PreviewColors {
    pub heading: Rgba,
    pub link: Rgba,
    pub quote_bar: Rgba,
    pub hr: Rgba,
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub appearance: String,
    pub sidebar: Rgba,
    pub list: Rgba,
    pub editor: Rgba,
    pub elevated: Rgba,
    pub input: Rgba,
    pub code: Rgba,
    pub code_header: Rgba,
    pub border: Rgba,
    pub border_subtle: Rgba,
    pub text: Rgba,
    pub text_2: Rgba,
    pub text_3: Rgba,
    pub accent: Rgba,
    pub accent_contrast: Rgba,
    pub danger: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub selection: Rgba,
    pub editor_caret: Rgba,
    pub editor_line: Rgba,
    pub editor_gutter: Rgba,
    pub editor_selection: Rgba,
    pub syntax: SyntaxColors,
    pub status: StatusColors,
    pub preview: PreviewColors,
}

impl Theme {
    pub fn is_dark(&self) -> bool {
        self.appearance == "dark"
    }
    pub fn sidebar(&self) -> Rgba {
        self.sidebar
    }
    pub fn list(&self) -> Rgba {
        self.list
    }
    pub fn editor(&self) -> Rgba {
        self.editor
    }
    pub fn elevated(&self) -> Rgba {
        self.elevated
    }
    pub fn input(&self) -> Rgba {
        self.input
    }
    pub fn code(&self) -> Rgba {
        self.code
    }
    pub fn code_header(&self) -> Rgba {
        self.code_header
    }
    pub fn border(&self) -> Rgba {
        self.border
    }
    pub fn border_subtle(&self) -> Rgba {
        self.border_subtle
    }
    pub fn text(&self) -> Rgba {
        self.text
    }
    pub fn text_2(&self) -> Rgba {
        self.text_2
    }
    pub fn text_3(&self) -> Rgba {
        self.text_3
    }
    pub fn accent(&self) -> Rgba {
        self.accent
    }
    pub fn accent_contrast(&self) -> Rgba {
        self.accent_contrast
    }
    pub fn danger(&self) -> Rgba {
        self.danger
    }
    pub fn success(&self) -> Rgba {
        self.success
    }
    pub fn highlight_background(&self) -> Rgba {
        let mut color = self.warning;
        color.a = if self.is_dark() { 0.30 } else { 0.24 };
        color
    }

    pub fn warning(&self) -> Rgba {
        self.warning
    }
    pub fn selection(&self) -> Rgba {
        self.selection
    }
    pub fn editor_caret(&self) -> Rgba {
        self.editor_caret
    }
    pub fn editor_line(&self) -> Rgba {
        self.editor_line
    }
    pub fn editor_gutter(&self) -> Rgba {
        self.editor_gutter
    }
    pub fn editor_selection(&self) -> Rgba {
        self.editor_selection
    }

    /// Text color mixed toward transparent (like CSS color-mix with transparent).
    pub fn alpha(color: Rgba, amount: f32) -> Rgba {
        Rgba { r: color.r, g: color.g, b: color.b, a: color.a * amount }
    }

    pub fn hover(&self) -> Rgba { Self::alpha(self.text, 0.07) }
    pub fn hover_strong(&self) -> Rgba { Self::alpha(self.text, 0.12) }
    pub fn active(&self) -> Rgba { Self::alpha(self.accent, 0.17) }
    pub fn active_neutral(&self) -> Rgba { Self::alpha(self.text, 0.09) }
    pub fn pressed(&self) -> Rgba { Self::alpha(self.text, 0.14) }
    pub fn accent_soft(&self) -> Rgba { Self::alpha(self.accent, 0.16) }
    pub fn accent_softer(&self) -> Rgba { Self::alpha(self.accent, 0.09) }
    pub fn accent_text(&self) -> Rgba {
        if self.is_dark() { mix(self.accent, Rgba { r: 1., g: 1., b: 1., a: 1. }, 0.22) } else { self.accent }
    }
    pub fn danger_soft(&self) -> Rgba { Self::alpha(self.danger, 0.14) }
    pub fn danger_text(&self) -> Rgba {
        if self.is_dark() { mix(self.danger, Rgba { r: 1., g: 1., b: 1., a: 1. }, 0.2) } else { self.danger }
    }
    pub fn success_soft(&self) -> Rgba { Self::alpha(self.success, 0.14) }
    pub fn warning_soft(&self) -> Rgba { Self::alpha(self.warning, 0.14) }
    pub fn text_4(&self) -> Rgba { Self::alpha(self.text_3, 0.62) }
    pub fn border_strong(&self) -> Rgba { Self::alpha(self.text, 0.22) }
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub fn themes() -> Vec<Theme> {
    vec![
        Theme {
            id: "midnight".into(),
            name: "Midnight Ink".into(),
            appearance: "dark".into(),
            sidebar: rgba(0x14151BFF),
            list: rgba(0x191B22FF),
            editor: rgba(0x1E2029FF),
            elevated: rgba(0x262935FF),
            input: rgba(0x22242EFF),
            code: rgba(0x16181FFF),
            code_header: rgba(0x1F222CFF),
            border: rgba(0xFFFFFF14),
            border_subtle: rgba(0xFFFFFF0D),
            text: rgba(0xE6E8EFFF),
            text_2: rgba(0xA6ACBDFF),
            text_3: rgba(0x70768AFF),
            accent: rgba(0x5D7BF5FF),
            accent_contrast: rgba(0xFFFFFFFF),
            danger: rgba(0xF0616DFF),
            success: rgba(0x3FBF8FFF),
            warning: rgba(0xE5A54BFF),
            selection: rgba(0x5D7BF54D),
            editor_caret: rgba(0x8EA6FFFF),
            editor_line: rgba(0xFFFFFF08),
            editor_gutter: rgba(0x565C70FF),
            editor_selection: rgba(0x5D7BF557),
            syntax: SyntaxColors {
                keyword: rgba(0xBB9AF7FF),
                string: rgba(0x9ECE6AFF),
                number: rgba(0xFF9E64FF),
                comment: rgba(0x5C6378FF),
                function: rgba(0x7AA2F7FF),
                variable: rgba(0xC0CAF5FF),
                r#type: rgba(0x2AC3DEFF),
                tag: rgba(0xF7768EFF),
                attr: rgba(0xE0AF68FF),
                operator: rgba(0x89DDFFFF),
                punctuation: rgba(0x8B93A7FF),
                heading: rgba(0x82AAFFFF),
                link: rgba(0x7DCFFFFF),
                url: rgba(0x7DCFFFFF),
                meta: rgba(0xE0AF68FF),
                property: rgba(0x73DACAFF),
                literal: rgba(0xFF9E64FF),
                inserted: rgba(0x9ECE6AFF),
                deleted: rgba(0xF7768EFF),
                invalid: rgba(0xFF5370FF),
            },
            status: StatusColors {
                active: rgba(0x5D8BF4FF),
                on_hold: rgba(0xE0AF68FF),
                completed: rgba(0x4DB88AFF),
                dropped: rgba(0xE06C75FF),
            },
            preview: PreviewColors {
                heading: rgba(0xE6E8EFFF),
                link: rgba(0x7AA2F7FF),
                quote_bar: rgba(0x5D7BF5FF),
                hr: rgba(0xFFFFFF1F),
            },
        },
        Theme {
            id: "graphite".into(),
            name: "Graphite".into(),
            appearance: "dark".into(),
            sidebar: rgba(0x161616FF),
            list: rgba(0x1C1C1CFF),
            editor: rgba(0x222222FF),
            elevated: rgba(0x2B2B2BFF),
            input: rgba(0x272727FF),
            code: rgba(0x1A1A1AFF),
            code_header: rgba(0x252525FF),
            border: rgba(0xFFFFFF16),
            border_subtle: rgba(0xFFFFFF0D),
            text: rgba(0xECECECFF),
            text_2: rgba(0xB4B4B4FF),
            text_3: rgba(0x7C7C7CFF),
            accent: rgba(0xE2A03FFF),
            accent_contrast: rgba(0x1C1408FF),
            danger: rgba(0xEF6B6BFF),
            success: rgba(0x58B98AFF),
            warning: rgba(0xE2A03FFF),
            selection: rgba(0xE2A03F47),
            editor_caret: rgba(0xE2A03FFF),
            editor_line: rgba(0xFFFFFF08),
            editor_gutter: rgba(0x5F5F5FFF),
            editor_selection: rgba(0xE2A03F4D),
            syntax: SyntaxColors {
                keyword: rgba(0xE58E7AFF),
                string: rgba(0xA6C98AFF),
                number: rgba(0xE2A03FFF),
                comment: rgba(0x6F6F6FFF),
                function: rgba(0xE6C07BFF),
                variable: rgba(0xE8E8E8FF),
                r#type: rgba(0x7FBBB3FF),
                tag: rgba(0xE58E7AFF),
                attr: rgba(0xE2A03FFF),
                operator: rgba(0xA0A0A0FF),
                punctuation: rgba(0x9A9A9AFF),
                heading: rgba(0xF0C987FF),
                link: rgba(0xE6C07BFF),
                url: rgba(0xE6C07BFF),
                meta: rgba(0xC9A26BFF),
                property: rgba(0xA6C98AFF),
                literal: rgba(0xE2A03FFF),
                inserted: rgba(0x58B98AFF),
                deleted: rgba(0xEF6B6BFF),
                invalid: rgba(0xEF6B6BFF),
            },
            status: StatusColors {
                active: rgba(0x6AA5E0FF),
                on_hold: rgba(0xE2A03FFF),
                completed: rgba(0x58B98AFF),
                dropped: rgba(0xEF6B6BFF),
            },
            preview: PreviewColors {
                heading: rgba(0xF0F0F0FF),
                link: rgba(0xE6C07BFF),
                quote_bar: rgba(0xE2A03FFF),
                hr: rgba(0xFFFFFF21),
            },
        },
        Theme {
            id: "nord".into(),
            name: "Nord".into(),
            appearance: "dark".into(),
            sidebar: rgba(0x242933FF),
            list: rgba(0x2A303CFF),
            editor: rgba(0x2E3440FF),
            elevated: rgba(0x3B4252FF),
            input: rgba(0x343B49FF),
            code: rgba(0x272C36FF),
            code_header: rgba(0x333A48FF),
            border: rgba(0xD8DEE91A),
            border_subtle: rgba(0xD8DEE90F),
            text: rgba(0xECEFF4FF),
            text_2: rgba(0xC0C8D6FF),
            text_3: rgba(0x8792A6FF),
            accent: rgba(0x88C0D0FF),
            accent_contrast: rgba(0x1C222CFF),
            danger: rgba(0xBF616AFF),
            success: rgba(0xA3BE8CFF),
            warning: rgba(0xEBCB8BFF),
            selection: rgba(0x88C0D047),
            editor_caret: rgba(0x88C0D0FF),
            editor_line: rgba(0xFFFFFF08),
            editor_gutter: rgba(0x616E88FF),
            editor_selection: rgba(0x88C0D04D),
            syntax: SyntaxColors {
                keyword: rgba(0x81A1C1FF),
                string: rgba(0xA3BE8CFF),
                number: rgba(0xB48EADFF),
                comment: rgba(0x616E88FF),
                function: rgba(0x88C0D0FF),
                variable: rgba(0xD8DEE9FF),
                r#type: rgba(0x8FBCBBFF),
                tag: rgba(0x81A1C1FF),
                attr: rgba(0x8FBCBBFF),
                operator: rgba(0x81A1C1FF),
                punctuation: rgba(0xAEB8C9FF),
                heading: rgba(0x88C0D0FF),
                link: rgba(0x88C0D0FF),
                url: rgba(0x88C0D0FF),
                meta: rgba(0xEBCB8BFF),
                property: rgba(0xD8DEE9FF),
                literal: rgba(0x81A1C1FF),
                inserted: rgba(0xA3BE8CFF),
                deleted: rgba(0xBF616AFF),
                invalid: rgba(0xBF616AFF),
            },
            status: StatusColors {
                active: rgba(0x81A1C1FF),
                on_hold: rgba(0xEBCB8BFF),
                completed: rgba(0xA3BE8CFF),
                dropped: rgba(0xBF616AFF),
            },
            preview: PreviewColors {
                heading: rgba(0xECEFF4FF),
                link: rgba(0x88C0D0FF),
                quote_bar: rgba(0x88C0D0FF),
                hr: rgba(0xD8DEE926),
            },
        },
        Theme {
            id: "everforest".into(),
            name: "Everforest".into(),
            appearance: "dark".into(),
            sidebar: rgba(0x232A2EFF),
            list: rgba(0x293136FF),
            editor: rgba(0x2D353BFF),
            elevated: rgba(0x343F44FF),
            input: rgba(0x333D42FF),
            code: rgba(0x272E33FF),
            code_header: rgba(0x313A3FFF),
            border: rgba(0xD3C6AA1A),
            border_subtle: rgba(0xD3C6AA0F),
            text: rgba(0xD3C6AAFF),
            text_2: rgba(0xB8BCAEFF),
            text_3: rgba(0x859289FF),
            accent: rgba(0xA7C080FF),
            accent_contrast: rgba(0x1C241DFF),
            danger: rgba(0xE67E80FF),
            success: rgba(0xA7C080FF),
            warning: rgba(0xDBBC7FFF),
            selection: rgba(0xA7C08042),
            editor_caret: rgba(0xA7C080FF),
            editor_line: rgba(0xFFFFFF09),
            editor_gutter: rgba(0x5C6A64FF),
            editor_selection: rgba(0xA7C08047),
            syntax: SyntaxColors {
                keyword: rgba(0xE67E80FF),
                string: rgba(0xA7C080FF),
                number: rgba(0xD699B6FF),
                comment: rgba(0x76817AFF),
                function: rgba(0x7FBBB3FF),
                variable: rgba(0xD3C6AAFF),
                r#type: rgba(0xDBBC7FFF),
                tag: rgba(0xE69875FF),
                attr: rgba(0xA7C080FF),
                operator: rgba(0xE69875FF),
                punctuation: rgba(0x9DA9A0FF),
                heading: rgba(0xA7C080FF),
                link: rgba(0x7FBBB3FF),
                url: rgba(0x7FBBB3FF),
                meta: rgba(0xD699B6FF),
                property: rgba(0x83C092FF),
                literal: rgba(0xD699B6FF),
                inserted: rgba(0xA7C080FF),
                deleted: rgba(0xE67E80FF),
                invalid: rgba(0xE67E80FF),
            },
            status: StatusColors {
                active: rgba(0x7FBBB3FF),
                on_hold: rgba(0xDBBC7FFF),
                completed: rgba(0xA7C080FF),
                dropped: rgba(0xE67E80FF),
            },
            preview: PreviewColors {
                heading: rgba(0xD3C6AAFF),
                link: rgba(0x7FBBB3FF),
                quote_bar: rgba(0xA7C080FF),
                hr: rgba(0xD3C6AA26),
            },
        },
        Theme {
            id: "paper".into(),
            name: "Paper".into(),
            appearance: "light".into(),
            sidebar: rgba(0xF1EFE9FF),
            list: rgba(0xF7F5F0FF),
            editor: rgba(0xFFFDF8FF),
            elevated: rgba(0xFFFFFFFF),
            input: rgba(0xFFFFFFFF),
            code: rgba(0xF4F1EAFF),
            code_header: rgba(0xEAE6DCFF),
            border: rgba(0x2823191C),
            border_subtle: rgba(0x28231911),
            text: rgba(0x2B2A27FF),
            text_2: rgba(0x66635CFF),
            text_3: rgba(0x98948AFF),
            accent: rgba(0x4263EBFF),
            accent_contrast: rgba(0xFFFFFFFF),
            danger: rgba(0xD64545FF),
            success: rgba(0x2F9E6EFF),
            warning: rgba(0xC98A1BFF),
            selection: rgba(0x4263EB33),
            editor_caret: rgba(0x2B2A27FF),
            editor_line: rgba(0x3C321E09),
            editor_gutter: rgba(0xB3AEA2FF),
            editor_selection: rgba(0x4263EB33),
            syntax: SyntaxColors {
                keyword: rgba(0xB5307CFF),
                string: rgba(0x3D8A45FF),
                number: rgba(0xB35C1EFF),
                comment: rgba(0xA39E93FF),
                function: rgba(0x3B6FC4FF),
                variable: rgba(0x2B2A27FF),
                r#type: rgba(0x0E7C86FF),
                tag: rgba(0xB5307CFF),
                attr: rgba(0xB35C1EFF),
                operator: rgba(0x6B6A66FF),
                punctuation: rgba(0x8A877FFF),
                heading: rgba(0x2B2A27FF),
                link: rgba(0x4263EBFF),
                url: rgba(0x4263EBFF),
                meta: rgba(0x8A6D1FFF),
                property: rgba(0x2F7D5BFF),
                literal: rgba(0xB35C1EFF),
                inserted: rgba(0x2F9E6EFF),
                deleted: rgba(0xD64545FF),
                invalid: rgba(0xD64545FF),
            },
            status: StatusColors {
                active: rgba(0x4263EBFF),
                on_hold: rgba(0xC98A1BFF),
                completed: rgba(0x2F9E6EFF),
                dropped: rgba(0xD64545FF),
            },
            preview: PreviewColors {
                heading: rgba(0x25231FFF),
                link: rgba(0x4263EBFF),
                quote_bar: rgba(0x4263EBFF),
                hr: rgba(0x28231924),
            },
        },
        Theme {
            id: "solarized-light".into(),
            name: "Solarized Light".into(),
            appearance: "light".into(),
            sidebar: rgba(0xEEE8D5FF),
            list: rgba(0xF6F1E1FF),
            editor: rgba(0xFDF6E3FF),
            elevated: rgba(0xFFFBF0FF),
            input: rgba(0xFFFDF5FF),
            code: rgba(0xF3EDDAFF),
            code_header: rgba(0xE9E2CDFF),
            border: rgba(0x0736421F),
            border_subtle: rgba(0x07364212),
            text: rgba(0x3B5158FF),
            text_2: rgba(0x667C82FF),
            text_3: rgba(0x94A5A7FF),
            accent: rgba(0x268BD2FF),
            accent_contrast: rgba(0xFFFFFFFF),
            danger: rgba(0xDC322FFF),
            success: rgba(0x7A8A00FF),
            warning: rgba(0xB58900FF),
            selection: rgba(0x268BD238),
            editor_caret: rgba(0x268BD2FF),
            editor_line: rgba(0x07364209),
            editor_gutter: rgba(0xA3B0ACFF),
            editor_selection: rgba(0x268BD238),
            syntax: SyntaxColors {
                keyword: rgba(0x859900FF),
                string: rgba(0x2AA198FF),
                number: rgba(0xD33682FF),
                comment: rgba(0x93A1A1FF),
                function: rgba(0x268BD2FF),
                variable: rgba(0x3B5158FF),
                r#type: rgba(0xB58900FF),
                tag: rgba(0x268BD2FF),
                attr: rgba(0xB58900FF),
                operator: rgba(0x859900FF),
                punctuation: rgba(0x7D9196FF),
                heading: rgba(0x268BD2FF),
                link: rgba(0x268BD2FF),
                url: rgba(0x268BD2FF),
                meta: rgba(0xCB4B16FF),
                property: rgba(0x268BD2FF),
                literal: rgba(0x2AA198FF),
                inserted: rgba(0x859900FF),
                deleted: rgba(0xDC322FFF),
                invalid: rgba(0xDC322FFF),
            },
            status: StatusColors {
                active: rgba(0x268BD2FF),
                on_hold: rgba(0xB58900FF),
                completed: rgba(0x7A8A00FF),
                dropped: rgba(0xDC322FFF),
            },
            preview: PreviewColors {
                heading: rgba(0x073642FF),
                link: rgba(0x268BD2FF),
                quote_bar: rgba(0x268BD2FF),
                hr: rgba(0x07364226),
            },
        },
        Theme {
            id: "sepia".into(),
            name: "Sepia".into(),
            appearance: "light".into(),
            sidebar: rgba(0xEDE4D3FF),
            list: rgba(0xF4ECDCFF),
            editor: rgba(0xFBF5E9FF),
            elevated: rgba(0xFFFAF0FF),
            input: rgba(0xFFFAF0FF),
            code: rgba(0xF1E8D7FF),
            code_header: rgba(0xE7DCC7FF),
            border: rgba(0x46321921),
            border_subtle: rgba(0x46321913),
            text: rgba(0x463A2CFF),
            text_2: rgba(0x7A6A56FF),
            text_3: rgba(0xA5967FFF),
            accent: rgba(0xB25E34FF),
            accent_contrast: rgba(0xFFFFFFFF),
            danger: rgba(0xC0392BFF),
            success: rgba(0x4E8A5AFF),
            warning: rgba(0xC08A2EFF),
            selection: rgba(0xB25E3433),
            editor_caret: rgba(0x8A4A2AFF),
            editor_line: rgba(0x5A3C140A),
            editor_gutter: rgba(0xC0B29CFF),
            editor_selection: rgba(0xB25E3438),
            syntax: SyntaxColors {
                keyword: rgba(0xA03A5EFF),
                string: rgba(0x4F7D55FF),
                number: rgba(0xB5651DFF),
                comment: rgba(0xA3957FFF),
                function: rgba(0x3F6D8EFF),
                variable: rgba(0x463A2CFF),
                r#type: rgba(0x8A6D1FFF),
                tag: rgba(0xA03A5EFF),
                attr: rgba(0xB5651DFF),
                operator: rgba(0x7A6A56FF),
                punctuation: rgba(0x8F8069FF),
                heading: rgba(0x33291DFF),
                link: rgba(0xA04F28FF),
                url: rgba(0xA04F28FF),
                meta: rgba(0x8A6D1FFF),
                property: rgba(0x4F7D55FF),
                literal: rgba(0xB5651DFF),
                inserted: rgba(0x4E8A5AFF),
                deleted: rgba(0xC0392BFF),
                invalid: rgba(0xC0392BFF),
            },
            status: StatusColors {
                active: rgba(0x3F6D8EFF),
                on_hold: rgba(0xC08A2EFF),
                completed: rgba(0x4E8A5AFF),
                dropped: rgba(0xC0392BFF),
            },
            preview: PreviewColors {
                heading: rgba(0x33291DFF),
                link: rgba(0xA04F28FF),
                quote_bar: rgba(0xB25E34FF),
                hr: rgba(0x46321929),
            },
        },
        Theme {
            id: "lilac".into(),
            name: "Lilac".into(),
            appearance: "light".into(),
            sidebar: rgba(0xECEBF5FF),
            list: rgba(0xF3F2FAFF),
            editor: rgba(0xFAF9FFFF),
            elevated: rgba(0xFFFFFFFF),
            input: rgba(0xFFFFFFFF),
            code: rgba(0xF1F0F8FF),
            code_header: rgba(0xE8E6F3FF),
            border: rgba(0x2D2A3E1C),
            border_subtle: rgba(0x2D2A3E11),
            text: rgba(0x2D2A3EFF),
            text_2: rgba(0x65617CFF),
            text_3: rgba(0x9A96B0FF),
            accent: rgba(0x6C56D9FF),
            accent_contrast: rgba(0xFFFFFFFF),
            danger: rgba(0xD1435BFF),
            success: rgba(0x2E9E76FF),
            warning: rgba(0xC2892BFF),
            selection: rgba(0x6C56D933),
            editor_caret: rgba(0x6C56D9FF),
            editor_line: rgba(0x3C287809),
            editor_gutter: rgba(0xB6B2C9FF),
            editor_selection: rgba(0x6C56D938),
            syntax: SyntaxColors {
                keyword: rgba(0x8F3FB8FF),
                string: rgba(0x2E8A6AFF),
                number: rgba(0xC4652BFF),
                comment: rgba(0xA09CB5FF),
                function: rgba(0x4A6FD4FF),
                variable: rgba(0x2D2A3EFF),
                r#type: rgba(0x0F8A9AFF),
                tag: rgba(0xC4457AFF),
                attr: rgba(0xC4652BFF),
                operator: rgba(0x77738EFF),
                punctuation: rgba(0x8F8BA6FF),
                heading: rgba(0x2D2A3EFF),
                link: rgba(0x6C56D9FF),
                url: rgba(0x6C56D9FF),
                meta: rgba(0x8A6D1FFF),
                property: rgba(0x3F7F9EFF),
                literal: rgba(0xC4652BFF),
                inserted: rgba(0x2E9E76FF),
                deleted: rgba(0xD1435BFF),
                invalid: rgba(0xD1435BFF),
            },
            status: StatusColors {
                active: rgba(0x6C56D9FF),
                on_hold: rgba(0xC2892BFF),
                completed: rgba(0x2E9E76FF),
                dropped: rgba(0xD1435BFF),
            },
            preview: PreviewColors {
                heading: rgba(0x26233AFF),
                link: rgba(0x6C56D9FF),
                quote_bar: rgba(0x6C56D9FF),
                hr: rgba(0x2D2A3E24),
            },
        },
    ]
}

/// Find a theme by id.
pub fn find(id: &str) -> Option<Theme> {
    themes().into_iter().find(|t| t.id == id)
}
