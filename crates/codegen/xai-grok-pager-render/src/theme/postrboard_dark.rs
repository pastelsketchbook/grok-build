use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[allow(dead_code)]
mod palette {
    use super::*;

    pub const BG_TERMINAL: Color = rgb(0x13, 0x14, 0x1c); // #13141c
    pub const BG_EDITOR: Color = rgb(0x1a, 0x1b, 0x26); // #1a1b26
    pub const BG_ELEMENT: Color = rgb(0x1e, 0x1f, 0x2b); // #1e1f2b
    pub const BG_PANEL: Color = rgb(0x16, 0x17, 0x1f); // #16171f
    pub const BG_HOVER: Color = rgb(0x2a, 0x2d, 0x3d); // #2a2d3d
    pub const BG_ACTIVE: Color = rgb(0x36, 0x3a, 0x4f); // #363a4f

    pub const FG: Color = rgb(0xe2, 0xe8, 0xf0); // #e2e8f0
    pub const FG_BRIGHT: Color = rgb(0xf1, 0xf5, 0xf9); // #f1f5f9
    pub const FG_MUTED: Color = rgb(0x7c, 0x8d, 0xa3); // #7c8da3
    pub const COMMENT: Color = rgb(0x4e, 0x56, 0x68); // #4e5668

    pub const BLUE: Color = rgb(0x4f, 0xb6, 0xe8); // #4fb6e8
    pub const SKY: Color = rgb(0x60, 0xa5, 0xfa); // #60a5fa
    pub const CYAN: Color = rgb(0x22, 0xd3, 0xee); // #22d3ee
    pub const MAGENTA: Color = rgb(0xc0, 0x84, 0xfc); // #c084fc
    pub const RED: Color = rgb(0xf8, 0x71, 0x71); // #f87171
    pub const GREEN: Color = rgb(0x84, 0xcc, 0x16); // #84cc16
    pub const YELLOW: Color = rgb(0xfb, 0xbf, 0x24); // #fbbf24
    pub const ORANGE: Color = rgb(0xfb, 0x92, 0x3c); // #fb923c

    pub const RED_DARK: Color = rgb(0x4c, 0x2b, 0x2c);
    pub const GREEN_DARK: Color = rgb(0x3d, 0x5c, 0x0f);
}

use palette::*;

impl Theme {
    pub const fn postrboard_dark() -> Self {
        Self {
            bg_base: BG_EDITOR,
            bg_light: BG_ELEMENT,
            bg_dark: BG_PANEL,
            bg_highlight: BG_HOVER,
            bg_hover: BG_ACTIVE,
            bg_terminal: BG_TERMINAL,

            accent_user: BLUE,
            accent_assistant: MAGENTA,
            accent_thinking: MAGENTA,
            accent_tool: FG_MUTED,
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
            hover_border: rgb(0x24, 0x27, 0x38),

            accent_model: SKY,

            scrollbar_bg: BG_PANEL,
            scrollbar_fg: BG_HOVER,

            diff_delete_bg: RED_DARK,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_DARK,
            diff_insert_fg: GREEN,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: BG_ACTIVE,

            paste_bg: BG_PANEL,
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
            md_code_bg: BG_PANEL,
            md_text: FG,
            link_fg: BLUE,
        }
    }
}
