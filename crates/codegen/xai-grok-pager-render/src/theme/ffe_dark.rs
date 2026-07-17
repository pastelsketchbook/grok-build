//! FFE Dark — Fuzzy Find Everything dark theme.
//!
//! Palette from Pastel Sketchbook's FFE theme (mint/seafoam primary,
//! coral secondary, cool navy charcoal base). Source of truth:
//! `~/projects/dotfiles/ffe/ffe.json` (Zed theme) and Ghostty `ffe-dark`.

use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[allow(dead_code)]
mod palette {
    use super::*;

    // ── Backgrounds (cool navy charcoal) ────────────────────────────────
    pub const BG: Color = rgb(30, 35, 43); // #1e232b — terminal / outer
    pub const BG_DARK: Color = rgb(26, 31, 39); // #1a1f27 — elevated / panels
    pub const BG_STORM: Color = rgb(36, 42, 51); // #242a33 — main / editor
    pub const BG_HIGHLIGHT: Color = rgb(46, 52, 64); // #2e3440 — highlight / hover
    pub const BG_ACTIVE: Color = rgb(59, 66, 82); // #3b4252 — selection

    // ── Text / grays ────────────────────────────────────────────────────
    pub const FG: Color = rgb(216, 222, 233); // #d8dee9 — primary
    pub const FG_BRIGHT: Color = rgb(236, 239, 244); // #eceff4 — bright white
    pub const FG_MUTED: Color = rgb(155, 162, 175); // #9ba2af — secondary
    pub const COMMENT: Color = rgb(108, 112, 134); // #6c7086 — dim / muted
    pub const COMMENT_SOFT: Color = rgb(126, 133, 148); // #7e8594 — doc comments

    // ── Accents (FFE signature) ─────────────────────────────────────────
    pub const MINT: Color = rgb(161, 239, 211); // #a1efd3 — primary mint
    pub const TEAL: Color = rgb(79, 214, 190); // #4fd6be — cyan/teal borders
    pub const BLUE: Color = rgb(137, 220, 235); // #89dceb — sky blue
    pub const MAGENTA: Color = rgb(242, 143, 173); // #f28fad — pink/magenta
    pub const RED: Color = rgb(255, 117, 127); // #ff757f — coral red
    pub const YELLOW: Color = rgb(229, 192, 123); // #e5c07b — gold
    pub const PEACH: Color = rgb(240, 169, 136); // #f0a988 — peach/orange

    // Diff backgrounds (tinted sunkens)
    pub const RED_DARK: Color = rgb(76, 43, 44); // #4c2b2c
    pub const GREEN_DARK: Color = rgb(46, 80, 70); // #2e5046
}
use palette::*;

impl Theme {
    /// FFE Dark — cool navy charcoal with mint primary and coral accents.
    pub const fn ffe_dark() -> Self {
        Self {
            bg_base: BG_STORM,
            bg_light: BG_HIGHLIGHT,
            bg_dark: BG_DARK,
            bg_highlight: BG_HIGHLIGHT,
            bg_hover: BG_ACTIVE,
            bg_terminal: BG,

            accent_user: FG_MUTED,
            accent_assistant: MAGENTA,
            accent_thinking: MAGENTA,
            accent_tool: COMMENT_SOFT,
            accent_system: BLUE,
            accent_error: RED,
            accent_success: MINT,
            accent_running: MAGENTA,
            accent_skill: TEAL,

            text_primary: FG,
            text_secondary: FG_MUTED,

            gray_dim: COMMENT,
            gray: COMMENT_SOFT,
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

            selection_border: BG_ACTIVE,
            prompt_border: BG_HIGHLIGHT,
            prompt_border_active: TEAL,
            hover_border: rgb(43, 48, 58), // between storm and highlight

            accent_model: TEAL,

            // Track #1a1f27 (Σ96) → thumb #3b4252 (Σ207); Δ ≥ 30.
            scrollbar_bg: BG_DARK,
            scrollbar_fg: BG_ACTIVE,

            diff_delete_bg: RED_DARK,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_DARK,
            diff_insert_fg: MINT,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: BG_ACTIVE,

            paste_bg: BG_DARK,
            paste_fg: FG_MUTED,
            paste_dim: COMMENT,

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
            md_code_bg: BG_DARK,
            md_text: FG,
            link_fg: TEAL,
        }
    }
}
