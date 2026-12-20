//! The pin-check tab: one step at a time, then a report.

use eframe::egui::{self, Button, ComboBox, RichText};
use mini_bench::session::Link;
use mini_bench::wizard::{self, Position, Spin, Step, Verdict};

use super::theme;
use crate::app::BenchApp;

fn verdict(v: Verdict) -> (&'static str, egui::Color32) {
    match v {
        Verdict::Pass => ("pass", theme::OK),
        Verdict::Fail => ("FAIL", theme::STOP),
        Verdict::Skipped => ("skipped", theme::DIM),
    }
}

fn steps_list(app: &BenchApp, ui: &mut egui::Ui) {
    let current = app.wizard.wizard.current();
    for step in Step::ALL {
        ui.horizontal(|ui| {
            let (mark, color) = match app.wizard.wizard.outcome(step) {
                Some(o) => verdict(o.verdict),
                None if Some(step) == current => ("now", theme::WARN),
                None => ("", theme::DIM),
            };
            ui.add_sized(
                [62.0, 18.0],
                egui::Label::new(RichText::new(mark).color(color).strong()),
            );
            let title = RichText::new(step.title());
            ui.label(if Some(step) == current {
                title.strong()
            } else {
                title.color(theme::DIM)
            });
            if let Some(o) = app.wizard.wizard.outcome(step) {
                ui.label(RichText::new(&o.measured).color(theme::DIM).size(12.5));
            }
        });
    }
}

fn motor_step(app: &mut BenchApp, motor: u8, ui: &mut egui::Ui) {
    let blocked = app.session.motor_test_blocked(app.now_ms());
    let ready = blocked.is_none();
    let spun = app.session.spun[usize::from(motor.min(3))];
    if let Some(why) = blocked {
        ui.label(RichText::new(format!("Spin is off: {}.", why.text())).color(theme::WARN));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(ready, Button::new(format!("Spin M{} at 10 % for 1 s", motor + 1)))
            .clicked()
        {
            let now = app.now_ms();
            app.motors.refusal = app
                .session
                .motor_test(now, motor, 100, 1000)
                .err()
                .map(mini_bench::session::Refusal::text);
        }
        ComboBox::from_id_salt("seen")
            .width(150.0)
            .selected_text(app.wizard.seen.text())
            .show_ui(ui, |ui| {
                for p in Position::ALL {
                    ui.selectable_value(&mut app.wizard.seen, p, p.text());
                }
            });
        ComboBox::from_id_salt("spin")
            .width(170.0)
            .selected_text(app.wizard.spin.text())
            .show_ui(ui, |ui| {
                for s in Spin::ALL {
                    ui.selectable_value(&mut app.wizard.spin, s, s.text());
                }
            });
        if ui
            .add_enabled(spun, Button::new("Record"))
            .on_disabled_hover_text("Spin this output first: an answer without a spin proves nothing.")
            .clicked()
        {
            let o = wizard::judge_motor(motor, app.wizard.seen, app.wizard.spin);
            app.wizard.wizard.record(o);
            app.session.spun[usize::from(motor.min(3))] = false;
            (app.wizard.seen, app.wizard.spin) = (Position::None, Spin::Unknown);
        }
    });
}

fn current_step(app: &mut BenchApp, step: Step, ui: &mut egui::Ui) {
    let (done, total) = app.wizard.wizard.progress();
    ui.label(
        RichText::new(format!("Step {} of {total}: {}", done + 1, step.title()))
            .size(18.0)
            .strong(),
    );
    ui.label(step.instruction());
    ui.add_space(6.0);
    let live = app.link() == Link::Live;
    match step {
        Step::Motor(motor) => motor_step(app, motor, ui),
        Step::Battery => {
            ui.horizontal(|ui| {
                ui.label("Multimeter:");
                ui.add(
                    egui::TextEdit::singleline(&mut app.wizard.multimeter_mv)
                        .desired_width(80.0)
                        .hint_text("3870"),
                );
                ui.label("mV");
                let typed = app
                    .wizard
                    .multimeter_mv
                    .trim()
                    .parse::<u16>()
                    .ok()
                    .filter(|v| (2500..=4400).contains(v));
                if ui
                    .add_enabled(live && typed.is_some(), Button::new("Check"))
                    .clicked()
                    && let Some(mv) = typed
                {
                    let o = wizard::judge_battery(&app.session.snapshot(), mv);
                    app.wizard.wizard.record(o);
                }
            });
        }
        Step::TurnCcw => {
            let now = app.now_ms();
            match app.wizard.turn_check_at {
                Some(at) if now >= at => {
                    app.wizard.turn_check_at = None;
                    let o = wizard::judge(step, &app.session.snapshot());
                    app.wizard.wizard.record(o);
                }
                Some(at) => {
                    ui.label(
                        RichText::new(format!("Turn it now... {:.1} s", (at - now) as f32 / 1000.0))
                            .color(theme::WARN)
                            .strong(),
                    );
                }
                None => {
                    if ui.add_enabled(live, Button::new("Check")).clicked() {
                        app.wizard.turn_check_at = Some(now + 2000);
                    }
                }
            }
        }
        _ => {
            if ui.add_enabled(live, Button::new("Check")).clicked() {
                let o = wizard::judge(step, &app.session.snapshot());
                app.wizard.wizard.record(o);
            }
        }
    }
    if let Some(o) = app.wizard.wizard.outcome(step) {
        let (text, color) = verdict(o.verdict);
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("{text}: {}", o.measured))
                .color(color)
                .strong(),
        );
        if !o.advice.is_empty() {
            ui.label(RichText::new(&o.advice).color(theme::TEXT));
        }
    }
    ui.add_space(6.0);
    if ui
        .button("Skip this step")
        .on_hover_text("It is written down as skipped; the check then does not pass.")
        .clicked()
    {
        app.wizard.turn_check_at = None;
        app.wizard.wizard.next();
    }
}

/// Draw the tab.
pub fn show(app: &mut BenchApp, ui: &mut egui::Ui) {
    ui.label(RichText::new("Pin check").size(20.0).strong());
    ui.label(
        RichText::new(
            "Ten steps that prove the board is wired the way hardware/params.toml says: the IMU, its orientation, the battery reading, \
             and which motor each output drives. Propellers off for all of it.",
        )
        .color(theme::DIM),
    );
    ui.separator();
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        match app.wizard.wizard.current() {
            Some(step) => current_step(app, step, ui),
            None => {
                let passed = app.wizard.wizard.all_passed();
                let (text, color) = if passed {
                    ("Every step passed.", theme::OK)
                } else {
                    ("Not passed: do not go on to the tether rig.", theme::STOP)
                };
                ui.label(RichText::new(text).size(18.0).strong().color(color));
            }
        }
        ui.add_space(10.0);
        ui.separator();
        steps_list(app, ui);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Write the report").clicked() {
                app.save_report();
            }
            if ui.button("Start again").clicked() {
                app.wizard.wizard = mini_bench::wizard::Wizard::new();
                app.wizard.saved = None;
                app.session.spun = [false; 4];
            }
        });
        match &app.wizard.saved {
            Some(Ok(path)) => {
                ui.label(RichText::new(format!("Report written: {}", path.display())).color(theme::OK));
            }
            Some(Err(e)) => {
                ui.label(RichText::new(e).color(theme::STOP));
            }
            None => {}
        }
    });
}
