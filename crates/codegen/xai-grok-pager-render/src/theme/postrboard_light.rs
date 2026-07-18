use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[allow(dead_code)]
mod palette {
    use super::*;

    pub const BG_TERMINAL: Color = rgb(0xf1, 0xf5, 0xf9); // #f1f5f9
    pub const BG_EDITOR: Color = rgb(0xfa, 0xfa, 0xfa); // #fafafa
    pub const BG_ELEMENT: Color = rgb(0xf8, 0xfa, 0xfc); // #f8fafc
    pub const BG_PANEL: Color = rgb(0xf1, 0xf5, 0xf9); // #f1f5f9
    pub const BG_HOVER: Color = rgb(0xe2, 0xe8, 0xf0); // #e2e8f0
    pub const BG_ACTIVE: Color = rgb(0xcb, 0xd5, 0xe1); // #cbd5e1
    pub const BG_SELECTED: Color = rgb(0xba, 0xe6, 0xfd); // #bae6fd

    pub const FG: Color = rgb(0x11, 0x18, 0x27); // #111827
    pub const FG_MUTED: Color = rgb(0x64, 0x74, 0x8b); // #64748b
    pub const COMMENT: Color = rgb(0x94, 0xa3, 0xb8); // #94a3b8

    pub const BLUE: Color = rgb(0x02, 0x84, 0xc7); // #0284c7
    pub const SKY: Color = rgb(0x03, 0x69, 0xa1); // #0369a1
    pub const CYAN: Color = rgb(0x08, 0x91, 0xb2); // #0891b2
    pub const MAGENTA: Color = rgb(0x93, 0x33, 0xea); // #9333ea
    pub const RED: Color = rgb(0xdc, 0x26, 0x26); // #dc2626
    pub const GREEN: Color = rgb(0x4d, 0x7c, 0x0f); // #4d7c0f
    pub const YELLOW: Color = rgb(0xd9, 0x77, 0x06); // #d97706
    pub const ORANGE: Color = rgb(0x9a, 0x34, 0x12); // #9a3412

    pub const RED_LIGHT: Color = rgb(0xfe, 0xe2, 0xe2); // #fee2e2
    pub const GREEN_LIGHT: Color = rgb(0xec, 0xfc, 0xcb); // #ecfccb
}

use palette::*;

impl Theme {
    pub const fn postrboard_light() -> Self {
        Self {
            bg_base: BG_EDITOR,
            bg_light: BG_HOVER,
            bg_dark: BG_ELEMENT,
            bg_highlight: BG_HOVER,
            bg_hover: BG_SELECTED,
            bg_terminal: BG_TERMINAL,

            accent_user: BLUE,
            accent_assistant: MAGENTA,
            accent_thinking: MAGENTA,
            accent_tool: COMMENT,
            accent_system: BLUE,
            accent_error: RED,
            accent_success: GREEN,
            accent_running: MAGENTA,
            accent_skill: CYAN,

            text_primary: FG,
            text_secondary: FG_MUTED,

            gray_dim: COMMENT,
            gray: FG_MUTED,
            gray_bright: FG,

            command: YELLOW,
            path: ORANGE,
            running: BLUE,
            warning: YELLOW,

            fuzzy_accent: BLUE,

            accent_plan: YELLOW,

            accent_verify: MAGENTA,

            accent_feedback: BLUE,

            accent_remember: GREEN,

            selection_border: BG_ACTIVE,
            prompt_border: BG_HOVER,
            prompt_border_active: BLUE,
            hover_border: BG_ACTIVE,

            accent_model: SKY,

            scrollbar_bg: BG_ELEMENT,
            scrollbar_fg: BG_ACTIVE,

            diff_delete_bg: RED_LIGHT,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_LIGHT,
            diff_insert_fg: GREEN,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: BG_HOVER,

            paste_bg: BG_HOVER,
            paste_fg: FG_MUTED,
            paste_dim: COMMENT,

            md_heading_h1: BLUE,
            md_heading_h1_mod: Modifier::BOLD,
            md_heading_h2: MAGENTA,
            md_heading_h2_mod: Modifier::BOLD,
            md_heading_h3: CYAN,
            md_heading_h3_mod: Modifier::BOLD,
            md_heading_h4: GREEN,
            md_heading_h4_mod: Modifier::BOLD,
            md_heading_h5: YELLOW,
            md_heading_h5_mod: Modifier::BOLD,
            md_heading_h6: FG_MUTED,
            md_heading_h6_mod: Modifier::empty(),
            md_code: SKY,
            md_task_checked: GREEN,
            md_task_unchecked: FG_MUTED,
            md_muted: COMMENT,
            md_code_bg: BG_ELEMENT,
            md_text: FG,
            link_fg: BLUE,
        }
    }
}
