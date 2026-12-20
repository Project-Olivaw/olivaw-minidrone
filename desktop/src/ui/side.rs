//! The left panel: connection, the propellers-off gate, the motor test, calibrations, answers.

use eframe::egui::{self, Button, ComboBox, RichText, Slider};
use mini_bench::session::Link;
use mini_bench::wizard::EXPECTED;
use mini_proto::{AckCode, ParamId, State};

use super::theme;
use crate::app::BenchApp;

fn ack_text(code: AckCode) -> (&'static str, egui::Color32) {
    match code {
        AckCode::Ok => ("ok", theme::OK),
        AckCode::Calibrating => ("refused: still calibrating", theme::WARN),
        AckCode::ThrottleHigh => ("refused: throttle high", theme::WARN),
        AckCode::NotLevel => ("refused: not level", theme::WARN),
        AckCode::Moving => ("refused: it moved", theme::WARN),
        AckCode::ImuFault => ("refused: the IMU does not answer", theme::STOP),
        AckCode::BatteryLow => ("refused: battery low or absent", theme::WARN),
        AckCode::NoSetpoint => ("refused: no setpoint", theme::WARN),
        AckCode::Busy => ("refused: busy", theme::WARN),
        AckCode::BadValue => ("refused: value out of range", theme::WARN),
        AckCode::PropsNotConfirmed => ("refused: propellers not confirmed off", theme::WARN),
        AckCode::Armed => ("refused: the drone is armed", theme::STOP),
    }
}

fn connection(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Connection").strong());
    if app.transport.is_some() {
        if ui.button("Disconnect").clicked() {
            app.disconnect();
        }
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

fn gate(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Motor test").strong());
    let live = app.link() == Link::Live;
    let mut confirmed = app.session.props_off_confirmed();
    let label = RichText::new("The propellers are OFF the motors").color(if confirmed {
        theme::OK
    } else {
        theme::WARN
    });
    if ui
        .add_enabled(live, egui::Checkbox::new(&mut confirmed, label))
        .changed()
    {
        app.session.set_props_off(confirmed);
        if !confirmed {
            app.motors.refusal = None;
        }
    }
    ui.label(
        RichText::new("Look at the drone before ticking. The drone forgets this after 10 s of silence, on arming and on reboot.")
            .color(theme::DIM)
            .size(12.0),
    );
}

fn motors(app: &mut BenchApp, ui: &mut egui::Ui) {
    let cap = app.session.duty_cap_permille();
    let state = app.session.telemetry.map(|t| t.state);
    let ready = app.link() == Link::Live
        && app.session.props_off_confirmed()
        && !matches!(state, Some(State::Armed | State::Failsafe));
    let running = app.session.telemetry.map_or([0; 4], |t| t.duty_permille);
    for motor in 0..4u8 {
        let i = usize::from(motor);
        let (pos, spin) = EXPECTED[i];
        ui.horizontal(|ui| {
            let color = if running[i] > 0 { theme::WARN } else { theme::TEXT };
            ui.label(RichText::new(format!("M{}", motor + 1)).strong().color(color))
                .on_hover_text(format!("PWM{}: {}, {}", motor + 1, pos.text(), spin.text()));
            let mut pct = f32::from(app.motors.duty_permille[i]) / 10.0;
            ui.add(
                Slider::new(&mut pct, 0.0..=f32::from(cap) / 10.0)
                    .suffix(" %")
                    .fixed_decimals(0),
            );
            app.motors.duty_permille[i] = ((pct * 10.0).round() as u16).min(cap);
            if ui.add_enabled(ready, Button::new("Spin")).clicked() {
                let now = app.now_ms();
                let (duty, ms) = (app.motors.duty_permille[i], app.motors.duration_ms);
                app.motors.refusal = app
                    .session
                    .motor_test(now, motor, duty, ms)
                    .err()
                    .map(mini_bench::session::Refusal::text);
            }
        });
        ui.label(
            RichText::new(format!("     {}, {}", pos.text(), spin.text()))
                .color(theme::DIM)
                .size(12.0),
        );
    }
    ui.horizontal(|ui| {
        ui.label("for");
        let mut s = f32::from(app.motors.duration_ms) / 1000.0;
        let max = f32::from(app.session.duration_cap_ms()) / 1000.0;
        ui.add(Slider::new(&mut s, 0.2..=max).suffix(" s").fixed_decimals(1));
        app.motors.duration_ms = (s * 1000.0) as u16;
    });
    ui.label(
        RichText::new(format!(
            "One motor at a time, at most {} percent, at most {} s. The drone enforces all three.",
            cap / 10,
            app.session.duration_cap_ms() / 1000
        ))
        .color(theme::DIM)
        .size(12.0),
    );
    if let Some(why) = app.motors.refusal {
        ui.label(RichText::new(format!("Not sent: {why}.")).color(theme::WARN));
    }
}

fn calibration(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Calibration").strong());
    let idle = app.link() == Link::Live
        && matches!(
            app.session.telemetry.map(|t| t.state),
            Some(State::Disarmed | State::Calibrating)
        );
    ui.horizontal(|ui| {
        if ui
            .add_enabled(idle, Button::new("Gyro"))
            .on_hover_text("Keep the drone still for two seconds.")
            .clicked()
        {
            app.session.calibrate(1);
        }
        if ui
            .add_enabled(idle, Button::new("Level"))
            .on_hover_text("Lay the drone flat on a level table first.")
            .clicked()
        {
            app.session.calibrate(2);
        }
        if ui.add_enabled(idle, Button::new("Read values")).clicked() {
            app.session.refresh_params();
        }
    });
    let trim = [ParamId::AccelTrimX, ParamId::AccelTrimY, ParamId::AccelTrimZ]
        .map(|id| app.session.params[id as usize].map(|p| p.value));
    if let [Some(x), Some(y), Some(z)] = trim {
        ui.label(
            RichText::new(format!(
                "level trim {:+.0} {:+.0} {:+.0} mg",
                x * 1000.0,
                y * 1000.0,
                z * 1000.0
            ))
            .color(theme::DIM)
            .size(12.0),
        );
    }
}

fn answers(app: &BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Answers from the drone").strong());
    if app.session.acks.is_empty() {
        ui.label(RichText::new("none yet").color(theme::DIM));
    }
    for (what, code) in app.session.acks.iter().rev().take(5) {
        let (text, color) = ack_text(*code);
        ui.label(RichText::new(format!("{what}: {text}")).color(color).size(12.5));
    }
}

fn simulated(app: &BenchApp, ui: &mut egui::Ui) {
    let Some(bench) = app.bench.as_ref() else { return };
    let Ok(mut b) = bench.lock() else { return };
    ui.separator();
    ui.label(RichText::new("Simulated bench").strong());
    ui.label(
        RichText::new("What your hands would do to a real drone.")
            .color(theme::DIM)
            .size(12.0),
    );
    ui.add(
        Slider::new(&mut b.pitch_deg, -45.0..=45.0)
            .text("nose down")
            .suffix(" deg")
            .fixed_decimals(0),
    );
    ui.add(
        Slider::new(&mut b.roll_deg, -45.0..=45.0)
            .text("left side up")
            .suffix(" deg")
            .fixed_decimals(0),
    );
    ui.add(
        Slider::new(&mut b.yaw_rate_dps, -120.0..=120.0)
            .text("turning")
            .suffix(" deg/s")
            .fixed_decimals(0),
    );
    ui.horizontal(|ui| {
        ui.checkbox(&mut b.battery, "battery");
        ui.checkbox(&mut b.imu, "IMU");
        ui.checkbox(&mut b.imu_turned, "IMU turned")
            .on_hover_text("Build fault: the module soldered a quarter turn round.");
    });
    if ui.button("Flat and still").clicked() {
        (b.pitch_deg, b.roll_deg, b.yaw_rate_dps) = (0.0, 0.0, 0.0);
    }
}

/// Draw the panel.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    egui::Panel::left("side").exact_size(330.0).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(6.0);
            connection(app, ui);
            ui.separator();
            gate(app, ui);
            motors(app, ui);
            ui.separator();
            calibration(app, ui);
            ui.separator();
            answers(app, ui);
            simulated(app, ui);
        });
    });
}
