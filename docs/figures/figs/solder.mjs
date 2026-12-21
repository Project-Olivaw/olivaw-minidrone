// Fig 1: one end of an 0603 resistor soldered with lead-free wire. The other end was tacked first
// (the "tin one pad" method). The iron heats pad and part together; only when the joint passes the
// alloy's melting point does the solder flow and wet both, and lead-free wets more slowly than leaded.
import { builder } from "../kit/core/part.mjs";
import { capacitor, r0603, sot23 } from "../kit/parts/smd.mjs";
import { clamp, steps } from "../kit/core/time.mjs";
import { boardPiece } from "./board.mjs";

// The truth: Sn99.3Cu0.7 is the tin-copper eutectic, it melts at 227 C (the listing's 217 C is the
// figure for SAC305). Tip about 350 C for lead-free. Pads 0.8 x 0.9 mm (IPC 0603); wire 0.8 mm, the
// owner's spool. The heating constants only shape the drawing: [measure] nothing here was timed.
const MELT = 227;
const ROOM = 25;
const COUPLING = 0.85; // the joint settles at this share of the way from room to tip temperature
const HEAT_TAU = 0.9;
const COOL_TAU = 1.4;
const WET_S = 1.4; // seconds of flow for a full fillet at well above the melting point
const PAD = { x: 0.35, w: 0.8, d: 0.9 }; // the right land of kit r0603, local mm
const AXIS = (() => {
  const v = [-0.3, -0.32, 0.9];
  const n = Math.hypot(...v);
  return v.map((x) => x / n);
})();
const WIRE_DIR = (() => {
  const v = [0.55, -0.75, 0.38];
  const n = Math.hypot(...v);
  return v.map((x) => x / n);
})();

/** A soldering iron's conical tip and the start of its shaft, along `axis` from the point. */
function ironTip(P, opts = {}) {
  const { lit = false } = opts;
  const b = builder(P, opts, opts.name ?? "iron");
  const profile = [[0, 0.12, 1], [0.6, 0.3, 1], [3.6, 0.9, 1], [6, 1.15, 1], [6.3, 1.6, 1], [8.5, 1.6, 1]];
  b.mat("tin", () => b.turned([0, 0, 0], opts.axis, profile.slice(0, 4), { tone: "hi", lit, name: "tip" }));
  b.mat("black-alu", () => b.turned([0, 0, 0], opts.axis, profile.slice(3), { tone: "mid", name: "shaft" }));
  return b.done();
}

/** The solder fillet on the right land: a wedge from the land up the end cap, `f` 0..1 grown. */
function fillet(P, opts = {}) {
  const { f = 0, lit = false } = opts;
  const b = builder(P, opts, opts.name ?? "fillet");
  const h = 0.06 + 0.36 * f;
  const reach = 0.05 + 0.3 * f;
  // the bar's axis runs along local y, so the cross-section's x is -local x and its y is up
  b.mat("tin", () => b.bar([0.8, -PAD.d / 2 + 0.04, 0.04], [0, 1, 0], [[-0.8 + 0.01, 0], [-0.8 - reach, 0], [-0.8 + 0.01, h]], 0, PAD.d - 0.08, { tone: "hi", lit, name: "fillet" }));
  return b.done();
}

export default {
  id: "solder",
  fig: "Fig 1",
  title: "A lead-free joint on an 0603 part",
  hint: "drag to set the tip temperature",
  caption: "One end of a resistor, the other already tacked. The iron touches pad and part together; the joint " +
    "warms, and only past 227 C, the melting point of the Sn99.3Cu0.7 wire, does the solder flow onto both. " +
    "Lead-free needs the tip near 350 C and wets more slowly than leaded solder: flux the pads first, and give " +
    "the joint its second or two. Take the wire away first, then the iron, and keep still until it sets. " +
    "Drag the tip colder and the joint creeps up to the melting point, or never reaches it. The timings are a drawing.",
  keys: [{ mark: "lit", label: "molten solder" }, { mark: "mid", label: "0603 resistor on its two lands, 0.8 mm wire" }],
  width: 940,
  height: 600,
  still: 3.2,
  camera: { azimuth: 38, pad: 26 },
  model: {
    duration: 9,
    init: () => ({ tip: 350, temp: ROOM, f: 0, iron: 0, wire: 0 }),
    input: (t) => ({ tip: 350, iron: t > 0.6 && t < 5.6 ? 1 : 0, wire: steps([[0, 0], [1.2, 1], [4.8, 0]], t) }),
    step(s, u, dt) {
      const target = u.iron ? ROOM + COUPLING * (u.tip - ROOM) : ROOM;
      const temp = s.temp + (target - s.temp) * (dt / (u.iron ? HEAT_TAU : COOL_TAU));
      const flow = temp >= MELT && u.wire ? clamp((temp - MELT) / 50) / WET_S : 0;
      return { tip: u.tip, temp, f: Math.min(1, s.f + flow * dt), iron: u.iron, wire: u.wire };
    },
    readout: (s) => {
      const phase = s.temp < MELT ? (s.f > 0 ? "set" : "heating") : s.f >= 0.98 ? "wet: wire away, then iron" : "wetting";
      return `tip ${s.tip.toFixed(0)} C · joint ${s.temp.toFixed(0)} C · melts at ${MELT} C · ${phase}`;
    },
  },
  control: { key: "tip", min: 260, max: 400, step: 10, label: "tip", initial: 350, describe: (v) => `tip ${v} degrees C` },
  scene(sc, s) {
    sc.add("board", (P) => boardPiece(P, {
      at: [0, 0, 1.6], w: 10, d: 7.5,
      traces: [[[-1.0, 0], [-2.05, 0], [-2.05, 0.9]], [[1.0, 0], [3.6, 0], [3.6, -1.6]]],
      width: 0.3,
    }));
    sc.add("r1", (P) => r0603(P, { at: [0, 0, 1.6] }));
    sc.add("c1", (P) => r0603(P, { at: [3.6, -2.4, 1.6], rot: 90, mat: "ceramic" }));
    sc.add("q1", (P) => sot23(P, { at: [-3.0, 2.0, 1.6] }));
    const molten = s.temp >= MELT;
    sc.add("joint", (P) => fillet(P, { at: [0, 0, 1.6], f: s.f, lit: molten && s.f > 0 }), { live: true });
    const lift = (1 - s.iron) * 2.5;
    const point = [PAD.x + 0.62, 0.3, 1.6 + 0.17 + lift];
    sc.add("iron", (P) => ironTip(P, { at: point, axis: AXIS, lit: s.temp >= MELT }), { live: true });
    const back = (1 - s.wire) * 2.4;
    const end = [PAD.x + 0.85, -0.38 + back * WIRE_DIR[1], 1.64 + 0.42 + back * WIRE_DIR[2]].map((v, i) => (i === 0 ? v + back * WIRE_DIR[0] : v));
    const far = end.map((v, i) => v + WIRE_DIR[i] * 9);
    sc.cable("wire", [end, far], 0.4, { material: "tin", live: true, ends: [false, false], touch: ["fillet*", "board*", "r0603*", "iron*"] }); // held in the hand, its end on the joint
  },
  stills: [{ name: "fig-solder", t: 3.2 }],
  video: { from: 0, to: 9 },
  audit: { cover: ["joint"] },
};
