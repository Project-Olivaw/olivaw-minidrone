// The XW_Z1 board seen whole: the X-shaped PCB on its four mount legs, the female headers the DevKit
// plugs into, and a spin arrow for a propeller. Sizes: hardware/params.toml [frame]; every one of them
// is [measure] there, so this is a drawing of the estimate, not of a measured board.
import * as k from "../kit/vendor/anatomy/kit/iso-kit.mjs";
import { builder } from "../kit/core/part.mjs";
import * as g from "../kit/core/geo.mjs";
import { propeller } from "../kit/parts/motors.mjs";

export const SQUARE = 84.4; // motor axis to motor axis along x and along y
export const CORE = 46;
export const ARM = 8;
export const PAD_R = 6;
export const LEG = 20; // table to the underside of the PCB
export const PCB_T = 1.6;
export const HALF = SQUARE / 2;
export const REACH = Math.hypot(HALF, HALF); // centre to a motor axis, along the diagonal

const rotate = ([x, y], deg) => {
  const a = (deg * Math.PI) / 180;
  return [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
};

/** The board's outline, counter-clockwise: a square core and four arms ending in round motor pads. */
function outline() {
  const c = CORE / 2;
  const w = ARM / 2;
  const root = c - w * Math.SQRT2; // where an arm's side leaves the core edge
  const along = REACH - Math.sqrt(PAD_R * PAD_R - w * w); // where an arm's side meets its pad
  const quarter = [[c, -root], [c, root]];
  const u = [Math.SQRT1_2, Math.SQRT1_2];
  const v = [-Math.SQRT1_2, Math.SQRT1_2];
  const side = (t) => [u[0] * along + v[0] * t, u[1] * along + v[1] * t];
  quarter.push(side(-w));
  const [mx, my] = [HALF, HALF];
  const [ax, ay] = side(-w);
  const [bx, by] = side(w);
  let a0 = Math.atan2(ay - my, ax - mx);
  let a1 = Math.atan2(by - my, bx - mx);
  if (a1 < a0) a1 += 2 * Math.PI;
  for (let i = 1; i < 18; i++) {
    const a = a0 + ((a1 - a0) * i) / 18;
    quarter.push([mx + PAD_R * Math.cos(a), my + PAD_R * Math.sin(a)]);
  }
  quarter.push(side(w), [root, c]);
  return [0, 90, 180, 270].flatMap((deg) => quarter.map((q) => rotate(q, deg)));
}

/**
 * The drone's PCB with its four mount legs; `at` is the centre of the PCB's top face, x forward, y
 * left. The legs stand on z = at - LEG - PCB_T. The audit sees the core, the arms and the legs as
 * convex pieces; the drawing is one slab.
 */
export function droneFrame(P, opts = {}) {
  const { mask = "pcb-blue", legMaterial = "black" } = opts;
  const b = builder(P, opts, opts.name ?? "frame");
  const { F } = b;
  const ring = outline();
  const legs = [45, 135, 225, 315].map((deg) => {
    const [x, y] = rotate([REACH, 0], deg);
    const plate = [[-0.8, -5], [0.8, -5], [0.8, 5], [-0.8, 5]].map(([px, py]) => rotate([px, py], deg)).map(([px, py]) => [x + px, y + py]);
    return [[x, y, -PCB_T - LEG / 2], () => b.prism(plate, -PCB_T - LEG, LEG, { tone: "mid", name: "leg" }, { bevel: 0.2 })];
  });
  b.raw(`<path class="iso-halo" d="${k.extrude(g.polyIn(F, ring), F.at[2] - PCB_T - LEG, 0.01, P, { convex: false }).fill}"/>`);
  b.mat(legMaterial, () => b.sorted(legs));
  b.mat(mask, () => {
    b.solid(g.prism(F, ring, -PCB_T, PCB_T, P, { convex: false }), { tone: "mid" });
    b.line(g.onTop(F, P, ring.map(([x, y]) => [x * 0.97, y * 0.97]), 0.01, true), { tone: "faint" });
  });
  const c = CORE / 2;
  const z = F.at[2] - PCB_T;
  b.shape("extruded", g.polyIn(F, [[-c, -c], [c, -c], [c, c], [-c, c]]), z, PCB_T, { name: `${b.name}.core` });
  for (const deg of [45, 135, 225, 315]) {
    const arm = [[c, -ARM / 2], [REACH, -ARM / 2], [REACH, ARM / 2], [c, ARM / 2]].map((q) => rotate(q, deg));
    b.shape("extruded", g.polyIn(F, arm), z, PCB_T, { name: `${b.name}.arm` });
    const [x, y] = rotate([REACH, 0], deg);
    const [wx, wy] = F.xy(x, y);
    b.shape("cylinder", wx, wy, PAD_R, z, PCB_T, { name: `${b.name}.pad` });
  }
  for (const [x, y] of ring) b.bound(F.p([x, y, 0]), F.p([x, y, -PCB_T - LEG]));
  return b.done();
}

/** A 15-way female 2.54 mm header lying along local x, `h` tall, its sockets on top. */
export function femaleHeader(P, opts = {}) {
  const { n = 15, h = 8.5 } = opts;
  const b = builder(P, opts, opts.name ?? "header");
  const L = n * 2.54;
  b.mat("black", () => {
    b.box({ x: -L / 2, y: -1.27, w: L, d: 2.54, r: 0.15 }, 0, h, { tone: "mid", name: "body" }, { steps: 1, bevel: 0.15 });
    b.dotsAt(Array.from({ length: n }, (_, i) => [-L / 2 + 1.27 + i * 2.54, 0, h + 0.01]), { size: 0.45, tone: "lo" });
  });
  return b.done();
}

/**
 * A propeller with an arrow round the outside of its disc showing which way it turns as the picture
 * shows it: `spin` +1 counter-clockwise, -1 clockwise. The kit's projection draws world x -> y
 * clockwise on screen, so a picture-counter-clockwise turn is a negative world angle; the blade
 * shape follows the kit's `cw`, which is clockwise on screen. The arrow sits at `face` degrees.
 */
export function spinningProp(P, opts = {}) {
  const { spin = 1, face = 0, d = 75, angle = 0, blur = 0, lit = false, material = "print-white" } = opts;
  const b = builder(P, opts, opts.name ?? "prop");
  b.add(propeller(P, { at: opts.at, rot: (opts.rot ?? 0) + angle, d, blur, lit, cw: spin < 0, material, name: `${b.name}-blades` }));
  const r = d / 2 + 3;
  const span = 70;
  const sense = -spin; // world angle sense of the turn
  const from = face - (sense * span) / 2;
  const pts = [];
  for (let i = 0; i <= 20; i++) {
    const a = ((from + (sense * span * i) / 20) * Math.PI) / 180;
    pts.push([r * Math.cos(a), r * Math.sin(a), 2.2]);
  }
  const end = pts[pts.length - 1];
  const a = ((face + (sense * span) / 2) * Math.PI) / 180;
  const tangent = [-Math.sin(a) * sense, Math.cos(a) * sense];
  const normal = [Math.cos(a), Math.sin(a)];
  const head = (s) => [end[0] - tangent[0] * 4 + normal[0] * 2.4 * s, end[1] - tangent[1] * 4 + normal[1] * 2.4 * s, 2.2];
  const style = { tone: "lit", free: true };
  b.line(g.path(b.F, P, pts), style);
  b.line(g.path(b.F, P, [head(1), end, head(-1)]), style);
  return b.done();
}
