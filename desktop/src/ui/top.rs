//! The top bar: what the drone is doing, and STOP.

use eframe::egui::{self, Align, Button, Layout, RichText, Vec2};
use mini_bench::session::Link;
use mini_bench::stop::StopStatus;
use mini_proto::{FLAG_BATTERY_LOW, FLAG_BATTERY_PRESENT, State};

use super::theme;
use crate::app::{BenchApp, Tab};

fn state_text(state: State) -> (&'static str, egui::Color32) {
    match state {
        State::Calibrating => ("CALIBRATING", theme::WARN),
        State::Disarmed => ("DISARMED", theme::OK),
        State::Armed => ("ARMED", theme::STOP),
        State::Failsafe => ("FAILSAFE", theme::STOP),
        State::MotorTest => ("MOTOR TEST", theme::WARN),
    }
}

/// Draw the bar.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    egui::Panel::top("top").exact_size(64.0).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(RichText::new("Olivaw Minidrone bench").size(19.0).strong());
                ui.label(
                    RichText::new("Propellers off. This app cannot arm the drone.")
                        .color(theme::DIM)
                        .size(12.5),
                );
            });
            ui.add_space(18.0);
            let link = app.link();
            let (text, color) = match (app.transport.as_ref(), link) {
                (None, _) => ("not connected".to_owned(), theme::DIM),
                (Some(t), Link::Live) => (t.describe(), theme::OK),
                (Some(t), Link::Waiting) => (format!("{}: waiting for the drone", t.describe()), theme::WARN),
                (Some(t), Link::Lost) => (
                    format!("{}: the drone stopped answering", t.describe()),
                    theme::STOP,
                ),
            };
            ui.label(RichText::new(text).color(color));
            if let (Link::Live, Some(t)) = (link, app.session.telemetry) {
                ui.separator();
                let (name, color) = state_text(t.state);
                ui.label(RichText::new(name).color(color).strong());
                ui.separator();
                if t.flags & FLAG_BATTERY_PRESENT == 0 {
                    ui.label(RichText::new("no battery (USB only)").color(theme::DIM));
                } else {
                    let color = if t.flags & FLAG_BATTERY_LOW == 0 {
                        theme::TEXT
                    } else {
                        theme::STOP
                    };
                    ui.label(
                        RichText::new(format!("{:.2} V", f32::from(t.vbat_mv) / 1000.0))
                            .color(color)
                            .strong(),
                    );
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                let stop = Button::new(
                    RichText::new("STOP")
                        .size(22.0)
                        .strong()
                        .color(egui::Color32::WHITE),
                )
                .fill(theme::STOP)
                .min_size(Vec2::new(150.0, 46.0));
                if ui
                    .add(stop)
                    .on_hover_text("Motors off, now. Also: the space bar. Repeated until the drone answers.")
                    .clicked()
                {
                    app.stop();
                }
                let (text, color) = match app.session.stop_status() {
                    StopStatus::Pending { since_ms } if app.transport.is_some() => (
                        format!(
                            "STOP not acknowledged, sending... {:.1} s",
                            app.now_ms().saturating_sub(since_ms) as f32 / 1000.0
                        ),
                        theme::STOP,
                    ),
                    StopStatus::Acknowledged { after_ms, .. } => {
                        (format!("stopped (answered in {after_ms} ms)"), theme::OK)
                    }
                    _ => ("space bar".to_owned(), theme::DIM),
                };
                ui.label(RichText::new(text).color(color).size(12.5));
                ui.add_space(16.0);
                for (tab, label) in [
                    (Tab::Log, "Log"),
                    (Tab::PinCheck, "Pin check"),
                    (Tab::Telemetry, "Telemetry"),
                ] {
                    ui.selectable_value(&mut app.tab, tab, label);
                }
            });
        });
    });
}
