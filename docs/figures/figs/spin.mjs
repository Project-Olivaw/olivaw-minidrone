// Fig 2: which way each propeller turns, and how the drone uses that to turn. Two motors turn
// clockwise and two counter-clockwise, so their reaction torques cancel; to yaw, the firmware speeds
// up one pair and slows the other by the same amount, and the body turns against the faster pair.
import { benchPlate } from "../kit/parts/bench.mjs";
import { esp32DevkitV1 } from "../kit/parts/esp32.mjs";
import { coreless8520 } from "../kit/parts/motors.mjs";
import { clamp, steps } from "../kit/core/time.mjs";
import { mx125Socket } from "./board.mjs";
import { droneFrame, femaleHeader, spinningProp, LEG, PCB_T, REACH } from "./frame.mjs";

// The truth (hardware/params.toml [[motor]]): seen from above, spin +1 is counter-clockwise; x forward,
// y left. The kit's projection is mirrored (world x -> y reads clockwise on screen), so the picture puts
// the drone's left at world -y: `deg` is the world bearing of each arm, nose (the DevKit's antenna) at +x.
// Wire colours and propeller letters are the vendor's; the propeller colours are [measure].
const MOTORS = [
  { id: "m1", deg: 45, spin: 1, wires: ["wire-black", "wire-white"], prop: "B" }, //  front right
  { id: "m2", deg: 135, spin: -1, wires: ["wire-red", "wire-blue"], prop: "A" }, //  rear right
  { id: "m3", deg: -135, spin: 1, wires: ["wire-black", "wire-white"], prop: "B" }, // rear left
  { id: "m4", deg: -45, spin: -1, wires: ["wire-red", "wire-blue"], prop: "A" }, //   front left
];
const PROP_MATERIAL = { A: "print-black", B: "print-red" };
const TOP = LEG + PCB_T; // the PCB's top face above the bench
const HOVER = 45; // duty, percent: a round number for the drawing, not the firmware's hover duty
const SHARE = 0.35; // how much of the hover duty a full yaw command moves between the pairs
const RPM_AT_FULL = 46000 * 0.6; // loaded propeller, only spins the drawing
const TAU = 0.15;
const RPM = 60 / (2 * Math.PI);
const polar = (r, deg, z) => [r * Math.cos((deg * Math.PI) / 180), r * Math.sin((deg * Math.PI) / 180), z];

const dutyOf = (spin, yaw) => HOVER * (1 - spin * SHARE * clamp(yaw / 100, -1, 1));

export default {
  id: "spin",
  fig: "Fig 2",
  title: "Which way each propeller turns",
  hint: "drag to yaw",
  caption: "Seen from above, front right and rear left turn counter-clockwise; front left and rear right turn " +
    "clockwise. The motors with red and blue wires take the A propellers, those with black and white wires the B " +
    "propellers. Each propeller pushes the body the other way round, so the two pairs cancel. To turn the nose " +
    "left, the firmware speeds up the clockwise pair and slows the other by the same amount: the total thrust stays " +
    "the same and the body turns. The propeller colours are a drawing; check the letters moulded on the real ones.",
  keys: [{ mark: "lit", label: "which way each propeller turns" }, { mark: "mid", label: "A propellers dark, B propellers red" }],
  width: 940,
  height: 620,
  camera: { azimuth: 30, pad: 18 },
  model: {
    duration: 12,
    init: () => ({ yaw: 0, w: [0, 0, 0, 0], a: [0, 0.8, 1.6, 2.4] }),
    input: (t) => ({ yaw: steps([[0, 0], [1.5, 60], [5, 0], [6.5, -60], [10, 0]], t), on: t > 0.3 ? 1 : 0 }),
    step(s, u, dt) {
      const w = MOTORS.map((m, i) => {
        const target = ((u.on * dutyOf(m.spin, u.yaw)) / 100) * RPM_AT_FULL / RPM;
        return s.w[i] + (target - s.w[i]) * (dt / TAU);
      });
      const a = MOTORS.map((m, i) => (s.a[i] - m.spin * w[i] * dt) % (2 * Math.PI)); // mirrored, see MOTORS
      return { yaw: u.yaw, w, a };
    },
    readout: (s) => {
      const cw = dutyOf(-1, s.yaw);
      const ccw = dutyOf(1, s.yaw);
      const turn = Math.abs(s.yaw) < 5 ? "nose holds" : s.yaw > 0 ? "nose turns left" : "nose turns right";
      return `clockwise pair ${cw.toFixed(0)} % · counter-clockwise pair ${ccw.toFixed(0)} % · ${turn}`;
    },
  },
  control: { key: "yaw", min: -100, max: 100, step: 10, label: "yaw", initial: 40, describe: (v) => `yaw ${v} percent, positive turns the nose left` },
  scene(sc, s) {
    sc.add("bench", (P) => benchPlate(P, { w: 150, d: 150 }));
    sc.add("frame", (P) => droneFrame(P, { at: [0, 0, TOP] }));
    for (const y of [-11.43, 11.43]) sc.add(`hdr${y > 0 ? "l" : "r"}`, (P) => femaleHeader(P, { at: [-1.38, y, TOP] }));
    sc.add("devkit", (P) => esp32DevkitV1(P, { at: [0, 0, TOP + 8.5 + 1.6], rot: 180, uart: "ch340", headers: false }));
    MOTORS.forEach((m, i) => {
      sc.add(m.id, (P) => coreless8520(P, { at: polar(REACH, m.deg, TOP), rot: m.deg, prop: 0 }));
      sc.add(`j${i + 1}`, (P) => mx125Socket(P, { at: polar(48, m.deg, TOP), rot: m.deg }));
      sc.cable(`${m.id}+`, [sc.anchor(m.id, "+"), sc.anchor(`j${i + 1}`, "pin:1")], 0.35, { material: m.wires[0] });
      sc.cable(`${m.id}-`, [sc.anchor(m.id, "-"), sc.anchor(`j${i + 1}`, "pin:0")], 0.35, { material: m.wires[1] });
      const rpm = s.w[i] * RPM;
      const faster = Math.abs(s.yaw) >= 5 && Math.sign(s.yaw) === -m.spin;
      sc.add(`${m.id}-prop`, (P) => spinningProp(P, {
        at: polar(REACH, m.deg, TOP + 23.2), angle: (s.a[i] * 180) / Math.PI + m.deg + 60, spin: m.spin, face: m.deg,
        blur: 0.7 * clamp(rpm / 9000), lit: faster, material: PROP_MATERIAL[m.prop],
      }), { live: true });
    });
  },
  stills: [{ name: "fig-spin", t: 3.6 }],
  video: { from: 0, to: 12 },
  audit: { cover: ["m1-prop", "m2-prop", "m3-prop", "m4-prop"] },
};
