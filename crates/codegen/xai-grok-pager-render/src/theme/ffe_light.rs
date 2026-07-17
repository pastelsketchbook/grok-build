//! FFE Light — Fuzzy Find Everything light theme.
//!
//! Light counterpart to FFE Dark. Cool pale-gray base with deepened mint,
//! coral, and gold accents for contrast on bright backgrounds. Source of
//! truth: `~/projects/dotfiles/ffe/ffe.json` and Ghostty `ffe-light`.

use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[allow(dead_code)]
mod palette {
    use super::*;

    // ── Backgrounds (cool pale grays) ───────────────────────────────────
    pub const BG: Color = rgb(232, 236, 240); // #e8ecf0 — outer / status
    pub const BG_ELEVATED: Color = rgb(245, 247, 250); // #f5f7fa — panels
    pub const BG_STORM: Color = rgb(237, 240, 244); // #edf0f4 — main / editor
    pub const BG_HIGHLIGHT: Color = rgb(221, 225, 232); // #dde1e8 — highlight / hover
    pub const BG_BORDER: Color = rgb(201, 205, 214); // #c9cdd6 — borders / selection
    pub const BG_SELECTED: Color = rgb(216, 208, 197); // #d8d0c5 — soft warm select

    // ── Text / grays ────────────────────────────────────────────────────
    pub const FG: Color = rgb(30, 35, 43); // #1e232b — primary
    pub const FG_MUTED: Color = rgb(74, 80, 96); // #4a5060 — secondary
    pub const COMMENT: Color = rgb(124, 132, 150); // #7c8496 — dim
    pub const COMMENT_SOFT: Color = rgb(155, 162, 175); // #9ba2af — softer dim

    // ── Accents (deepened for light-bg contrast) ────────────────────────
    pub const MINT: Color = rgb(26, 138, 110); // #1a8a6e — primary green
    pub const TEAL: Color = rgb(42, 157, 132); // #2a9d84 — cyan/teal
    pub const BLUE: Color = rgb(58, 142, 164); // #3a8ea4 — sky blue
    pub const MAGENTA: Color = rgb(192, 88, 122); // #c0587a — pink/magenta
    pub const RED: Color = rgb(201, 67, 78); // #c9434e — coral red
    pub const YELLOW: Color = rgb(184, 146, 13); // #b8920d — gold
    pub const PEACH: Color = rgb(192, 121, 32); // #c07920 — peach/orange
    pub const WARM_ACCENT: Color = rgb(184, 169, 144); // #b8a990 — soft focus border

    // Diff backgrounds
    pub const RED_LIGHT: Color = rgb(251, 224, 221); // #fbe0dd
    pub const GREEN_LIGHT: Color = rgb(216, 240, 232); // #d8f0e8
}
use palette::*;

impl Theme {
    /// FFE Light — cool pale base with deepened mint/coral accents.
    pub const fn ffe_light() -> Self {
        Self {
            bg_base: BG_STORM,
            bg_light: BG_HIGHLIGHT,
            bg_dark: BG_ELEVATED,
            bg_highlight: BG_HIGHLIGHT,
            bg_hover: BG_SELECTED,
            bg_terminal: BG,

            accent_user: FG_MUTED,
            accent_assistant: MAGENTA,
            accent_thinking: MAGENTA,
            accent_tool: COMMENT,
            accent_system: BLUE,
            accent_error: RED,
            accent_success: MINT,
            accent_running: MAGENTA,
            accent_skill: TEAL,

            text_primary: FG,
            text_secondary: FG_MUTED,

            gray_dim: COMMENT_SOFT,
            gray: COMMENT,
            gray_bright: FG_MUTED,

            command: YELLOW,
            path: PEACH,
            running: BLUE,
            warning: YELLOW,

            fuzzy_accent: MINT,

            accent_plan: YELLOW,

            accent_verify: MAGENTA,

            accent_feedback: TEAL,

            accent_remember: MINT,

            selection_border: BG_BORDER,
            prompt_border: BG_HIGHLIGHT,
            prompt_border_active: WARM_ACCENT,
            hover_border: BG_BORDER,

            accent_model: TEAL,

            // Track #f5f7fa (Σ742) → thumb #c9cdd6 (Σ620); Δ ≤ -30.
            scrollbar_bg: BG_ELEVATED,
            scrollbar_fg: BG_BORDER,

            diff_delete_bg: RED_LIGHT,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_LIGHT,
            diff_insert_fg: MINT,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: BG_HIGHLIGHT,

            paste_bg: BG_HIGHLIGHT,
            paste_fg: FG_MUTED,
            paste_dim: COMMENT_SOFT,

            md_heading_h1: MINT,
            md_heading_h1_mod: Modifier::BOLD,
            md_heading_h2: TEAL,
            md_heading_h2_mod: Modifier::BOLD,
            md_heading_h3: MAGENTA,
            md_heading_h3_mod: Modifier::BOLD,
            md_heading_h4: BLUE,
            md_heading_h4_mod: Modifier::BOLD,
            md_heading_h5: YELLOW,
            md_heading_h5_mod: Modifier::BOLD,
            md_heading_h6: FG_MUTED,
            md_heading_h6_mod: Modifier::empty(),
            md_code: BLUE,
            md_task_checked: MINT,
            md_task_unchecked: FG_MUTED,
            md_muted: COMMENT,
            md_code_bg: BG_ELEVATED,
            md_text: FG,
            link_fg: TEAL,
        }
    }
}
