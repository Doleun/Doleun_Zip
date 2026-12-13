use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;

use crate::settings::ThemeMode;

pub const BG: egui::Color32 = egui::Color32::from_rgb(0xF7, 0xF7, 0xF5);
pub const SURFACE: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const SURFACE_2: egui::Color32 = egui::Color32::from_rgb(0xF1, 0xF2, 0xF4);
pub const TEXT: egui::Color32 = egui::Color32::from_rgb(0x1F, 0x23, 0x28);
pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x72, 0x80);
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(0xE5, 0xE7, 0xEB);
pub const PRIMARY: egui::Color32 = egui::Color32::from_rgb(0x25, 0x63, 0xEB);
pub const PRIMARY_HOVER: egui::Color32 = egui::Color32::from_rgb(0x1D, 0x4E, 0xD8);
pub const PRIMARY_SOFT: egui::Color32 = egui::Color32::from_rgb(0xDB, 0xEA, 0xFE);
pub const SUCCESS: egui::Color32 = egui::Color32::from_rgb(0x16, 0xA3, 0x4A);
pub const DANGER: egui::Color32 = egui::Color32::from_rgb(0xDC, 0x26, 0x26);
pub const WARNING: egui::Color32 = egui::Color32::from_rgb(0xF5, 0x9B, 0x0B);
pub const INFO: egui::Color32 = egui::Color32::from_rgb(0x0E, 0xA5, 0xE9);

static DARK_MODE: AtomicBool = AtomicBool::new(false);

/// 타입 역할별 크기. 임의 size float 대신 이 상수만 쓴다.
pub const MENU: f32 = 13.0;
pub const BODY: f32 = 15.0;
pub const CAPTION: f32 = 12.0;
pub const H3: f32 = 18.0;
#[allow(dead_code)]
pub const H2: f32 = 22.0;
#[allow(dead_code)]
pub const H1: f32 = 28.0;

pub fn bg() -> egui::Color32 {
    if is_dark() { DARK_BG } else { BG }
}

pub fn surface() -> egui::Color32 {
    if is_dark() { DARK_SURFACE } else { SURFACE }
}

pub fn surface_2() -> egui::Color32 {
    if is_dark() { DARK_SURFACE_2 } else { SURFACE_2 }
}

pub fn text() -> egui::Color32 {
    if is_dark() { DARK_TEXT } else { TEXT }
}

pub fn text_muted() -> egui::Color32 {
    if is_dark() {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 153)
    } else {
        TEXT_MUTED
    }
}

pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

pub fn sidebar() -> egui::Color32 {
    if is_dark() { DARK_SIDEBAR } else { BG }
}

#[allow(dead_code)]
pub fn input() -> egui::Color32 {
    if is_dark() { DARK_INPUT } else { SURFACE_2 }
}

#[allow(dead_code)]
pub fn text_faint() -> egui::Color32 {
    if is_dark() {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 102)
    } else {
        TEXT_MUTED
    }
}

#[allow(dead_code)]
pub fn selection() -> egui::Color32 {
    if is_dark() {
        egui::Color32::from_rgba_unmultiplied(94, 161, 255, 51)
    } else {
        PRIMARY_SOFT
    }
}

#[allow(dead_code)]
pub fn selection_text() -> egui::Color32 {
    if is_dark() {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 204)
    } else {
        TEXT
    }
}

pub fn primary() -> egui::Color32 {
    if is_dark() { DARK_PRIMARY } else { PRIMARY }
}

#[allow(dead_code)]
pub fn primary_hover() -> egui::Color32 {
    if is_dark() { DARK_PRIMARY_HOVER } else { PRIMARY_HOVER }
}

pub fn primary_soft() -> egui::Color32 {
    if is_dark() {
        egui::Color32::from_rgba_unmultiplied(94, 161, 255, 51)
    } else {
        PRIMARY_SOFT
    }
}

pub fn success() -> egui::Color32 {
    if is_dark() { DARK_SUCCESS } else { SUCCESS }
}

pub fn danger() -> egui::Color32 {
    if is_dark() { DARK_DANGER } else { DANGER }
}

#[allow(dead_code)]
pub fn warning() -> egui::Color32 {
    if is_dark() { DARK_WARNING } else { WARNING }
}

#[allow(dead_code)]
pub fn info() -> egui::Color32 {
    if is_dark() { DARK_INFO } else { INFO }
}

const DARK_BG: egui::Color32 = egui::Color32::from_rgb(0x16, 0x18, 0x1A);
const DARK_SURFACE: egui::Color32 = egui::Color32::from_rgb(0x1E, 0x21, 0x24);
const DARK_SURFACE_2: egui::Color32 = egui::Color32::from_rgb(0x2A, 0x2E, 0x32);
const DARK_SIDEBAR: egui::Color32 = egui::Color32::from_rgb(0x12, 0x14, 0x16);
const DARK_INPUT: egui::Color32 = egui::Color32::from_rgb(0x0E, 0x10, 0x12);
const DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
const DARK_BORDER: egui::Color32 = egui::Color32::from_rgb(0x2A, 0x2E, 0x32);
const DARK_PRIMARY: egui::Color32 = egui::Color32::from_rgb(0x5E, 0xA1, 0xFF);
const DARK_PRIMARY_HOVER: egui::Color32 = egui::Color32::from_rgb(0x45, 0x85, 0xE6);
const DARK_SUCCESS: egui::Color32 = egui::Color32::from_rgb(0x5E, 0xFF, 0x6C);
const DARK_WARNING: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xBD, 0x5E);
const DARK_DANGER: egui::Color32 = egui::Color32::from_rgb(0xFF, 0x6E, 0x5E);
const DARK_INFO: egui::Color32 = egui::Color32::from_rgb(0x5E, 0xF1, 0xFF);

pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    DARK_MODE.store(mode == ThemeMode::Dark, Ordering::Relaxed);
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "pretendard".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Pretendard-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pretendard-semibold".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Pretendard-SemiBold.ttf"
        ))),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "pretendard".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "pretendard".to_owned());
    fonts.families.insert(
        egui::FontFamily::Name("semibold".into()),
        vec!["pretendard-semibold".to_owned(), "pretendard".to_owned()],
    );

    ctx.set_fonts(fonts);
    ctx.set_theme(match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
    });
    ctx.set_visuals_of(egui::Theme::Light, visuals(false));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(true));
    ctx.style_mut_of(egui::Theme::Light, configure_style);
    ctx.style_mut_of(egui::Theme::Dark, configure_style);
}

pub fn set_mode(ctx: &egui::Context, mode: ThemeMode) {
    DARK_MODE.store(mode == ThemeMode::Dark, Ordering::Relaxed);
    ctx.set_theme(match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
    });
    crate::titlebar::apply_current(mode == ThemeMode::Dark);
}

pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("semibold".into()))
}

pub fn regular(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Proportional)
}

pub fn strong(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).font(semibold(size))
}

fn configure_style(style: &mut egui::Style) {
    style.spacing.item_spacing = egui::vec2(8.0, 4.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.floating_allocated_width = 0.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.0;
    style.spacing.scroll.interact_background_opacity = 0.0;
    style.spacing.scroll.dormant_handle_opacity = 0.35;
    style.spacing.scroll.active_handle_opacity = 0.6;
    style.spacing.scroll.interact_handle_opacity = 0.8;
    style.text_styles = [
        (egui::TextStyle::Heading, semibold(H3)),
        (egui::TextStyle::Body, regular(BODY)),
        (egui::TextStyle::Monospace, regular(MENU)),
        (egui::TextStyle::Button, regular(MENU)),
        (egui::TextStyle::Small, regular(CAPTION)),
    ]
    .into();
}

fn visuals(dark: bool) -> egui::Visuals {
    let (
        bg,
        surface,
        surface_2,
        input,
        text,
        muted,
        border,
        primary,
        primary_hover,
        primary_soft,
        selection,
        selection_text,
        danger,
    ) = if dark {
        (
            DARK_BG,
            DARK_SURFACE,
            DARK_SURFACE_2,
            DARK_INPUT,
            DARK_TEXT,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 153),
            DARK_BORDER,
            DARK_PRIMARY,
            DARK_PRIMARY_HOVER,
            egui::Color32::from_rgba_unmultiplied(94, 161, 255, 51),
            egui::Color32::from_rgba_unmultiplied(94, 161, 255, 51),
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 204),
            DARK_DANGER,
        )
    } else {
        (
            BG,
            SURFACE,
            SURFACE_2,
            SURFACE_2,
            TEXT,
            TEXT_MUTED,
            BORDER,
            PRIMARY,
            PRIMARY_HOVER,
            PRIMARY_SOFT,
            PRIMARY_SOFT,
            TEXT,
            DANGER,
        )
    };

    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.override_text_color = Some(text);
    visuals.panel_fill = bg;
    visuals.window_fill = surface;
    visuals.extreme_bg_color = input;
    visuals.faint_bg_color = surface_2;
    visuals.table.hovered_row_fill = Some(surface_2);
    visuals.window_stroke = egui::Stroke::new(1.0, border);
    visuals.selection.bg_fill = selection;
    visuals.selection.stroke = egui::Stroke::new(1.0, selection_text);
    visuals.hyperlink_color = primary;
    visuals.error_fg_color = danger;

    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, muted);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);

    visuals.widgets.inactive.bg_fill = surface;
    visuals.widgets.inactive.weak_bg_fill = surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = surface_2;
    visuals.widgets.hovered.weak_bg_fill = surface_2;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, primary_hover);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.active.bg_fill = primary_soft;
    visuals.widgets.active.weak_bg_fill = primary_soft;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, primary);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.open.bg_fill = primary_soft;
    visuals.widgets.open.weak_bg_fill = primary_soft;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, primary);
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(8);

    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_styles_follow_role_sizes() {
        let mut style = egui::Style::default();
        configure_style(&mut style);
        let size = |text_style: egui::TextStyle| {
            style
                .text_styles
                .get(&text_style)
                .expect("text style")
                .size
        };
        assert_eq!(size(egui::TextStyle::Heading), H3);
        assert_eq!(size(egui::TextStyle::Body), BODY);
        assert_eq!(size(egui::TextStyle::Button), MENU);
        assert_eq!(size(egui::TextStyle::Small), CAPTION);
        assert_eq!(size(egui::TextStyle::Monospace), MENU);
        assert_eq!(H2, 22.0);
        assert_eq!(H1, 28.0);
    }

    #[test]
    fn font_sizes_use_role_constants_only() {
        let sources = [
            include_str!("app.rs"),
            include_str!("viewer.rs"),
            include_str!("update.rs"),
        ];
        let allowed = [
            "theme::MENU",
            "theme::BODY",
            "theme::CAPTION",
            "theme::H3",
            "theme::H2",
            "theme::H1",
        ];
        for source in sources {
            for needle in ["theme::regular(", "theme::semibold("] {
                let mut rest = source;
                while let Some(position) = rest.find(needle) {
                    let after = &rest[position + needle.len()..];
                    let Some(end) = after.find(')') else {
                        panic!("닫히지 않은 {needle} 호출");
                    };
                    let argument = after[..end].trim();
                    assert!(
                        allowed.contains(&argument),
                        "허용되지 않은 폰트 크기: {needle}{argument})"
                    );
                    rest = &after[end..];
                }
            }
        }
    }
}
