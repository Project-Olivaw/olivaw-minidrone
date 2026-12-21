// Parts of the XW_Z1 drone board that the shared kit does not have: a piece of the board itself with
// its tinned traces, the SOT-89 regulator and the MX1.25 motor socket. Sizes: hardware/params.toml
// and the datasheets it cites; where a part sits on the board is a drawing, not a measurement.
import * as k from "../kit/vendor/anatomy/kit/iso-kit.mjs";
import { builder } from "../kit/core/part.mjs";
import * as g from "../kit/core/geo.mjs";

/**
 * A piece of the drone's board, top at z = 0, `w` x `d` mm, 1.6 mm thick, blue solder mask (the real
 * colour is [measure]). traces: [[[x, y], ...], ...] in local mm, drawn as tinned copper `width` wide.
 * pads: [[x, y, w, d], ...] tinned lands. holes: [[x, y, r], ...] plated holes.
 */
export function boardPiece(P, opts = {}) {
  const { w = 60, d = 40, t = 1.6, traces = [], pads = [], holes = [], width = 0.8, mask = "pcb-blue" } = opts;
  const b = builder(P, opts, opts.name ?? "board");
  const { F } = b;
  const plan = { x: -w / 2, y: -d / 2, w, d, r: 1.2 };
  b.raw(`<path class="iso-halo" d="${k.extrude(g.ringIn(F, plan, 6), F.at[2] - t, 0.01, P).fill}"/>`);
  b.mat(mask, () => {
    b.box(plan, -t, t, { tone: "mid", name: "pcb", inner: k.lineSvg(g.seam(F, P, plan, -t / 2, 4), { tone: "faint" }) }, { steps: 4, bevel: 0.25 });
    b.line(g.planLine(F, P, k.insetPlan(plan, 1.4), 0.01, 4), { tone: "faint" });
  });
  b.mat("tin", () => {
    for (const route of traces) b.line(g.onTop(F, P, route, 0.02), { tone: "mid", width });
    for (const [x, y, pw, pd] of pads) b.box({ x: x - pw / 2, y: y - pd / 2, w: pw, d: pd, r: 0.1 }, 0, 0.04, { tone: "lo", crease: "none", name: "land" }, { steps: 1, record: false });
    for (const [x, y, r] of holes) {
      const ring = g.circleTop(F, P, x, y, r + 0.45, 0.02, 18);
      const bore = g.circleTop(F, P, x, y, r, 0.03, 14);
      b.raw(`<path class="iso-fill" style="fill:var(--anatomy-shade-1)" d="${ring}"/>`).line(ring, { tone: "lo" });
      b.raw(`<path class="iso-fill" style="fill:var(--anatomy-shade-0)" d="${bore}"/>`).line(bore, { tone: "mid" });
    }
  });
  return b.done();
}

/**
 * SOT-89-3 regulator (ME6118A33PG): 4.5 x 2.5 x 1.5 mm body, three leads at 1.5 mm pitch on one side
 * and the wide tab (pin 2, VIN) on the other. Anchors `gnd`, `vin`, `vout` on the leads.
 */
export function sot89(P, opts = {}) {
  const b = builder(P, opts, opts.name ?? "sot89");
  const leads = [[-1.5, "gnd"], [0, "vin"], [1.5, "vout"]];
  b.mat("tin", () => {
    b.box({ x: -0.9, y: 1.25, w: 1.8, d: 1.1, r: 0.05 }, 0.02, 0.4, { tone: "mid", name: "tab" }, { steps: 1, record: false });
    leads.forEach(([x]) => b.box({ x: x - 0.24, y: -2.35, w: 0.48, d: 1.1, r: 0.03 }, 0.02, 0.4, { tone: "mid", name: "lead" }, { steps: 1, record: false }));
  });
  b.mat("black", () => {
    b.box({ x: -2.25, y: -1.25, w: 4.5, d: 2.5, r: 0.1 }, 0.02, 1.5, { tone: "hi", name: "body" }, { steps: 2, bevel: 0.1 });
    b.line(g.rules(b.F, P, -1.4, -0.5, 1.52, [2.4, 1.6], 0.55), { tone: "lo", free: true });
  });
  leads.forEach(([x, key]) => b.anchor(key, [x, -2.35, 0.4]));
  return b.done();
}

/**
 * MX1.25 (Molex PicoBlade style) two-pin socket lying on the board, its mouth facing local +x:
 * 4.25 x 3.2 mm housing, 3.5 mm tall, contacts 1.25 mm apart. Anchors `pin:0`, `pin:1` in the mouth.
 */
export function mx125Socket(P, opts = {}) {
  const b = builder(P, opts, opts.name ?? "mx125");
  const { F } = b;
  const plan = { x: -3.2, y: -2.125, w: 3.2, d: 4.25, r: 0.15 };
  b.mat("ivory", () => {
    b.box(plan, 0, 3.5, { tone: "mid", name: "socket" }, { steps: 1, bevel: 0.12 });
    const mouth = [[0.01, -1.5, 0.7], [0.01, 1.5, 0.7], [0.01, 1.5, 2.6], [0.01, -1.5, 2.6]];
    b.raw(`<path class="iso-fill" style="fill:var(--anatomy-shade-0)" d="${g.path(F, P, mouth, true)}"/>`).line(g.path(F, P, mouth, true), { tone: "hi" });
  });
  b.mat("tin", () => [-1.5, 1.5].forEach((y) => b.box({ x: -3.0, y: y - 0.35, w: 0.9, d: 0.7, r: 0.02 }, -0.0, 0.25, { tone: "lo", name: "tab" }, { steps: 1, record: false })));
  [-0.625, 0.625].forEach((y, i) => b.anchor(`pin:${i}`, [0, y, 1.65]));
  return b.done();
}
