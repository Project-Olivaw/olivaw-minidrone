//! The telemetry tab: six small plots and the numbers behind them.

use eframe::egui::{self, RichText, Vec2};
use mini_proto::{
    FLAG_BATTERY_LOW, FLAG_BATTERY_PRESENT, FLAG_GYRO_CALIBRATED, FLAG_IMU_OK, FLAG_LEVEL_CALIBRATED,
    FLAG_PROPS_OFF, Reason, Telemetry,
};

use super::plot::{self, Series};
use super::theme;
use crate::app::BenchApp;

fn reason(r: Reason) -> &'static str {
    match r {
        Reason::Boot => "not armed since boot",
        Reason::Command => "stopped by command",
        Reason::LinkLoss => "link lost",
        Reason::Tilt => "tilt limit",
        Reason::ImuFault => "IMU fault",
        Reason::Battery => "battery critical",
    }
}

fn flag(ui: &mut egui::Ui, on: bool, yes: &str, no: &str, bad_when_off: bool) {
    let (text, color) = match (on, bad_when_off) {
        (true, _) => (yes, theme::OK),
        (false, true) => (no, theme::STOP),
        (false, false) => (no, theme::DIM),
    };
    ui.label(RichText::new(text).color(color));
}

fn numbers(app: &BenchApp, t: &Telemetry, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        flag(ui, t.flags & FLAG_IMU_OK != 0, "IMU answers", "IMU SILENT", true);
        ui.separator();
        flag(
            ui,
            t.flags & FLAG_GYRO_CALIBRATED != 0,
            "gyro calibrated",
            "gyro not calibrated",
            false,
        );
        ui.separator();
        flag(
            ui,
            t.flags & FLAG_LEVEL_CALIBRATED != 0,
            "level calibrated",
            "level not calibrated",
            false,
        );
        ui.separator();
        flag(
            ui,
            t.flags & FLAG_PROPS_OFF != 0,
            "propellers confirmed off",
            "propellers not confirmed off",
            false,
        );
        ui.separator();
        if t.flags & FLAG_BATTERY_PRESENT == 0 {
            ui.label(RichText::new("no battery").color(theme::DIM));
        } else {
            flag(
                ui,
                t.flags & FLAG_BATTERY_LOW == 0,
                "battery ok",
                "BATTERY LOW",
                true,
            );
        }
        ui.separator();
        ui.label(RichText::new(reason(t.reason)).color(theme::DIM));
    });
    ui.horizontal_wrapped(|ui| {
        let who = app
            .session
            .info
            .map_or_else(|| "?".to_owned(), |i| format!("{:#04x}", i.who_am_i));
        let mono = |s: String| RichText::new(s).monospace().color(theme::DIM).size(12.5);
        ui.label(mono(format!("WHO_AM_I {who}")));
        ui.label(mono(format!(
            "raw accel {:>6} {:>6} {:>6}",
            t.raw_accel[0], t.raw_accel[1], t.raw_accel[2]
        )));
        ui.label(mono(format!(
            "raw gyro {:>6} {:>6} {:>6}",
            t.raw_gyro[0], t.raw_gyro[1], t.raw_gyro[2]
        )));
        let nominal = app
            .session
            .info
            .map_or_else(|| "?".to_owned(), |i| i.loop_hz.to_string());
        let worst = if t.period_us == 0 {
            "?".to_owned()
        } else {
            (1_000_000 / u32::from(t.period_us)).to_string()
        };
        let measured = app
            .session
            .status
            .loop_hz()
            .map_or_else(|| "?".to_owned(), |hz| format!("{hz:.0}"));
        ui.label(mono(format!(
            "loop {measured} Hz measured, {nominal} nominal, {worst} worst (tick {} us, longest period {} us)",
            t.loop_us, t.period_us
        )));
        ui.label(mono(format!("{} frames", app.session.frames)));
    });
}

fn xyz<'a>(traces: &'a [mini_bench::history::Trace; 3], labels: [&'a str; 3]) -> [Series<'a>; 3] {
    [0, 1, 2].map(|i| Series {
        label: labels[i],
        trace: &traces[i],
        color: theme::SERIES[i],
    })
}

/// Draw the tab.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    let Some(t) = app.session.telemetry else {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("No telemetry yet").size(20.0));
            ui.label(
                RichText::new(
                    "Connect to the DevKit's serial port on the left, or start the simulated drone.",
                )
                .color(theme::DIM),
            );
        });
        return;
    };
    numbers(app, &t, ui);
    ui.add_space(4.0);
    let tr = &app.session.traces;
    let gap = ui.spacing().item_spacing;
    let size = Vec2::new(
        (ui.available_width() - gap.x) / 2.0,
        ((ui.available_height() - 2.0 * gap.y) / 3.0).max(120.0),
    );
    ui.horizontal(|ui| {
        plot::show(
            ui,
            "Attitude",
            "deg",
            1,
            &xyz(&tr.rpy_deg, ["roll", "pitch", "yaw"]),
            10.0,
            size,
        );
        plot::show(
            ui,
            "Rates",
            "deg/s",
            1,
            &xyz(&tr.gyro_dps, ["x", "y", "z"]),
            20.0,
            size,
        );
    });
    ui.horizontal(|ui| {
        plot::show(
            ui,
            "Acceleration (body)",
            "g",
            2,
            &xyz(&tr.accel_g, ["x", "y", "z"]),
            0.5,
            size,
        );
        let motors: [Series<'_>; 4] = [0, 1, 2, 3].map(|i| Series {
            label: ["M1", "M2", "M3", "M4"][i],
            trace: &tr.duty_pct[i],
            color: theme::SERIES[i],
        });
        plot::show(ui, "Motor duty", "%", 0, &motors, 10.0, size);
    });
    ui.horizontal(|ui| {
        let battery = [Series {
            label: "battery",
            trace: &tr.vbat_v,
            color: theme::SERIES[3],
        }];
        plot::show(ui, "Battery", "V", 2, &battery, 0.5, size);
        let timing = [Series {
            label: "tick",
            trace: &tr.loop_us,
            color: theme::SERIES[2],
        }];
        plot::show(ui, "Control tick", "us", 0, &timing, 200.0, size);
    });
}
