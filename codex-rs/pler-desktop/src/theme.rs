//! PLER Desktop design tokens ported directly from DeepSeek Harness (`ui-theme/design-platform.css`
//! and `ui-layout/columns.ts`) and Codex TUI semantic color accents.

use egui::Color32;
use egui::CornerRadius;
use egui::Shadow;
use egui::Stroke;
use egui::Style;
use egui::Visuals;
use egui::style::Selection;
use egui::style::WidgetVisuals;
use egui::style::Widgets;

/// Layout column geometry from DeepSeek Harness `ui-layout/columns.ts`.
pub const SIDEBAR_DEFAULT: f32 = 272.0;
pub const SIDEBAR_MIN: f32 = 220.0;
pub const SIDEBAR_MAX: f32 = 380.0;
pub const SIDEBAR_COLLAPSED: f32 = 54.0;
pub const RIGHTBAR_DEFAULT: f32 = 340.0;
pub const RIGHTBAR_MIN: f32 = 260.0;
pub const COMPOSER_MAX_WIDTH: f32 = 760.0;
pub const CHAT_MAX_WIDTH: f32 = 780.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct PlerPalette {
    // Surfaces (--dsw-alias-bg-*, --dsw-specific-*)
    pub bg_base: Color32,
    pub bg_sidebar: Color32,
    pub bg_layer_1: Color32,
    pub bg_layer_2: Color32,
    pub bg_input: Color32,
    pub bg_user_bubble: Color32,
    pub bg_code_block: Color32,
    pub bg_code_banner: Color32,
    pub bg_inline_code: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_sidebar_active: Color32,
    pub bg_hover: Color32,

    // Borders (--dsw-alias-border-*)
    pub border_l1: Color32,
    pub border_l2: Color32,
    pub border_l3: Color32,

    // Text (--dsw-alias-label-*)
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub text_caption: Color32,
    pub text_on_accent: Color32,

    // Brand / Accent (--dsw-static-deepseek-* & Codex Blue)
    pub accent_primary: Color32,
    pub accent_hover: Color32,
    pub accent_soft_bg: Color32,
    pub accent_text: Color32,

    // Status (--dsw-alias-state-*)
    pub success: Color32,
    pub success_bg: Color32,
    pub warn: Color32,
    pub warn_border: Color32,
    pub warn_bg: Color32,
    pub error: Color32,
    pub error_bg: Color32,
    pub done_violet: Color32,

    // Diff (--dsw-alias-file-diff-*)
    pub diff_added_bg: Color32,
    pub diff_added_marker: Color32,
    pub diff_deleted_bg: Color32,
    pub diff_deleted_marker: Color32,
}

impl PlerPalette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    /// Exact dark theme values from `design-platform.css` (`body[data-ds-dark-theme]`).
    pub fn dark() -> Self {
        Self {
            bg_base: Color32::from_rgb(21, 21, 23),            // neutral-bluish-950
            bg_sidebar: Color32::from_rgb(27, 27, 28),         // neutral-bluish-900
            bg_layer_1: Color32::from_rgb(35, 35, 36),         // neutral-bluish-875
            bg_layer_2: Color32::from_rgb(44, 44, 46),         // neutral-bluish-850
            bg_input: Color32::from_rgb(38, 39, 42),           // specific-input-major
            bg_user_bubble: Color32::from_rgb(44, 44, 46),     // specific-bubble
            bg_code_block: Color32::from_rgb(27, 27, 28),      // markdown-code-block
            bg_code_banner: Color32::from_rgb(40, 41, 44),     // markdown-code-block-banner
            bg_inline_code: Color32::from_rgb(41, 41, 41),     // markdown-inline-code
            bg_card: Color32::from_rgb(33, 33, 35),            // card-fill
            bg_card_hover: Color32::from_rgb(41, 41, 44),      // card-fill-hover
            bg_sidebar_active: Color32::from_rgb(53, 54, 56),  // neutral-bluish-800
            bg_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 18),

            border_l1: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            border_l2: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
            border_l3: Color32::from_rgba_unmultiplied(255, 255, 255, 42),

            text_primary: Color32::from_rgb(249, 250, 251),    // neutral-bluish-50
            text_secondary: Color32::from_rgb(207, 211, 214),  // neutral-bluish-300
            text_tertiary: Color32::from_rgb(151, 157, 166),   // neutral-bluish-500
            text_caption: Color32::from_rgb(129, 133, 140),    // neutral-bluish-600
            text_on_accent: Color32::from_rgb(255, 255, 255),

            accent_primary: Color32::from_rgb(86, 134, 254),   // deepseek-450
            accent_hover: Color32::from_rgb(122, 170, 255),    // deepseek-400
            accent_soft_bg: Color32::from_rgb(40, 49, 66),     // deepseek-900
            accent_text: Color32::from_rgb(122, 170, 255),     // deepseek-400

            success: Color32::from_rgb(78, 209, 126),          // green-400
            success_bg: Color32::from_rgb(35, 60, 44),         // green-900
            warn: Color32::from_rgb(245, 158, 11),             // amber-500
            warn_border: Color32::from_rgb(247, 173, 49),      // amber-400
            warn_bg: Color32::from_rgb(39, 36, 31),            // amber-900
            error: Color32::from_rgb(242, 90, 90),             // red-400
            error_bg: Color32::from_rgb(87, 12, 12),           // red-900
            done_violet: Color32::from_rgb(167, 139, 250),     // violet-400

            diff_added_bg: Color32::from_rgb(31, 49, 36),
            diff_added_marker: Color32::from_rgb(65, 201, 119),
            diff_deleted_bg: Color32::from_rgb(60, 31, 27),
            diff_deleted_marker: Color32::from_rgb(250, 66, 62),
        }
    }

    /// Exact light theme values from `design-platform.css` (`body`).
    pub fn light() -> Self {
        Self {
            bg_base: Color32::from_rgb(255, 255, 255),
            bg_sidebar: Color32::from_rgb(249, 250, 251),      // neutral-bluish-50
            bg_layer_1: Color32::from_rgb(245, 246, 247),      // neutral-bluish-60
            bg_layer_2: Color32::from_rgb(235, 238, 242),      // neutral-bluish-100
            bg_input: Color32::from_rgb(255, 255, 255),
            bg_user_bubble: Color32::from_rgb(237, 243, 254),  // deepseek-50
            bg_code_block: Color32::from_rgb(249, 250, 251),
            bg_code_banner: Color32::from_rgb(241, 243, 245),
            bg_inline_code: Color32::from_rgb(245, 245, 245),
            bg_card: Color32::from_rgb(250, 250, 250),
            bg_card_hover: Color32::from_rgb(241, 243, 245),
            bg_sidebar_active: Color32::from_rgb(235, 238, 242),
            bg_hover: Color32::from_rgba_unmultiplied(38, 49, 72, 16),

            border_l1: Color32::from_rgba_unmultiplied(0, 0, 0, 14),
            border_l2: Color32::from_rgba_unmultiplied(0, 0, 0, 26),
            border_l3: Color32::from_rgba_unmultiplied(0, 0, 0, 36),

            text_primary: Color32::from_rgb(15, 17, 21),       // neutral-bluish-1000
            text_secondary: Color32::from_rgb(97, 102, 107),   // neutral-bluish-700
            text_tertiary: Color32::from_rgb(129, 133, 140),   // neutral-bluish-600
            text_caption: Color32::from_rgb(151, 157, 166),    // neutral-bluish-500
            text_on_accent: Color32::from_rgb(255, 255, 255),

            accent_primary: Color32::from_rgb(65, 118, 230),   // deepseek-500
            accent_hover: Color32::from_rgb(86, 134, 254),
            accent_soft_bg: Color32::from_rgb(228, 237, 253),  // deepseek-100
            accent_text: Color32::from_rgb(65, 118, 230),

            success: Color32::from_rgb(34, 197, 94),
            success_bg: Color32::from_rgb(230, 250, 237),
            warn: Color32::from_rgb(221, 134, 41),
            warn_border: Color32::from_rgb(245, 158, 11),
            warn_bg: Color32::from_rgb(254, 245, 231),
            error: Color32::from_rgb(236, 19, 19),
            error_bg: Color32::from_rgb(254, 226, 226),
            done_violet: Color32::from_rgb(124, 58, 237),

            diff_added_bg: Color32::from_rgb(230, 244, 231),
            diff_added_marker: Color32::from_rgb(1, 162, 65),
            diff_deleted_bg: Color32::from_rgb(252, 230, 226),
            diff_deleted_marker: Color32::from_rgb(186, 39, 35),
        }
    }
}

pub fn apply_pler_theme(ctx: &egui::Context, mode: ThemeMode) {
    let p = PlerPalette::for_mode(mode);
    let mut style = Style::default();
    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    visuals.override_text_color = Some(p.text_primary);
    visuals.panel_fill = p.bg_base;
    visuals.window_fill = p.bg_layer_1;
    visuals.extreme_bg_color = p.bg_code_block;
    visuals.faint_bg_color = p.bg_layer_1;
    visuals.code_bg_color = p.bg_inline_code;
    visuals.hyperlink_color = p.accent_text;
    visuals.warn_fg_color = p.warn;
    visuals.error_fg_color = p.error;
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_l2);
    visuals.window_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if mode == ThemeMode::Dark { 110 } else { 36 }),
    };

    visuals.selection = Selection {
        bg_fill: Color32::from_rgba_unmultiplied(86, 134, 254, 90),
        stroke: Stroke::new(1.0_f32, p.accent_primary),
    };

    let rounding = CornerRadius::same(8);
    visuals.widgets = Widgets {
        noninteractive: WidgetVisuals {
            bg_fill: p.bg_base,
            weak_bg_fill: p.bg_layer_1,
            bg_stroke: Stroke::new(1.0_f32, p.border_l1),
            corner_radius: rounding,
            fg_stroke: Stroke::new(1.0_f32, p.text_secondary),
            expansion: 0.0,
        },
        inactive: WidgetVisuals {
            bg_fill: p.bg_layer_1,
            weak_bg_fill: p.bg_layer_1,
            bg_stroke: Stroke::new(1.0_f32, p.border_l2),
            corner_radius: rounding,
            fg_stroke: Stroke::new(1.0_f32, p.text_primary),
            expansion: 0.0,
        },
        hovered: WidgetVisuals {
            bg_fill: p.bg_layer_2,
            weak_bg_fill: p.bg_layer_2,
            bg_stroke: Stroke::new(1.0_f32, p.border_l3),
            corner_radius: rounding,
            fg_stroke: Stroke::new(1.0_f32, p.text_primary),
            expansion: 0.0,
        },
        active: WidgetVisuals {
            bg_fill: p.bg_sidebar_active,
            weak_bg_fill: p.bg_sidebar_active,
            bg_stroke: Stroke::new(1.0_f32, p.accent_primary),
            corner_radius: rounding,
            fg_stroke: Stroke::new(1.0_f32, p.text_primary),
            expansion: 0.0,
        },
        open: WidgetVisuals {
            bg_fill: p.bg_layer_2,
            weak_bg_fill: p.bg_layer_2,
            bg_stroke: Stroke::new(1.0_f32, p.border_l3),
            corner_radius: rounding,
            fg_stroke: Stroke::new(1.0_f32, p.text_primary),
            expansion: 0.0,
        },
    };

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;

    ctx.set_style(style);
}
