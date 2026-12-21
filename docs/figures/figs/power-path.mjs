// Fig 1: the board's power path, one motor channel on the bench. The 1S cell feeds the board
// through U2; C10 smooths it; U1 makes the 3.3 V the DevKit runs on; the cell also feeds the motor,
// and the MOSFET Q1 switches the motor's low side at the PWM duty the DevKit sets on its gate.
import { benchPlate } from "../kit/parts/bench.mjs";
import { esp32DevkitV1 } from "../kit/parts/esp32.mjs";
import { lipo } from "../kit/parts/power.mjs";
import { capacitor, r0603, sod123, sot23 } from "../kit/parts/smd.mjs";
import { coreless8520, propeller } from "../kit/parts/motors.mjs";
import { motorStand } from "../kit/parts/controls.mjs";
import { jstHeader, leadOf } from "../kit/parts/connectors.mjs";
import { clamp, steps } from "../kit/core/time.mjs";
import { boardPiece, mx125Socket, sot89 } from "./board.mjs";

// The truth (hardware/params.toml): a full cell is 4.2 V, the firmware refuses to arm under 3.5 V.
// U1 (ME6118A33PG) drops 80 mV at 100 mA [datasheet]; the DevKit draws about 100 mA [measure].
// PWM: the motor sees the cell for `duty` of each 50 us period (20 kHz), so its average is duty x cell.
const FULL_V = 4.2;
const LOW_V = 3.5;
const RAIL_V = 3.3;
const DROPOUT_V = 0.08;
const NO_LOAD_RPM = 46000; // 8520 at 3.7 V, from the motor listing (kit parts/SOURCES.md); only spins the drawing
const TAU = 0.12;
const RPM = 60 / (2 * Math.PI);

const BOARD = [0, 0, 1.6];
const on = (x, y, z = 0) => [BOARD[0] + x, BOARD[1] + y, BOARD[2] + z];
const MOTOR = [30, -52, 0];
// board-local positions (mm from the centre of the board piece)
const U2 = [-24, 13];
const C10 = [-17, 6];
const U1 = [-14, -6];
const Q1 = [20, -10];
const D1 = [26, -6];
const R1 = [12, -11];
const R2 = [16, -13];
const J = [30, -16];
const VIA = [[-23, 9.5, 0.45], [-23, -15, 0.45]];
const PADS = { pwm: [8, -11], v33: [-12.5, -12], gnd: [-4, -15] };

export default {
  id: "power-path",
  fig: "Fig 1",
  title: "From the cell to a motor",
  hint: "drag to set the duty",
  caption: "One motor channel of the board, on the bench. The 1S cell feeds the board through the battery socket U2. " +
    "The regulator U1 makes the 3.3 V the DevKit runs on, and stays at 3.3 V while the cell is above 3.38 V. The cell also " +
    "feeds the motor; the MOSFET Q1 connects the motor's other lead to ground for the duty the DevKit sets, 20 000 times a " +
    "second, so the motor sees the duty times the cell voltage. D1 carries the motor's current when Q1 turns off. " +
    "Where each part sits on the real board is not known: the silkscreen is the authority.",
  keys: [{ mark: "lit", label: "propeller: what the duty sets" }, { mark: "mid", label: "U2 socket, C10, U1 regulator, Q1 MOSFET, D1 diode" }],
  width: 940,
  height: 580,
  camera: { azimuth: 36, pad: 22, extra: [[-7.5, -52, 36], [67.5, -52, 36], [30, -89.5, 36], [30, -14.5, 36]] },
  model: {
    duration: 12,
    init: () => ({ duty: 0, cell: FULL_V, w: 0, a: 0 }),
    input: (t) => ({
      duty: steps([[0, 0], [0.8, 30], [3, 70], [5.2, 100], [7.4, 45], [10, 45], [11.2, 0]], t),
      cell: FULL_V - (FULL_V - 3.3) * clamp((t - 1) / 10),
    }),
    step(s, u, dt) {
      const target = (clamp(u.duty / 100) * (u.cell / 3.7) * NO_LOAD_RPM) / RPM;
      const w = s.w + (target - s.w) * (dt / TAU);
      return { duty: u.duty, cell: u.cell, w, a: (s.a + w * dt) % (2 * Math.PI) };
    },
    readout: (s) => {
      const rail = Math.min(RAIL_V, s.cell - DROPOUT_V);
      const motor = (clamp(s.duty / 100) * s.cell).toFixed(2);
      return `cell ${s.cell.toFixed(2)} V${s.cell < LOW_V ? " low" : ""} · motor ${motor} V · rail ${rail.toFixed(2)} V`;
    },
  },
  control: { key: "duty", min: 0, max: 100, step: 5, label: "duty", initial: 50, describe: (v) => `duty ${v} percent` },
  scene(sc, s) {
    sc.add("bench", (P) => benchPlate(P, { at: [-14, -2, 0], w: 128, d: 124 }));
    sc.add("board", (P) => boardPiece(P, {
      at: BOARD, w: 66, d: 38,
      traces: [
        [[U2[0] - 1, U2[1]], [U2[0] - 1, 0.5], [33.5, 0.5], [33.5, -11], [J[0] + 1.5, -11], [J[0] + 1.5, J[1] + 2.5]],
        [[C10[0] + 1.25, C10[1]], [C10[0] + 1.25, 0.5]],
        [[U1[0], U1[1] + 2.35], [U1[0], 0.5]],
        [[D1[0], D1[1] + 1.6], [D1[0], 0.5]],
        [[D1[0], D1[1] - 1.6], [D1[0], -11], [J[0] - 1.5, -11], [J[0] - 1.5, J[1] + 2.5]],
        [[Q1[0], Q1[1] + 1.05], [Q1[0], D1[1] - 1.6], [D1[0], D1[1] - 1.6]],
        [[R1[0] + 0.8, R1[1]], [Q1[0] - 0.95, R1[1]], [Q1[0] - 0.95, Q1[1] - 1.05]],
        [[PADS.pwm[0], PADS.pwm[1]], [R1[0] - 0.8, R1[1]]],
        [[R2[0], R2[1] + 0.8], [R2[0], R1[1]]],
        [[R2[0], R2[1] - 0.8], [R2[0], -15]],
        [[U2[0] + 1, U2[1]], [U2[0] + 1, VIA[0][1]], [C10[0] - 1.25, VIA[0][1]], [C10[0] - 1.25, C10[1]]],
        [[VIA[1][0], VIA[1][1]], [Q1[0] + 0.95, -15], [Q1[0] + 0.95, Q1[1] - 1.05]],
        [[U1[0] - 1.5, U1[1] - 2.35], [U1[0] - 1.5, -15]],
        [[U1[0] + 1.5, U1[1] - 2.35], [PADS.v33[0], PADS.v33[1]]],
      ],
      pads: Object.values(PADS).map(([x, y]) => [x, y, 1.4, 1.4]),
      holes: VIA,
    }));
    sc.add("u2", (P) => jstHeader(P, { at: on(...U2) }));
    sc.add("c10", (P) => capacitor(P, { at: on(...C10), d: 6.3, h: 5.4, legs: 0.3 }));
    sc.add("u1", (P) => sot89(P, { at: on(...U1) }));
    sc.add("q1", (P) => sot23(P, { at: on(...Q1) }));
    sc.add("d1", (P) => sod123(P, { at: on(...D1), rot: 90 }));
    sc.add("r1", (P) => r0603(P, { at: on(...R1) }));
    sc.add("r2", (P) => r0603(P, { at: on(...R2), rot: 90 }));
    sc.add("u3", (P) => mx125Socket(P, { at: on(...J), rot: -90 }));
    sc.add("devkit", (P) => esp32DevkitV1(P, { at: [-54, 4, 10.1], rot: -90, uart: "ch340" }));
    sc.add("cell", (P) => lipo(P, { cells: 1, l: 40, w: 25, t: 9, at: [on(...U2)[0] - 3, 42, 0], rot: 90 }));
    sc.add("stand", (P) => motorStand(P, { at: MOTOR, top: 12 }));
    sc.add("motor", (P) => coreless8520(P, { at: [MOTOR[0], MOTOR[1], 12], prop: 0, rot: -90 }));
    const rpm = s.w * RPM;
    sc.add("prop", (P) => propeller(P, { at: [MOTOR[0], MOTOR[1], 35.2], rot: (s.a * 180) / Math.PI, d: 75, blur: clamp(rpm / 3000), lit: true }), { live: true });
    const UP = [0, 0, 1];
    const wire = (name, a, na, b, nb, material, { r = 0.45, lift = 5, out = 4, rise = true, fillet = 10 } = {}) =>
      sc.cable(name, leadOf(a, na, b, nb, { lift, out, rise }), r, { material, fillet });
    wire("bat+", sc.anchor("cell", "lead+"), [0, -1, 0], sc.anchor("u2", "pin:0"), UP, "wire-red", { r: 0.55, lift: 4, out: [3, 2] });
    wire("bat-", sc.anchor("cell", "lead-"), [0, -1, 0], sc.anchor("u2", "pin:1"), UP, "wire-black", { r: 0.55, lift: 4, out: [3, 2] });
    wire("mot+", sc.anchor("motor", "+"), [0, 1, 0], sc.anchor("u3", "pin:1"), [0, -1, 0], "wire-red", { lift: 2, out: [4, 4], rise: false });
    wire("mot-", sc.anchor("motor", "-"), [0, 1, 0], sc.anchor("u3", "pin:0"), [0, -1, 0], "wire-blue", { lift: 2, out: [4, 4], rise: false });
    const pad = (x, y) => on(x, y, 0.04);
    wire("pwm", sc.anchor("devkit", "pin:D15"), UP, pad(...PADS.pwm), UP, "wire-yellow", { lift: 8, out: [6, 3], fillet: 20 });
    wire("3v3", sc.anchor("devkit", "pin:3V3"), UP, pad(...PADS.v33), UP, "wire-orange", { lift: 12, out: [6, 3], fillet: 26 });
    wire("gnd", sc.anchor("devkit", "pin:GND2"), UP, pad(...PADS.gnd), UP, "wire-black", { lift: 10, out: [6, 3], fillet: 20 });
  },
  stills: [{ name: "fig-power-path", t: 4.4 }],
  video: { from: 0, to: 12 },
  audit: { cover: ["prop"] },
};
