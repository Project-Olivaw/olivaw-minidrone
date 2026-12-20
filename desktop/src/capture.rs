//! Things only the screenshots need: a scripted demo of the simulated bench, and saving one
//! frame of the window as a PNG. Every picture in `screenshots/` comes from here: the app
//! photographs itself, connected to the simulated drone.

use std::sync::mpsc::channel;

use eframe::egui;

use crate::app::BenchApp;

impl BenchApp {
    /// `--demo`: what a person at the simulated bench might do in the first seconds, by script.
    /// Every action goes through the same calls as the buttons and sliders.
    pub(crate) fn demo(&mut self) {
        let (Some(stage), Some(bench)) = (self.demo, self.bench.clone()) else {
            return;
        };
        let now = self.now_ms();
        let due = [2600, 3200, 3600, 4300, 4700, 5300];
        if due.get(stage as usize).is_none_or(|t| now < *t) {
            return;
        }
        self.demo = Some(stage + 1);
        let Ok(mut b) = bench.lock() else { return };
        match stage {
            0 => {
                b.pitch_deg = 18.0;
                let o =
                    mini_bench::wizard::judge(mini_bench::wizard::Step::Identify, &self.session.snapshot());
                self.wizard.wizard.record(o);
            }
            1 => (b.pitch_deg, b.roll_deg) = (0.0, -12.0),
            2 => {
                b.roll_deg = 0.0;
                self.session.set_props_off(true);
            }
            3 => {
                self.motors.refusal = self
                    .session
                    .motor_test(now, 2, 150, 900)
                    .err()
                    .map(mini_bench::session::Refusal::text);
            }
            4 => {
                // STOP in the middle of the motor test, through the same call as the button
                b.yaw_rate_dps = 40.0;
                self.stop();
            }
            _ => b.yaw_rate_dps = 0.0,
        }
    }

    pub(crate) fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else {
            return;
        };
        if let Some(rx) = &self.screenshot_rx {
            if let Ok(result) = rx.try_recv() {
                match result {
                    Ok(()) => println!("screenshot saved to {}", path.display()),
                    Err(e) => eprintln!("screenshot failed: {e}"),
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        // wait until the simulated drone has calibrated and the plots have something to show
        if self.now_ms() < 6000 {
            return;
        }
        let (tx, rx) = channel();
        self.screenshot_rx = Some(rx);
        let repaint = ctx.clone();
        ctx.request_screenshot(move |image| {
            let _ = tx.send(save_png(&path, &image));
            repaint.request_repaint();
        });
    }
}

fn save_png(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.width() as u32,
        image.height() as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(image.as_raw()).map_err(|e| e.to_string())
}
