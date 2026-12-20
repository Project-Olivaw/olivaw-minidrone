//! The connection block of the left panel: serial ports, UDP, the simulated drone, and where
//! this connection is being recorded.

use eframe::egui::{self, Button, ComboBox, RichText};

use super::theme;
use crate::app::BenchApp;

fn recording(app: &BenchApp, ui: &mut egui::Ui) {
    if let Some(r) = &app.recorder {
        ui.label(
            RichText::new(format!("Recording: {}", r.telemetry_path().display()))
                .color(theme::DIM)
                .size(12.0),
        )
        .on_hover_text(format!(
            "Every telemetry frame, as CSV. Commands, answers and the firmware log go to {}.",
            r.events_path().display()
        ));
    } else if let Some(e) = &app.record_error {
        ui.label(RichText::new(e).color(theme::WARN).size(12.0));
    } else {
        ui.label(
            RichText::new("Not recording (--no-log).")
                .color(theme::DIM)
                .size(12.0),
        );
    }
}

/// Draw the block.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Connection").strong());
    if app.transport.is_some() {
        if ui
            .button("Disconnect")
            .on_hover_text("Sends STOP first.")
            .clicked()
        {
            app.disconnect();
        }
        recording(app, ui);
        return;
    }
    ui.horizontal(|ui| {
        let chosen = app
            .chosen_port
            .clone()
            .unwrap_or_else(|| "no serial port".to_owned());
        ComboBox::from_id_salt("port")
            .width(190.0)
            .selected_text(chosen)
            .show_ui(ui, |ui| {
                for p in app.ports.clone() {
                    let label = format!("{}  {}", p.path, p.label);
                    ui.selectable_value(&mut app.chosen_port, Some(p.path), label);
                }
            });
        if ui.button("Refresh").clicked() {
            app.refresh_ports();
        }
    });
    ui.horizontal(|ui| {
        let port = app.chosen_port.clone();
        if ui.add_enabled(port.is_some(), Button::new("Connect")).clicked()
            && let Some(port) = port
        {
            app.connect_serial(&port);
        }
        if ui
            .button("Simulated drone")
            .on_hover_text("No hardware: the firmware's core runs in this app.")
            .clicked()
        {
            app.connect_simulated();
        }
    });
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut app.udp_address).desired_width(150.0))
            .on_hover_text(
                "The drone's address on its own Wi-Fi network (olivaw-mini-...). Join that network first.",
            );
        if ui
            .button("Connect over Wi-Fi")
            .on_hover_text("UDP. The same rules: propellers off.")
            .clicked()
        {
            app.connect_udp();
        }
    });
    if let Some(e) = app.connect_error.as_ref().or(app.session.closed.as_ref()) {
        ui.label(RichText::new(e).color(theme::STOP));
    }
    if app.ports.is_empty() {
        ui.label(
            RichText::new("No port: use a USB cable that carries data, and see docs/05 for the CH340.")
                .color(theme::DIM),
        );
    }
}
