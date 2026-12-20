//! The pin-check wizard: a fixed walk that proves, with the propellers off, that the board is
//! wired the way `hardware/params.toml` says. Some steps judge telemetry by themselves; the
//! motor steps need a person to say what they saw. Every step ends as pass, fail or skipped,
//! and the report (`report.rs`) says what to do about each failure.

use mini_proto::{FLAG_BATTERY_PRESENT, Info};

/// Where a motor sits, seen from above with the antenna end forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// M1 in our numbering: PWM1.
    FrontRight,
    /// M2: PWM2.
    RearRight,
    /// M3: PWM3.
    RearLeft,
    /// M4: PWM4.
    FrontLeft,
    /// Nothing turned.
    None,
}

impl Position {
    /// Every answer the window offers.
    pub const ALL: [Self; 5] = [
        Self::FrontRight,
        Self::RearRight,
        Self::RearLeft,
        Self::FrontLeft,
        Self::None,
    ];

    /// For the window and the report.
    pub fn text(self) -> &'static str {
        match self {
            Self::FrontRight => "front right",
            Self::RearRight => "rear right",
            Self::RearLeft => "rear left",
            Self::FrontLeft => "front left",
            Self::None => "nothing turned",
        }
    }
}

/// Which way a motor shaft turns, seen from above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spin {
    /// Counter-clockwise.
    Ccw,
    /// Clockwise.
    Cw,
    /// The person could not tell.
    Unknown,
}

impl Spin {
    /// Every answer the window offers.
    pub const ALL: [Self; 3] = [Self::Ccw, Self::Cw, Self::Unknown];

    /// For the window and the report.
    pub fn text(self) -> &'static str {
        match self {
            Self::Ccw => "counter-clockwise",
            Self::Cw => "clockwise",
            Self::Unknown => "could not tell",
        }
    }
}

/// What each motor output must drive: position and spin, M1 to M4 (`hardware/params.toml`).
pub const EXPECTED: [(Position, Spin); 4] = [
    (Position::FrontRight, Spin::Ccw),
    (Position::RearRight, Spin::Cw),
    (Position::RearLeft, Spin::Ccw),
    (Position::FrontLeft, Spin::Cw),
];

/// The steps, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The IMU answers with a known WHO_AM_I.
    Identify,
    /// The battery reading against a multimeter.
    Battery,
    /// Flat on the table: +1 g on z.
    Level,
    /// Nose down: x goes negative.
    NoseDown,
    /// Left side up: y goes positive.
    LeftUp,
    /// Turned counter-clockwise: the z rate is positive.
    TurnCcw,
    /// One motor output (0 = M1 ... 3 = M4).
    Motor(u8),
}

impl Step {
    /// The whole walk.
    pub const ALL: [Self; 10] = [
        Self::Identify,
        Self::Battery,
        Self::Level,
        Self::NoseDown,
        Self::LeftUp,
        Self::TurnCcw,
        Self::Motor(0),
        Self::Motor(1),
        Self::Motor(2),
        Self::Motor(3),
    ];

    /// Short name.
    pub fn title(self) -> String {
        match self {
            Self::Identify => "IMU answers".to_owned(),
            Self::Battery => "Battery reading".to_owned(),
            Self::Level => "Flat on the table".to_owned(),
            Self::NoseDown => "Nose down".to_owned(),
            Self::LeftUp => "Left side up".to_owned(),
            Self::TurnCcw => "Turn counter-clockwise".to_owned(),
            Self::Motor(i) => format!("Motor output M{} (PWM{})", i + 1, i + 1),
        }
    }

    /// What the person has to do.
    pub fn instruction(self) -> String {
        match self {
            Self::Identify => "Nothing to do: the drone is asked what its IMU answered.".to_owned(),
            Self::Battery => "Plug the battery in. Measure it with a multimeter at the battery connector (red probe on +), \
                              type the reading in millivolt, then press Check."
                .to_owned(),
            Self::Level => "Lay the drone flat on the table, antenna end away from you, and keep your hands off. Press Check.".to_owned(),
            Self::NoseDown => "Lift the tail (the battery connector end) so the nose points about 30 degrees down. Hold still. Press Check.".to_owned(),
            Self::LeftUp => "Lay it flat again, then lift its left side about 30 degrees. Hold still. Press Check.".to_owned(),
            Self::TurnCcw => "Lay it flat. Press Check, then within two seconds turn it a quarter turn counter-clockwise (seen from above) on the table.".to_owned(),
            Self::Motor(i) => {
                let (pos, spin) = EXPECTED[usize::from(i)];
                format!(
                    "PROPELLERS OFF. Hold the drone down. Press Spin: one motor turns gently for a second. \
                     Say which one turned and which way its shaft turns seen from above (a bit of tape on the shaft shows it). \
                     Expected: {}, {}.",
                    pos.text(),
                    spin.text()
                )
            }
        }
    }
}

/// How a step ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// As expected.
    Pass,
    /// Not as expected: see the detail.
    Fail,
    /// Not done.
    Skipped,
}

/// The outcome of one step.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// Which step.
    pub step: Step,
    /// Pass, fail or skipped.
    pub verdict: Verdict,
    /// What was measured or answered.
    pub measured: String,
    /// What it means and what to do, when it failed.
    pub advice: String,
}

/// What the window measured over the last second or two, for the steps that judge telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Snapshot {
    /// The information frame, if it arrived.
    pub info: Option<Info>,
    /// Mean specific force, thousandths of g, body frame.
    pub accel_mg: [f32; 3],
    /// The largest rate seen on each axis, with its sign, tenths of a degree per second.
    pub gyro_peak_ddps: [f32; 3],
    /// Battery as the drone reports it, millivolt.
    pub vbat_mv: u16,
    /// The telemetry flags.
    pub flags: u8,
}

const TILT_MG: f32 = 300.0; // about 17 degrees: clearly tilted
const CROSS_MG: f32 = 250.0;
const TURN_DDPS: f32 = 300.0; // 30 degrees per second

fn outcome(step: Step, pass: bool, measured: String, advice: &str) -> Outcome {
    Outcome {
        step,
        verdict: if pass { Verdict::Pass } else { Verdict::Fail },
        measured,
        advice: if pass { String::new() } else { advice.to_owned() },
    }
}

/// Judge a telemetry step.
pub fn judge(step: Step, s: &Snapshot) -> Outcome {
    let [x, y, z] = s.accel_mg;
    let accel = format!("accel {x:+.0} {y:+.0} {z:+.0} mg");
    match step {
        Step::Identify => {
            let who = s.info.map_or(0, |i| i.who_am_i);
            let known = mini_params::IMU_WHO_AM_I_ACCEPTED.contains(&who);
            outcome(
                step,
                known,
                format!("WHO_AM_I {who:#04x}"),
                "0x00 or 0xff: nothing drives MISO. Check the six joints of the module (VCC, GND, SCL, SDA, ADO, NCS), that the DevKit \
                 is seated the right way round, and the 3.3 V rail. Another value: a different chip; tell the firmware (params.toml, [imu]).",
            )
        }
        Step::Battery | Step::Motor(_) => Outcome {
            step,
            verdict: Verdict::Skipped,
            measured: "needs an answer".to_owned(),
            advice: String::new(),
        },
        Step::Level => outcome(
            step,
            (900.0..=1100.0).contains(&z) && x.abs() < 150.0 && y.abs() < 150.0,
            accel,
            "Flat must read about +1000 mg on z. About -1000: the module is upside down. Near zero on z with 1000 on x or y: \
             the module stands on edge. Otherwise the table is not level or the accelerometer needs the level calibration.",
        ),
        Step::NoseDown => outcome(
            step,
            x < -TILT_MG && y.abs() < CROSS_MG,
            accel,
            "Nose down must make x negative. x positive: the module is turned half a turn. y moved instead: it is turned a quarter \
             turn. Fix [imu] mount_rotation in hardware/params.toml to match the board, regenerate, and run this again.",
        ),
        Step::LeftUp => outcome(
            step,
            y > TILT_MG && x.abs() < CROSS_MG,
            accel,
            "Left side up must make y positive. y negative or x moving instead: the mounting rotation in hardware/params.toml \
             ([imu] mount_rotation) does not match how the module sits.",
        ),
        Step::TurnCcw => {
            let [gx, gy, gz] = s.gyro_peak_ddps;
            outcome(
                step,
                gz > TURN_DDPS && gx.abs() < gz && gy.abs() < gz,
                format!(
                    "peak rates {:+.0} {:+.0} {:+.0} deg/s",
                    gx / 10.0,
                    gy / 10.0,
                    gz / 10.0
                ),
                "Turning counter-clockwise must give a positive z rate. Negative: the module is upside down. \
                 Nothing: turn faster, within two seconds of pressing Check.",
            )
        }
    }
}

/// Judge the battery step from what the multimeter showed.
pub fn judge_battery(s: &Snapshot, multimeter_mv: u16) -> Outcome {
    let step = Step::Battery;
    if s.flags & FLAG_BATTERY_PRESENT == 0 || s.vbat_mv == 0 {
        return outcome(
            step,
            false,
            format!("multimeter {multimeter_mv} mV, drone reports no battery"),
            "The drone measures nothing on GPIO36. Check R10 (33k) and R11 (10k), C9, and that the battery is really plugged in.",
        );
    }
    let error = (f32::from(s.vbat_mv) - f32::from(multimeter_mv)) / f32::from(multimeter_mv.max(1));
    let measured = format!(
        "multimeter {multimeter_mv} mV, drone {} mV ({:+.1} percent)",
        s.vbat_mv,
        error * 100.0
    );
    if multimeter_mv > 4000 {
        // docs/derivations/06: above about 4.0 V the converter is at full scale
        return Outcome {
            step,
            verdict: Verdict::Skipped,
            measured,
            advice: "Above 4.0 V the ESP32's converter is at full scale and the reading clips: repeat this step with the cell \
                     between 3.5 and 3.9 V."
                .to_owned(),
        };
    }
    let gain = (1000.0 * f32::from(multimeter_mv) / f32::from(s.vbat_mv)).round();
    outcome(
        step,
        error.abs() <= 0.03,
        measured,
        &format!(
            "More than 3 percent off. One point gives a gain: set adc_gain_permille = {gain:.0} in hardware/params.toml ([power]). \
             Better: measure at two voltages and solve gain and offset (docs/derivations/06-battery-adc.md)."
        ),
    )
}

/// Judge a motor step from what the person saw.
pub fn judge_motor(motor: u8, seen: Position, spin: Spin) -> Outcome {
    let step = Step::Motor(motor);
    let (want_pos, want_spin) = EXPECTED[usize::from(motor.min(3))];
    let measured = format!("{}, {}", seen.text(), spin.text());
    if seen == Position::None {
        return outcome(
            step,
            false,
            measured,
            "Nothing turned. Is the battery plugged in (USB alone does not feed the motors)? Then check this channel: the motor plug, \
             the MOSFET's three joints, the 47 ohm gate resistor, the diode's direction. The channel's LED lights when its MOSFET conducts.",
        );
    }
    if seen != want_pos {
        return outcome(
            step,
            false,
            measured,
            &format!(
                "PWM{} must drive the {} motor. Either two motor plugs are swapped, or this board's pin map differs from the schematic: \
                 do not fly; note it and correct [pins] in hardware/params.toml.",
                motor + 1,
                want_pos.text()
            ),
        );
    }
    match spin {
        Spin::Unknown => Outcome {
            step,
            verdict: Verdict::Skipped,
            measured,
            advice:
                "Right motor; the direction still has to be seen. Put a bit of tape on the shaft and repeat."
                    .to_owned(),
        },
        s if s == want_spin => outcome(step, true, measured, ""),
        _ => outcome(
            step,
            false,
            measured,
            "Right motor, wrong direction. A brushed motor turns the other way when its two wires are swapped: this position has the \
             motor of the other wire colours, or its plug was crimped reversed. Clockwise positions take the red and blue motor, \
             counter-clockwise the black and white one.",
        ),
    }
}

/// The walk and its results.
#[derive(Debug, Clone, Default)]
pub struct Wizard {
    /// One entry per finished step, in the order they were finished.
    pub outcomes: Vec<Outcome>,
    current: usize,
}

impl Wizard {
    /// At the first step.
    pub fn new() -> Self {
        Self::default()
    }

    /// The step to do now, or `None` when the walk is over.
    pub fn current(&self) -> Option<Step> {
        Step::ALL.get(self.current).copied()
    }

    /// How far along, for the progress label: (done, total).
    pub fn progress(&self) -> (usize, usize) {
        (self.current.min(Step::ALL.len()), Step::ALL.len())
    }

    /// Record the outcome of the current step. A failure stays on the step so it can be
    /// repeated; `next` moves on regardless.
    pub fn record(&mut self, outcome: Outcome) {
        self.outcomes.retain(|o| o.step != outcome.step);
        let passed = outcome.verdict == Verdict::Pass;
        self.outcomes.push(outcome);
        if passed {
            self.next();
        }
    }

    /// Move to the next step. A step left without an outcome is recorded as skipped.
    pub fn next(&mut self) {
        if let Some(step) = self.current() {
            if !self.outcomes.iter().any(|o| o.step == step) {
                self.outcomes.push(Outcome {
                    step,
                    verdict: Verdict::Skipped,
                    measured: "not done".to_owned(),
                    advice: String::new(),
                });
            }
            self.current += 1;
        }
    }

    /// The outcome recorded for a step.
    pub fn outcome(&self, step: Step) -> Option<&Outcome> {
        self.outcomes.iter().find(|o| o.step == step)
    }

    /// True when every step passed: the only result that lets the bring-up go on.
    pub fn all_passed(&self) -> bool {
        Step::ALL
            .iter()
            .all(|s| self.outcome(*s).is_some_and(|o| o.verdict == Verdict::Pass))
    }

    /// True when the walk is over.
    pub fn finished(&self) -> bool {
        self.current >= Step::ALL.len()
    }
}
