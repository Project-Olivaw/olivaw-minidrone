//! The log tab: the firmware's own text, which shares the serial line with the frames.

use eframe::egui::{self, RichText};

use super::theme;
use crate::app::BenchApp;

/// Draw the tab.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Firmware log").strong());
    ui.label(
        RichText::new(
            "Text the firmware prints between frames. A boot banner appears here when the board resets.",
        )
        .color(theme::DIM),
    );
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            if app.session.log.is_empty() {
                ui.label(RichText::new("nothing yet").color(theme::DIM));
            }
            for line in &app.session.log {
                let color = if line.contains("ERROR") {
                    theme::STOP
                } else if line.contains("WARN") {
                    theme::WARN
                } else {
                    theme::TEXT
                };
                ui.label(RichText::new(line).monospace().color(color).size(12.5));
            }
        });
}
