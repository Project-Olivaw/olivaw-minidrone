//! Colours and sizes, in one place.

use eframe::egui::{self, Color32};

/// Panel background.
pub const PANEL: Color32 = Color32::from_rgb(0x1a, 0x1d, 0x23);
/// Plot background.
pub const PLOT: Color32 = Color32::from_rgb(0x0e, 0x10, 0x13);
/// Grid lines and borders.
pub const LINE: Color32 = Color32::from_rgb(0x34, 0x39, 0x43);
/// Ordinary text.
pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe8, 0xec);
/// Secondary text.
pub const DIM: Color32 = Color32::from_rgb(0x9a, 0xa1, 0xad);
/// The STOP button and anything that means danger.
pub const STOP: Color32 = Color32::from_rgb(0xd9, 0x2d, 0x20);
/// Good.
pub const OK: Color32 = Color32::from_rgb(0x3f, 0xb9, 0x6b);
/// Attention.
pub const WARN: Color32 = Color32::from_rgb(0xe8, 0xa3, 0x17);
/// Plot series: x or roll, y or pitch, z or yaw, and a fourth for the motors.
pub const SERIES: [Color32; 4] = [
    Color32::from_rgb(0xf2, 0x6d, 0x5b),
    Color32::from_rgb(0x4f, 0xc3, 0x8a),
    Color32::from_rgb(0x5a, 0xa9, 0xf5),
    Color32::from_rgb(0xe3, 0xb3, 0x41),
];

/// Dark, a little larger than the default.
pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = PLOT;
    visuals.override_text_color = Some(TEXT);
    ctx.set_visuals(visuals);
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.slider_width = 150.0;
        for font in style.text_styles.values_mut() {
            font.size *= 1.08;
        }
    });
}
