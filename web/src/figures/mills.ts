/**
 * Three mills and what runs in their yards: a sawmill fed by a chain deck, a chip-n-saw mill under a log crane, and a
 * pulp mill with a debarking drum and a chip stacker.
 *
 * Everything that turns is tied to what drives it. A chain moves one link for each tooth of its sprocket, the drum's
 * girth gear and pinion keep their teeth in step, its tires roll on their trunnions without slipping, chips leave the
 * belt at the belt's own speed and fall, and the crane's load hangs and swings on its ropes.
 *
 * In a mill's own frame x is to the right seen from the gate, z back toward the gate, and the ground is at 0.
 */
import { Matrix4, Vector3 } from "three";
import { arc, band, bar, BLACK, box, CHROME, circle, gear, GROUND, paint, Piece, place, plate, ring, STEEL, turned, type Cutter, type Finish, type Point } from "../machines/parts";
import { Kit, V } from "./kit";
import { rng } from "./lib";

const TAU = Math.PI * 2;
const G = 9.81;

/** One moving shape: how to build it, how many there are, and where copy `i` is once the mill has run for `t` seconds. */
export interface Mover {
  build(k: Kit): void;
  count: number;
  pose(i: number, t: number, m: Matrix4): void;
}
export interface Works {
  movers: Mover[];
  /** Moves on whatever has a memory. */
  tick?(dt: number): void;
}
/** `pause` lets the page draw between the parts of a mill: each took about 200 ms in one go at phone size with the
 *  processor slowed four times. */
export type Mill = (k: Kit, y0: number, cut: Cutter | null, pause: () => Promise<void>) => Promise<Works>;

const YELLOW = paint("#d99a12");
const GREY = paint("#6f7775");
const DARK = paint("#2d3336");
const RED = paint("#9c2a1c");

/* ---------- Buildings ---------- */
interface Shed {
  wall: string;
  roof: string;
  rise: number;
  /** Openings and windows in the front wall: middle, width, height, and the sill of a window. */
  doors?: [x: number, w: number, h: number][];
  windows?: [x: number, w: number, y: number, h: number][];
}
/** A steel building on a concrete kerb, with gutters, trims, a ridge vent and doors you can see into. */
function shed(k: Kit, x: number, z: number, w: number, h: number, d: number, o: Shed) {
  const front = z + d / 2;
  k.box(x, 0, z, w + 0.24, 0.8, d + 0.24, "#8f8b80", { rough: 0.95 });
  k.box(x, 0.8, z, w, h - 0.8, d, o.wall, { pattern: 1, rough: 0.5 });
  k.gable(x, h, z, w, o.rise, d, o.roof, o.wall, { rough: 0.4 });
  for (const s of [-1, 1]) {
    for (const t of [-1, 1]) k.box(x + (s * w) / 2, 0.8, z + (t * d) / 2, 0.34, h - 0.8, 0.34, o.roof);
    // Gutter and downpipes.
    const e = z + s * (d / 2 + 0.78);
    k.tube(V(x - w / 2 - 0.6, h - 0.3, e), V(x + w / 2 + 0.6, h - 0.3, e), 0.13, "#d8d4c8", { seg: 6, rough: 0.5 });
    const n = Math.max(1, Math.round(w / 13));
    for (let i = 0; i <= n; i++) {
      const u = x - w / 2 + 0.4 + ((w - 0.8) * i) / n;
      k.tube(V(u, h - 0.35, e), V(u, h - 0.9, z + s * (d / 2 + 0.14)), 0.075, "#d8d4c8", { seg: 5 });
      k.tube(V(u, h - 0.9, z + s * (d / 2 + 0.14)), V(u, 0.2, z + s * (d / 2 + 0.14)), 0.075, "#d8d4c8", { seg: 5 });
    }
  }
  // Ridge vent with its cap, and translucent strips let into the front slope.
  k.box(x, h + o.rise - 0.12, z, w * 0.72, 0.42, 0.9, "#4c5250", { pattern: 11 });
  k.box(x, h + o.rise + 0.3, z, w * 0.74, 0.08, 1.3, o.roof, { rough: 0.4 });
  const slope = Math.atan2(o.rise, d / 2);
  for (let i = 0, n = Math.floor(w / 7); i < n; i++) {
    const m = new Matrix4().makeRotationX(slope).setPosition(x - w / 2 + (w * (i + 0.5)) / n, h + o.rise * 0.5 + 0.05, z + d * 0.25);
    const keep = k.base.clone();
    k.base.multiply(m);
    k.box(0, 0, 0, 1.05, 0.05, (d / 2 / Math.cos(slope)) * 0.7, "#c8cfc6", { rough: 0.3 });
    k.base = keep;
  }
  for (const [u, dw, dh] of o.doors ?? []) {
    const at = x + u;
    k.box(at, 0.05, front + 0.03, dw, dh, 0.14, "#ffb765", { pattern: 10, glow: 0.4 });
    for (const s of [-1, 1]) {
      k.box(at + s * (dw / 2 + 0.14), 0, front + 0.1, 0.28, dh + 0.2, 0.34, "#3b4042");
      k.tube(V(at + s * (dw / 2 + 0.5), 0, front + 0.9), V(at + s * (dw / 2 + 0.5), 1.15, front + 0.9), 0.11, "#e0b01e", { seg: 8 });
    }
    // The rolled-up curtain in its box, and a lamp over it.
    k.box(at, dh + 0.05, front + 0.24, dw + 0.8, 0.62, 0.6, "#b9beba", { pattern: 11 });
    k.box(at, dh + 1.05, front + 0.4, 0.6, 0.14, 0.5, "#ffe0a8", { glow: 0.8 });
    k.box(at, 0.02, front + 2.2, dw + 1.6, 0.06, 4.2, "#a8a394", { rough: 0.95 });
  }
  for (const [u, ww, y, wh] of o.windows ?? []) {
    k.box(x + u, y, front + 0.02, ww, wh, 0.12, "#d8c9a4", { pattern: 2, glow: 0.6, rough: 0.2 });
    k.box(x + u, y - 0.12, front + 0.1, ww + 0.2, 0.12, 0.26, "#d8d4c8");
  }
}
/** Two rails and rungs, with hoops from head height up. */
function ladder(k: Kit, x: number, z: number, y0: number, y1: number, turn = 0, colour = "#c9a22a") {
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const at = (u: number, y: number, out: number) => V(x + u * c + out * s, y, z - u * s + out * c);
  for (const u of [-0.25, 0.25]) k.tube(at(u, y0, 0), at(u, y1 + 1, 0), 0.035, colour, { seg: 4 });
  for (let y = y0 + 0.3; y < y1; y += 0.6) k.tube(at(-0.25, y, 0), at(0.25, y, 0), 0.02, colour, { seg: 3 });
  for (let y = y0 + 2.4; y < y1 + 1; y += 1.4) {
    const hoop = [0, 0.5, 1, 1.5, 2].map((i) => at(-0.36 * Math.cos((i * Math.PI) / 2), y, 0.72 * Math.sin((i * Math.PI) / 2)));
    for (let i = 0; i < 4; i++) k.tube(hoop[i]!, hoop[i + 1]!, 0.022, colour, { seg: 3 });
  }
}
/** A handrail along a line of points. */
function rail(k: Kit, points: Vector3[], colour = "#c9a22a") {
  for (let i = 0; i < points.length - 1; i++) {
    const [a, b] = [points[i]!, points[i + 1]!];
    for (const h of [0.55, 1.05]) k.tube(a.clone().add(V(0, h, 0)), b.clone().add(V(0, h, 0)), 0.03, colour, { seg: 4 });
    const n = Math.max(1, Math.round(a.distanceTo(b) / 1.8));
    for (let j = 0; j < n; j++) {
      const p = a.clone().lerp(b, j / n);
      k.tube(p, p.clone().add(V(0, 1.05, 0)), 0.03, colour, { seg: 4 });
    }
  }
}
const loop = (x: number, y: number, z: number, r: number, n: number) => Array.from({ length: n + 1 }, (_, i) => V(x + r * Math.cos((i / n) * TAU), y, z + r * Math.sin((i / n) * TAU)));
/** A walkway round a tank or a stack, on brackets. */
function walkway(k: Kit, x: number, y: number, z: number, r: number, wide = 0.9, n = 14) {
  k.drum(x, y - 0.1, z, r + wide, 0.1, "#777d7a", { seg: n * 2 });
  for (let i = 0; i < n; i += 2) {
    const a = (i / n) * TAU;
    k.tube(V(x + (r + wide * 0.9) * Math.cos(a), y - 0.1, z + (r + wide * 0.9) * Math.sin(a)), V(x + r * 0.98 * Math.cos(a), y - 1, z + r * 0.98 * Math.sin(a)), 0.05, "#777d7a", { seg: 4 });
  }
  rail(k, loop(x, y, z, r + wide - 0.06, n));
}
/** A standing steel tank with a domed head, welded in rings. */
function vessel(k: Kit, x: number, z: number, r: number, h: number, colour = "#b9c0bb") {
  k.drum(x, 0, z, r * 1.02, 1, "#8f8b80", { seg: 24, rough: 0.95 });
  k.drum(x, 1, z, r, h - 1, colour, { rough: 0.34, seg: 28, pattern: 12 });
  k.dome(x, h, z, r, r * 0.52, colour, { rough: 0.34 });
  for (const t of [0.35, 0.7]) k.drum(x, h * t, z, r + 0.09, 0.22, "#8b918e", { seg: 28 });
  walkway(k, x, h * 0.98, z, r, 0.8, 12);
  k.tube(V(x, h + r * 0.4, z), V(x, h + r * 0.52 + 1.5, z), 0.28, "#8b918e", { seg: 10, rough: 0.35 });
  ladder(k, x, z + r + 0.16, 1, h * 0.98);
}
/** An enclosed belt conveyor: a trussed box between two points on braced steel bents. */
function gallery(k: Kit, a: Vector3, b: Vector3, wide: number, high: number, colour: string, bents: number[], ground = 0) {
  const way = b.clone().sub(a);
  const flat = Math.hypot(way.x, way.z);
  const keep = k.base.clone();
  const m = new Matrix4().makeRotationY(Math.atan2(-way.z, way.x)).multiply(new Matrix4().makeRotationZ(Math.atan2(way.y, flat))).setPosition(a);
  const long = way.length();
  k.base.multiply(m);
  k.box(long / 2, 0, 0, long, high, wide, colour, { pattern: 1, rough: 0.5 });
  k.box(long / 2, high, 0, long, 0.1, wide + 0.4, "#59625e", { rough: 0.45 });
  k.box(long / 2, high * 0.45, wide / 2 + 0.02, long * 0.96, high * 0.32, 0.05, "#d8c9a4", { pattern: 2, glow: 0.4, rough: 0.2 });
  for (const s of [-1, 1]) {
    k.box(long / 2, -0.32, s * wide * 0.46, long, 0.32, 0.18, "#59625e");
    k.box(long / 2, -0.95, s * wide * 0.46, long, 0.14, 0.14, "#59625e");
    const n = Math.round(long / 1.7);
    for (let i = 0; i < n; i++) k.tube(V((long * i) / n, i % 2 ? -0.9 : -0.2, s * wide * 0.46), V((long * (i + 1)) / n, i % 2 ? -0.2 : -0.9, s * wide * 0.46), 0.05, "#59625e", { seg: 4 });
  }
  k.base = keep;
  const side = V(-way.z / flat, 0, way.x / flat);
  for (const t of bents) {
    const p = a.clone().lerp(b, t).add(V(0, -0.95, 0));
    const feet = [-1, 1].map((s) => V(p.x + side.x * s * (wide * 0.46 + p.y * 0.1), ground, p.z + side.z * s * (wide * 0.46 + p.y * 0.1)));
    const tops = [-1, 1].map((s) => V(p.x + side.x * s * wide * 0.46, p.y, p.z + side.z * s * wide * 0.46));
    [0, 1].forEach((i) => {
      k.tube(feet[i]!, tops[i]!, 0.16, "#59625e", { seg: 6 });
      k.box(feet[i]!.x, ground, feet[i]!.z, 0.9, 0.35, 0.9, "#8f8b80", { rough: 0.95 });
    });
    const n = Math.max(1, Math.round(p.y / 4));
    for (let i = 0; i < n; i++) {
      const [l, r] = [0, 1].map((e) => [feet[e]!.clone().lerp(tops[e]!, i / n), feet[e]!.clone().lerp(tops[e]!, (i + 1) / n)]) as [Vector3[], Vector3[]];
      k.tube(l[0]!, r[1]!, 0.06, "#59625e", { seg: 4 }).tube(r[0]!, l[1]!, 0.06, "#59625e", { seg: 4 }).tube(l[1]!, r[1]!, 0.08, "#59625e", { seg: 4 });
    }
  }
}
/** Chips and sawdust lie at their angle of repose, a little hollow toward the foot. */
function heapOf(k: Kit, x: number, z: number, r: number, h: number, colour: string) {
  const u = rng(Math.round(x * 13 + z * 7));
  const outline: Point[] = [[0, 0], [0, r * 1.04]];
  for (let i = 1; i <= 7; i++) outline.push([h * (i / 7) ** 1.06, r * (1 - i / 7) ** 0.94 * (0.98 + 0.05 * u()) + 0.12]);
  outline.push([h * 1.01, 0]);
  k.take(new Piece().add(turned(outline, 30), { colour, rough: 1, metal: 0, grain: 1 }, place(x, 0, z, 0, 0, Math.PI / 2)));
}
/** A cyclone on its legs: air spins in at the side, dust falls out of the cone and clean air leaves at the top. */
function cyclone(k: Kit, x: number, y: number, z: number, r: number) {
  k.drum(x, y, z, 0.32, r * 1.9, "#b7bcb9", { top: r, rough: 0.35, seg: 24 });
  k.drum(x, y + r * 1.9, z, r, r * 1.5, "#b7bcb9", { rough: 0.35, seg: 24, pattern: 12 });
  k.drum(x, y + r * 3.4, z, r * 0.45, r * 0.8, "#b7bcb9", { rough: 0.35 });
  k.drum(x, y + r * 4.35, z, r * 0.8, r * 0.3, "#9aa09d", { top: 0.05 });
  k.box(x + r * 0.7, y + r * 2.5, z + r * 0.9, r * 1.1, r * 0.8, r * 0.6, "#a9aeab", { rough: 0.35 });
  for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
    k.tube(V(x + a * r * 0.95, 0, z + b * r * 0.95), V(x + a * r * 0.75, y + r * 2.1, z + b * r * 0.75), 0.12, "#6c706d", { seg: 6 });
    k.tube(V(x + a * r * 0.95, y * 0.1, z + b * r * 0.95), V(x - (a === b ? a : -a) * r * 0.8, y * 0.95, z + (a === b ? b : -b) * r * 0.8), 0.05, "#6c706d", { seg: 4 });
  }
}

/* ---------- At the gate ---------- */
/** Windows with frames and sills, one by one, along a wall that faces the way `out` says. */
function windows(k: Kit, x: number, y: number, z: number, along: "x" | "z", out: number, at: number[], w: number, h: number) {
  const box = (u: number, off: number, y0: number, wide: number, high: number, deep: number, colour: string, rough = 0.8) => {
    if (along === "x") k.box(x + u, y0, z + out * off, wide, high, deep, colour, { rough });
    else k.box(x + out * off, y0, z + u, deep, high, wide, colour, { rough });
  };
  for (const u of at) {
    box(u, 0.03, y - 0.08, w + 0.16, h + 0.16, 0.08, "#efe9dc");
    box(u, 0.03, y, w, h, 0.11, "#1d2a2e", 0.07);
    box(u, 0.03, y + h / 2 - 0.02, w, 0.04, 0.13, "#efe9dc");
    box(u, 0.08, y - 0.14, w + 0.3, 0.06, 0.2, "#d6d0c2");
  }
}
/** Where trucks are weighed in and out: a small office with a counter window, steps up to the door, and air conditioning. */
export function scaleHouse(k: Kit, x: number, z: number) {
  const [w, d, h] = [7.6, 3.8, 2.75];
  const front = z + d / 2;
  k.box(x, 0, z, w + 0.3, 0.45, d + 0.3, "#8f8b80", { rough: 0.95 }).box(x, 0.45, z, w, h, d, "#c9c0ab", { pattern: 13, rough: 0.75 });
  for (const s of [-1, 1]) for (const t of [-1, 1]) k.box(x + (s * w) / 2, 0.45, z + (t * d) / 2, 0.16, h, 0.16, "#efe9dc");
  k.gable(x, h + 0.45, z, w, 0.85, d, "#5b6460", "#c9c0ab", { rough: 0.45 });
  windows(k, x, 1.5, front, "x", 1, [-2.6, -0.9, 2.6], 1.15, 1.05);
  windows(k, x, 1.5, z - d / 2, "x", -1, [-2.2, 1.6], 1.6, 1.05);
  for (const s of [-1, 1]) windows(k, x + (s * w) / 2, 1.5, z, "z", s, [0], 1.5, 1.05);
  k.box(x + 0.95, 0.5, front + 0.03, 1, 2.1, 0.08, "#efe9dc").box(x + 0.95, 0.52, front + 0.05, 0.86, 2, 0.08, "#6b2f22", { rough: 0.4 });
  k.box(x + 0.95, 2.75, front + 0.55, 1.7, 0.08, 1.1, "#5b6460").box(x + 0.95, 0, front + 0.75, 1.5, 0.22, 1.1, "#a8a394").box(x + 0.95, 0.2, front + 0.55, 1.5, 0.24, 0.7, "#a8a394");
  k.box(x + 1.75, 2.35, front + 0.12, 0.16, 0.2, 0.14, "#ffe0a8", { glow: 0.9 });
  k.box(x - w / 2 - 0.55, 0.1, z - 0.9, 0.8, 0.85, 0.8, "#c7cbc6", { pattern: 11 }).drum(x - w / 2 - 0.55, 0.95, z - 0.9, 0.3, 0.05, "#3c4141", { seg: 12 });
  k.tube(V(x + 3.2, h + 0.9, z - 0.8), V(x + 3.2, h + 4.2, z - 0.8), 0.035, "#b7bcb9", { seg: 5 });
}
/** The guard's booth beside the gate, glazed all round. */
export function booth(k: Kit, x: number, z: number) {
  k.box(x, 0, z, 2.6, 0.2, 2.6, "#a8a394", { rough: 0.95 }).box(x, 0.2, z, 2.1, 1, 2.1, "#c9c0ab", { pattern: 13 }).box(x, 1.2, z, 2, 1.05, 2, "#1d2a2e", { rough: 0.07 });
  for (const s of [-1, 1]) {
    for (const t of [-1, 1]) k.box(x + s, 0.2, z + t, 0.13, 2.1, 0.13, "#efe9dc");
    for (const [a, b] of [[s, 0], [0, s]] as const) k.box(x + a * 1.02, 1.2, z + b * 1.02, 0.07, 1.05, 0.07, "#efe9dc").box(x + a * 1.03, 1.15, z + b * 1.03, a ? 0.12 : 2.1, 0.07, a ? 2.1 : 0.12, "#efe9dc");
  }
  k.box(x, 2.25, z, 2.9, 0.14, 2.9, "#5b6460").box(x, 2.39, z, 2.5, 0.07, 2.5, "#4b5350").box(x, 2.18, z, 0.7, 0.05, 0.2, "#ffe0a8", { glow: 0.9 });
}

/* ---------- A log deck: chains on sprockets, carrying logs into the mill ---------- */
/** Log chain with rollers six inches apart. */
const PITCH = 0.1524;
const TEETH = 11;
const ROUND = PITCH / 2 / Math.sin(Math.PI / TEETH);
/** Every tooth is a hollow the roller sits in and a tip that eases it out. */
function sprocket(p: Piece, x0: number, x1: number, look: Finish) {
  const o: Point[] = [];
  const roll = 0.034;
  for (let i = 0; i < TEETH; i++) {
    const a = (i / TEETH) * TAU;
    const half = Math.PI / TEETH;
    for (let j = -3; j <= 3; j++) {
      const b = Math.PI + (j / 3) * 1.15;
      const [z, y] = [ROUND + roll * Math.cos(b), roll * Math.sin(b)];
      o.push([z * Math.cos(a) - y * Math.sin(a), z * Math.sin(a) + y * Math.cos(a)]);
    }
    for (const [t, r] of [[0.72, ROUND + 0.026], [0.92, ROUND + 0.05], [1.08, ROUND + 0.05], [1.28, ROUND + 0.026]] as const) o.push([r * Math.cos(a + half * t), r * Math.sin(a + half * t)]);
  }
  p.add(plate(o, x0, x1, [circle(0.05, 16)]), look).add(ring(x0 - 0.06, x1 + 0.06, 0.1, 0.05, 20), look);
}
/**
 * Logs lie across several strands of chain and ride toward smaller x. `head` is where they go into the mill and `tail`
 * where they come out from under the heap at the back.
 */
async function deck(k: Kit, head: number, tail: number, z: number, y: number, long: number, speed: number, seed: number, pause: () => Promise<void>): Promise<Mover[]> {
  const run = Math.round((tail - head) / PITCH) * PITCH;
  const links = Math.round((2 * run) / PITCH) + TEETH;
  const strands = [-0.36, -0.12, 0.12, 0.36].map((s) => z + s * long);
  const end = head + run;
  // Beams under each strand, posts, a drive shaft with its motor and gearbox, and a skid the chain slides on.
  for (const s of strands) {
    k.box(head + run / 2, y - ROUND * 2 - 0.26, s, run + 0.5, 0.24, 0.2, "#c18d24");
    k.box(head + run / 2, y - 0.075, s, run - 0.5, 0.05, 0.12, "#8d9398", { rough: 0.3 });
    for (let i = 0; i <= 3; i++) k.box(head + 0.6 + ((run - 1.2) * i) / 3, 0, s, 0.2, y - 0.08, 0.16, "#c18d24");
  }
  for (const x of [head, end]) k.tube(V(x, y - ROUND, strands[0]! - 0.5), V(x, y - ROUND, strands[3]! + 1.1), 0.06, "#8d9398", { seg: 10, rough: 0.3 });
  k.box(head, y - ROUND - 0.4, strands[3]! + 1.4, 0.8, 0.8, 0.7, "#3d5f78").tube(V(head + 0.4, y - ROUND, strands[3]! + 1.4), V(head + 1.3, y - ROUND, strands[3]! + 1.4), 0.28, "#3d5f78", { seg: 12 });
  k.box(head, 0, strands[3]! + 1.4, 0.6, y - ROUND - 0.4, 0.5, "#54524b");
  for (const s of [-1, 1]) k.box(head + run / 2, y - 0.1, z + s * (long * 0.56), run, 1.0, 0.12, "#c18d24");
  // What has not been taken yet lies over the tail of the chains.
  await pause();
  for (const _ of k.piling(end + 1.1, y - 0.25, z, long * 1.02, 4.6, 2.6, "saw", seed, { turn: Math.PI / 2 })) await pause();
  k.box(end + 1.1, 0, z, 5.4, y - 0.3, long * 1.06, "#6a675e", { rough: 0.95 });

  /** A point `n` links from where the top run starts. */
  const at = (n: number, z_: number, m: Matrix4) => {
    n = ((n % links) + links) % links;
    const top = run / PITCH;
    const half = TEETH / 2;
    let [x, h, a] = [0, 0, 0];
    if (n < top) [x, h, a] = [end - n * PITCH, y, 0];
    else if (n < top + half) {
      a = ((n - top) / TEETH) * TAU;
      [x, h] = [head - ROUND * Math.sin(a), y - ROUND + ROUND * Math.cos(a)];
    } else if (n < 2 * top + half) [x, h, a] = [head + (n - top - half) * PITCH, y - 2 * ROUND, Math.PI];
    else {
      a = Math.PI + ((n - 2 * top - half) / TEETH) * TAU;
      [x, h] = [end - ROUND * Math.sin(a), y - ROUND + ROUND * Math.cos(a)];
    }
    m.makeRotationZ(a).setPosition(x, h, z_);
  };
  const every = 8;
  const riding = Math.floor(run / PITCH / every);
  const u = rng(seed + 5);
  const logs = Array.from({ length: riding + 1 }, () => ({ r: 0.17 + 0.05 * u(), off: (u() - 0.5) * 0.5, seed: u() }));
  return [
    {
      count: links * strands.length,
      build: (p) => p.take(new Piece().put(box(PITCH * 1.25, 0.05, 0.014, 0.003), STEEL, 0, 0, 0.045).put(box(PITCH * 1.25, 0.05, 0.014, 0.003), STEEL, 0, 0, -0.045).add(bar(-0.045, 0.045, 0.03, 8), GROUND, place(PITCH / 2, 0, 0, 0, Math.PI / 2))),
      pose: (i, t, m) => at((i % links) + (speed * t) / PITCH + 0.5, strands[Math.floor(i / links)]!, m),
    },
    {
      // Dogs that push the logs along.
      count: Math.floor(links / every) * strands.length,
      build: (p) => p.take(new Piece().add(plate([[-0.03, 0.02], [0.03, 0.02], [0.03, 0.16], [-0.03, 0.16]], -0.02, 0.07), YELLOW)),
      pose: (i, t, m) => at((i % Math.floor(links / every)) * every + (speed * t) / PITCH, strands[Math.floor(i / Math.floor(links / every))]!, m),
    },
    {
      count: strands.length * 2,
      build: (p) => {
        const s = new Piece();
        sprocket(s, -0.028, 0.028, STEEL);
        p.take(s);
      },
      // A tooth passes for every link, so rollers always land in the hollows.
      pose: (i, t, m) => m.makeRotationZ(((speed * t) / PITCH / TEETH) * TAU).multiply(new Matrix4().makeRotationY(-Math.PI / 2)).multiply(new Matrix4().makeRotationX(-Math.PI / 2)).setPosition(i % 2 ? end : head, y - ROUND, strands[i >> 1]!),
    },
    {
      count: logs.length,
      build: (p) => p.pile(0, -0.19, 0, long, 0.75, 0.4, "saw", seed + 9, { one: true }),
      pose(i, t, m) {
        const n = (i * every + (speed * t) / PITCH) % (logs.length * every);
        const l = logs[i]!;
        const s = l.r / 0.19;
        m.makeRotationY(Math.PI / 2).multiply(new Matrix4().makeScale(1, s, s)).setPosition(end - n * PITCH + 0.12 + l.r, y + l.r + 0.02, z + l.off);
      },
    },
  ];
}

/* ---------- The sawmill ---------- */
const sawmill: Mill = async (k, y0, _cut, pause) => {
  const z = -y0 - 15;
  shed(k, 1, z, 34, 7.4, 13, { wall: "#8a7a64", roof: "#7c2f20", rise: 3.5, doors: [[-5, 6.4, 5]], windows: [[8, 10.5, 2.2, 1.7], [-13.4, 5, 2.2, 1.7]] });
  // The monitor along the ridge.
  k.box(1, 9.9, z, 21, 2.1, 3.6, "#8a7a64", { pattern: 1 });
  k.box(1, 10.3, z + 1.82, 20, 1.2, 0.06, "#d8c9a4", { pattern: 2, glow: 0.6, rough: 0.2 });
  k.gable(1, 12, z, 21, 1.2, 3.6, "#7c2f20", "#8a7a64", { rough: 0.4 });
  shed(k, -21.6, z + 1, 11, 5, 9.4, { wall: "#8a7a64", roof: "#7c2f20", rise: 2, doors: [[0, 4.4, 3.8]] });
  await pause();
  // Logs go in at the right-hand end, under a hood.
  k.box(18.9, 0.8, z, 1.4, 5.2, 7, "#6b6152", { pattern: 1 }).box(19.65, 1.5, z, 0.06, 2.6, 6.2, "#0d0b09").box(19.9, 4.6, z, 1.6, 0.16, 7.4, "#7c2f20", { rough: 0.4 });
  // The deck, the dust and the kilns took 81 to 96 ms in one turn at phone size with the processor slowed four times.
  const movers = await deck(k, 18.8, 30.4, z, 2.1, 5.2, 0.32, 71, pause);
  await pause();
  // Dust from the saws goes up to a cyclone and falls in a heap.
  k.tube(V(9, 10, z - 4), V(9, 13.6, z - 4), 0.36, "#aab0ae", { rough: 0.35, seg: 12 }).tube(V(9, 13.6, z - 4), V(21.4, 14.6, z - 11), 0.36, "#aab0ae", { rough: 0.35, seg: 12 });
  cyclone(k, 22.6, 7.2, z - 12, 1.7);
  heapOf(k, 22.6, z - 12, 5, 4.4, "#d6a45c");
  await pause();
  // Two kilns with their doors, vents and the track the charges ride in on.
  for (const x of [-22.6, -13.6]) {
    k.box(x, 0, z - 13, 7.6, 5.4, 11, "#a59a86", { pattern: 4 }).box(x, 5.4, z - 13, 7.9, 0.25, 11.3, "#6c706d");
    for (const d of [-3.6, -1.2, 1.2, 3.6]) for (const s of [-1, 1]) k.box(x + s * 1.7, 5.65, z - 13 + d, 1, 0.55, 1, "#8b918e").box(x + s * 1.7, 6.3, z - 13 + d, 1.3, 0.08, 1.3, "#6c706d");
    for (const s of [-0.7, 0.7]) k.box(x + s, 0.02, z - 6, 0.08, 0.1, 5, "#8d9398", { rough: 0.3 });
  }
  await pause();
  // Boards from the sorter ride out on rolls, and the packs stand on bolsters with room for a forklift between them.
  const u = rng(4);
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 5; j++) {
      const [x, d] = [29.4 + i * 4.7, z + 15 + j * 3.3 + (i % 2) * 0.4];
      const n = 1 + Math.floor(u() * 3);
      for (let l = 0; l < n; l++) {
        const tone = ["#d9a860", "#cf9d55", "#e2b871"][Math.floor(u() * 3)]!;
        const slip = (u() - 0.5) * 0.14;
        for (const s of [-1.5, 0, 1.5]) k.box(x + s, l * 1.22, d, 0.1, 0.1, 1.2, "#8a6a42");
        k.box(x + slip, l * 1.22 + 0.1, d + slip, 4.1, 1.12, 1.25, tone, { pattern: 3 });
        for (const s of [-1.2, 1.2]) k.box(x + slip + s, l * 1.22 + 0.095, d + slip, 0.035, 1.135, 1.27, "#25282a");
      }
    }
  return { movers };
};

/* ---------- The chip-n-saw mill and its log crane ---------- */
const chipnsaw: Mill = async (k, y0, _cut, pause) => {
  const z = -y0 - 13;
  for (const [x, w, doors, windows] of [
    [-10, 22, [[-5, 5.4, 5]], [[4, 9, 2.4, 1.7]]],
    [13, 20, [[5, 4.6, 4.6]], [[-4, 8.4, 2.4, 1.7]]],
  ] as [number, number, Shed["doors"], Shed["windows"]][])
    shed(k, x, z, w, 7.8, 12, { wall: "#8b9698", roof: "#35566f", rise: 2.7, doors, windows });
  // The sheds, the bin and the cyclone took 67 to 104 ms in one turn at phone size with the processor slowed four times.
  await pause();
  // Chips go up to a bin on legs, high enough for a truck to stand under.
  gallery(k, V(4, 7.4, z - 9), V(19, 13.4, z - 13), 1.5, 1.7, "#a9b1af", [0.45]);
  k.drum(20.5, 8.4, z - 13, 3.2, 5.6, "#a9b1af", { rough: 0.36, seg: 26, pattern: 12 }).drum(20.5, 5.6, z - 13, 0.9, 2.8, "#a9b1af", { top: 3.2, rough: 0.36, seg: 26 });
  k.drum(20.5, 14, z - 13, 3.3, 1.2, "#8b918e", { top: 0.6, rough: 0.4, seg: 26 });
  walkway(k, 20.5, 13.9, z - 13, 3.2, 0.8, 14);
  ladder(k, 20.5, z - 9.6, 0, 13.9);
  await pause();
  for (const [a, b] of [[-2.3, -2.3], [2.3, -2.3], [-2.3, 2.3], [2.3, 2.3]] as const) k.tube(V(20.5 + a, 0, z - 13 + b), V(20.5 + a, 9, z - 13 + b), 0.2, "#5d6462", { seg: 8 });
  cyclone(k, -14, 9.4, z - 10, 1.3);

  await pause();
  /* The crane stands over two stacks. Its trolley runs along the girders with the load hanging from it. */
  const cx = -36;
  const mid = -y0 + 14;
  const [span, high] = [15, 13.4];
  const truss = (x: number) => {
    k.box(x, high + 1.7, mid, 0.34, 0.3, 36, "#d99a12", { rough: 0.4 }).box(x, high, mid, 0.34, 0.3, 36, "#d99a12", { rough: 0.4 });
    for (let i = 0; i < 16; i++) k.tube(V(x, i % 2 ? high + 1.75 : high + 0.2, mid - 18 + i * 2.25), V(x, i % 2 ? high + 0.2 : high + 1.75, mid - 15.75 + i * 2.25), 0.085, "#d99a12", { seg: 5 });
  };
  for (const dx of [-1.3, 1.3]) truss(cx + dx);
  await pause();
  for (const dz of [-18, 18]) k.box(cx, high, mid + dz, 3, 2, 0.3, "#d99a12");
  for (const dz of [-span, span]) {
    for (const dx of [-1, 1]) k.tube(V(cx + dx * 3.4, 1.1, mid + dz), V(cx + dx * 1.3, high, mid + dz), 0.36, "#d99a12", { seg: 10, rough: 0.4 });
    k.tube(V(cx - 2.6, 5.4, mid + dz), V(cx + 2.6, 5.4, mid + dz), 0.2, "#d99a12", { seg: 8 });
    // Bogies on their rail.
    k.box(cx, 0.7, mid + dz, 8.4, 0.6, 0.8, "#b97f0e");
    for (const dx of [-3.7, -2.7, 2.7, 3.7]) k.take(new Piece().add(turned([[-0.1, 0], [-0.1, 0.34], [-0.07, 0.34], [-0.07, 0.28], [0.07, 0.28], [0.07, 0.34], [0.1, 0.34], [0.1, 0]], 20), STEEL, place(cx + dx, 0.36, mid + dz, 0, Math.PI / 2)));
    k.box(cx, 0, mid + dz, 21, 0.09, 0.12, "#8d9398", { rough: 0.3 });
  }
  await pause();
  ladder(k, cx + 2.9, mid + span + 0.4, 1.2, high);
  rail(k, [V(cx + 1.9, high + 1.9, mid - 18), V(cx + 1.9, high + 1.9, mid + 18)]);
  k.box(cx + 1.75, high + 1.85, mid, 0.8, 0.06, 36, "#777d7a");
  const [A, B] = [
    { z: mid - 7.4, top: 4.35 },
    { z: mid + 6.6, top: 3.45 },
  ];
  // Half a stack a turn: a stack took 100 to 107 ms in one at phone size with the processor slowed four times.
  await pause();
  for (const _ of k.piling(cx, 0, A.z, 9.4, 9.6, A.top, "saw", 61)) await pause();
  await pause();
  for (const _ of k.piling(cx, 0, B.z, 9.4, 10.4, B.top, "chip", 62)) await pause();

  const rest = 3.2;
  /** The trolley along the girder, how much rope is out, the swing in radians and how fast, how far the grapple is open. */
  const s = { z: A.z, v: 0, rope: rest, swing: 0, rate: 0, open: 0, clock: 0, phase: 0, from: A, to: B, carrying: false, lying: A };
  const hook = high - 0.6;
  // The grapple hangs this far under its ropes, and holds a bundle this far lower still.
  const [body, grip] = [1.1, 1.5];
  const down = (p: { top: number }) => hook - (p.top + 0.55 + grip + body - 0.55);
  const period = TAU * Math.sqrt((rest + body + 0.9) / G);
  const smooth = (x: number) => (x <= 0 ? 0 : x >= 1 ? 1 : x * x * (3 - 2 * x));
  const LIFT = 1.1;
  const step = (h: number) => {
    s.clock += h;
    let push = 0;
    const next = () => {
      s.clock = 0;
      s.phase = (s.phase + 1) % 9;
    };
    const deepest = down(s.phase < 4 ? s.from : s.to);
    const lower = (deepest - rest) / LIFT;
    const before = s.rope;
    switch (s.phase) {
      case 0: // Down over the stack, tines open.
      case 5:
        s.rope = rest + (deepest - rest) * smooth(s.clock / lower / 1.4);
        s.open = s.phase ? s.open : Math.min(1, s.open + h);
        if (s.clock > lower * 1.4) next();
        break;
      case 1: // Tines close under the bundle, or let it go.
        s.open = Math.max(0, 1 - s.clock / 1.8);
        if (s.clock > 2.1) [s.carrying, s.clock, s.phase] = [true, 0, 2];
        break;
      case 6:
        s.open = Math.min(1, s.clock / 1.8);
        if (s.clock > 0.2 && s.carrying) [s.carrying, s.lying] = [false, s.to];
        if (s.clock > 2.1) next();
        break;
      case 2:
      case 7:
        s.rope = deepest + (rest - deepest) * smooth(s.clock / lower / 1.4);
        if (s.clock > lower * 1.4) next();
        break;
      case 3: {
        // Speeding up for one whole swing, then slowing for one, leaves the load hanging still.
        const far = s.to.z - s.from.z;
        const top = far / period;
        push = s.clock < period ? top / period : s.clock < 2 * period ? -top / period : 0;
        s.v += push * h;
        s.z += s.v * h;
        if (s.clock >= 2 * period) {
          [s.z, s.v] = [s.to.z, 0];
          next();
        }
        break;
      }
      case 4:
        if (s.clock > 0.8) next();
        break;
      default: // A pause, then the same bundle goes back the other way.
        if (s.clock > 3) {
          [s.from, s.to] = [s.to, s.from];
          next();
        }
    }
    // A load on a rope under a moving trolley, with the rope running in or out.
    const long = s.rope + body + 0.9;
    const reel = (s.rope - before) / h;
    s.rate += (-(G / long) * Math.sin(s.swing) - (push / long) * Math.cos(s.swing) - (2 * reel * s.rate) / long - 0.05 * s.rate) * h;
    s.swing += s.rate * h;
  };
  let left = 0;
  /** Under the trolley, `far` metres down the ropes. */
  const hang = (far: number, m: Matrix4) => m.makeRotationX(-s.swing).setPosition(cx, hook - far * Math.cos(s.swing), s.z + far * Math.sin(s.swing));
  const tine = arc(1.0, Math.PI * 0.62, -Math.PI * 0.62, 12, 0, 0).map(([a, b]): Point => [a * 1.02, b * 1.12]);
  const movers: Mover[] = [
    {
      count: 1,
      build: (p) => {
        const t = new Piece();
        t.put(box(3.5, 0.3, 2.8, 0.03), RED, 0, 0.1, 0).put(box(1.1, 1.0, 0.9, 0.05), DARK, -0.8, 0.8, 0.7).add(bar(-0.9, 0.9, 0.42, 24), STEEL, place(0.3, 0.75, -0.4)).put(box(0.2, 1.1, 1.1, 0.03), DARK, 1.3, 0.75, -0.4).put(box(0.2, 1.1, 1.1, 0.03), DARK, -0.7, 0.75, -0.4);
        for (const x of [-0.9, 0, 0.9]) t.add(ring(x - 0.02, x + 0.02, 0.5, 0.4, 24), STEEL, place(0.3, 0.75, -0.4));
        for (const x of [-1.3, 1.3]) for (const w of [-1.1, 1.1]) t.add(turned([[-0.08, 0], [-0.08, 0.3], [0.08, 0.3], [0.08, 0]], 18), STEEL, place(x, 0.0, w));
        // The operator's cab rides under the trolley.
        t.put(box(1.7, 1.9, 1.7, 0.06), GREY, 2.5, -1.3, 0).put(box(1.72, 1.0, 1.72, 0.06), BLACK, 2.5, -1.15, 0).put(box(1.9, 0.08, 1.9, 0.03), GREY, 2.5, -0.32, 0);
        p.take(t);
      },
      pose: (_, __, m) => void m.makeTranslation(cx, high + 0.45, s.z),
    },
    {
      count: 4,
      build: (p) => p.tube(V(0, 0, 0), V(0, -1, 0), 0.022, "#1c1e1f", { seg: 5 }),
      pose: (i, _, m) => {
        const x = i % 2 ? 0.55 : -0.55;
        const w = i > 1 ? 0.3 : -0.3;
        hang(0, m);
        m.multiply(new Matrix4().makeTranslation(x, 0, w)).multiply(new Matrix4().makeScale(1, s.rope, 1));
      },
    },
    {
      count: 1,
      build: (p) => {
        const t = new Piece();
        t.put(box(1.9, 0.34, 0.9, 0.05), RED, 0, 0.0, 0).put(box(0.9, 0.7, 0.7, 0.05), DARK, 0, -0.42, 0).put(box(2.3, 0.26, 0.5, 0.04), RED, 0, -0.85, 0);
        for (const x of [-0.55, 0.55]) t.add(turned([[-0.05, 0], [-0.05, 0.24], [0.05, 0.24], [0.05, 0]], 20), STEEL, place(x, 0.26, 0));
        for (const x of [-0.95, 0.95]) for (const w of [-0.3, 0.3]) t.add(bar(-0.12, 0.12, 0.07, 14), GROUND, place(x, -0.92, w));
        p.take(t);
      },
      pose: (_, __, m) => void hang(s.rope, m),
    },
    {
      // Two pairs of curved tines on pins, and the rams that work them.
      count: 4,
      build: (p) => {
        const t = new Piece();
        const curve: Point[] = tine.slice(0, 11).map(([a, b]) => [a + 0.62, b - 0.62]);
        for (const x of [-0.05, 0.05]) t.add(plate(band([[0, 0], [0.45, 0.1], ...curve.slice(3)], 0.24), x - 0.018, x + 0.018), YELLOW);
        t.add(plate(band([[0.45, 0.1], ...curve.slice(3)], 0.03), -0.1, 0.1), YELLOW);
        t.add(ring(-0.1, 0.1, 0.12, 0.07, 18), YELLOW).add(bar(0.05, 0.75, 0.06, 14), DARK, place(0, 0.32, 0.1, 0, -Math.PI / 2)).add(bar(0.6, 1.0, 0.035, 12), CHROME, place(0, 0.32, 0.1, 0, -Math.PI / 2));
        p.take(t);
      },
      pose: (i, _, m) => {
        const way = i % 2 ? -1 : 1;
        hang(s.rope, m);
        m.multiply(new Matrix4().makeTranslation(i > 1 ? 0.8 : -0.8, -0.92, way * 0.3));
        if (way < 0) m.multiply(new Matrix4().makeRotationY(Math.PI));
        m.multiply(new Matrix4().makeRotationX(-0.72 * s.open));
      },
    },
    {
      count: 1,
      build: (p) => p.pile(0, -0.62, 0, 9.4, 1.9, 1.25, "saw", 66, { round: true }),
      pose: (_, __, m) => {
        if (s.carrying) hang(s.rope + body + 0.85, m);
        else m.makeTranslation(cx, s.lying.top + 0.55, s.lying.z);
      },
    },
  ];
  return {
    movers,
    tick(dt) {
      left += dt;
      for (; left > 0; left -= 1 / 240) step(1 / 240);
    },
  };
};

/* ---------- The pulp mill ---------- */
/** Where Valley's stack stands in its own frame, and how high. */
export const STACK = V(-31, 38, 5);
const pulp: Mill = async (k, y0, cut, pause) => {
  const z = -y0 - 14;
  // The recovery boiler: a tall house on a steel frame, with floors showing, louvres, a duct and a crane rail on top.
  k.box(-9, 0, z, 13, 22, 13, "#a3a9a2", { pattern: 1, rough: 0.5 }).box(-9, 0, z, 13.3, 1, 13.3, "#8f8b80", { rough: 0.95 });
  for (const h of [5.4, 10.8, 16.2, 21.8]) k.box(-9, h, z, 13.5, 0.4, 13.5, "#6f7672");
  for (const s of [-1, 1]) for (const t of [-1, 1]) k.box(-9 + s * 6.5, 0, z + t * 6.5, 0.6, 22, 0.6, "#6f7672");
  k.box(-9, 22.2, z, 10, 3.4, 10, "#7e847d", { pattern: 11 }).box(-9, 25.6, z, 10.6, 0.25, 10.6, "#59625e");
  for (const h of [6.6, 12, 17.4]) k.box(-10.6, h, z + 6.55, 7, 2.6, 0.1, "#d8d2ba", { pattern: 2, glow: 0.6, rough: 0.2 });
  k.box(-9, 0.05, z + 6.55, 4.6, 4.4, 0.14, "#ffb765", { pattern: 10, glow: 0.4 });
  rail(k, [V(-14, 25.8, z - 5), V(-14, 25.8, z + 5), V(-4, 25.8, z + 5), V(-4, 25.8, z - 5), V(-14, 25.8, z - 5)]);
  // Stairs climb the right-hand side, a landing at each floor.
  for (let i = 0; i < 4; i++) {
    const [a, b] = i % 2 ? [z + 3, z - 3] : [z - 3, z + 3];
    for (const x of [-1.9, -1.0]) k.tube(V(x, 0.2 + i * 5.4, a), V(x, 5.6 + i * 5.4, b), 0.09, "#c9a22a", { seg: 4 });
    for (let j = 1; j < 14; j++) k.box(-1.45, 0.2 + (i + j / 14) * 5.4, a + ((b - a) * j) / 14, 0.9, 0.05, 0.3, "#8b918e");
    k.box(-1.5, 5.5 + i * 5.4, b + Math.sign(b - a) * 0.7, 1.6, 0.1, 1.6, "#777d7a");
  }
  // The boiler house and its stairs, and then the digesters, took 63 to 87 ms in a turn each at phone size with the
  // processor slowed four times.
  await pause();
  shed(k, 14, z + 1, 30, 9, 12, { wall: "#98a09a", roof: "#4c5a55", rise: 2, doors: [[10, 5, 5.4]], windows: [[-3.4, 19, 2.6, 2.1]] });
  // Flue gas crosses to the stack through a precipitator.
  k.box(-20.6, 7, -y0 - 6.4, 6.4, 7, 6, "#8d938f", { pattern: 4 }).box(-20.6, 14, -y0 - 6.4, 6.8, 0.3, 6.4, "#59625e");
  for (const s of [-1, 1]) for (const t of [-1, 1]) k.tube(V(-20.6 + s * 2.9, 0, -y0 - 6.4 + t * 2.6), V(-20.6 + s * 2.9, 7, -y0 - 6.4 + t * 2.6), 0.2, "#6c726f", { seg: 6 });
  for (const s of [-1.6, 1.6]) k.drum(-20.6 + s, 4.4, -y0 - 6.4, 0.2, 2.6, "#8d938f", { top: 1.5, seg: 4 });
  k.tube(V(-15.4, 12, z + 4), V(-18, 11, -y0 - 6.4), 1.1, "#8b918e", { seg: 14, rough: 0.4 }).tube(V(-23.6, 11, -y0 - 5), V(STACK.x + 1.4, 11, -y0 + STACK.z - 0.6), 1.1, "#8b918e", { seg: 14, rough: 0.4 });
  // The stack, with walkways, a ladder, lamps and its painted top.
  k.drum(STACK.x, 0, -y0 + STACK.z, 2.5, 1.2, "#8f8b80", { seg: 26 });
  k.drum(STACK.x, 0, -y0 + STACK.z, 2.1, STACK.y - 9, "#c3c1b7", { top: 1.55, seg: 30, pattern: 12 });
  k.drum(STACK.x, STACK.y - 9, -y0 + STACK.z, 1.55, 9, "#d6d2c6", { top: 1.35, seg: 30, pattern: 5 });
  k.drum(STACK.x, STACK.y, -y0 + STACK.z, 1.2, 0.5, "#2a2725", { seg: 26 });
  for (const h of [13, 25, STACK.y - 1.4]) {
    walkway(k, STACK.x, h, -y0 + STACK.z, 2.1 - (0.55 * h) / STACK.y, 0.95, 12);
    for (const s of [-1, 1]) k.box(STACK.x + s * 2.4, h + 1.1, -y0 + STACK.z, 0.26, 0.3, 0.26, "#ff4a2a", { glow: 0.9 });
  }
  ladder(k, STACK.x + 0.6, -y0 + STACK.z + 2.05, 1, STACK.y - 1.4, 0.3);
  await pause();
  // Digesters, where chips cook into pulp, with the pipes that join them.
  const tops = [0, 1, 2, 3].map((i) => ({ x: 4 + i * 6.4, h: [21, 16, 16, 18][i]! }));
  for (const [i, t] of tops.entries()) {
    vessel(k, t.x, z - 12, i ? 2.3 : 2.7, t.h);
    if (i === 1) await pause();
  }
  k.tube(V(-3, 22.6, z - 12), V(24, 22.6, z - 12), 0.36, "#8b918e", { seg: 10, rough: 0.35 }).tube(V(-3, 22.6, z - 12), V(-3, 14, z - 7), 0.36, "#8b918e", { seg: 10, rough: 0.35 });
  // The tallest digester meets the header with no riser: a tube of no length has no sides, and its normals are NaN.
  for (const t of tops) if (t.h + 1.6 < 22.6) k.tube(V(t.x, t.h + 1.6, z - 12), V(t.x, 22.6, z - 12), 0.24, "#8b918e", { seg: 8, rough: 0.35 });
  // A clarifier: water rises in a round basin and spills over its rim while a bridge walks the scraper round.
  k.take(new Piece().add(turned([[0, 6.1], [1.7, 6.1], [1.7, 5.8], [1.25, 5.8], [1.25, 5.55], [1.55, 5.55], [1.55, 5.45], [0, 5.45]], 56), { colour: "#a9ada4", rough: 0.9, metal: 0, grain: 0.6 }, place(32, 0, -y0 + 3, 0, 0, Math.PI / 2)));
  k.drum(32, 0.4, -y0 + 3, 5.5, 1.05, "#2f4a45", { seg: 48, rough: 0.12 }).drum(32, 0, -y0 + 3, 0.7, 2.3, "#a9ada4", { seg: 16 });

  await pause();
  /* The woodyard: logs ride a chain deck into the drum, chips ride a belt to the pile. */
  const [dx, dz] = [-37.5, -y0 - 15];
  const [R, y, half] = [1.75, 3.1, 6.2];
  const TOOTH = 0.03;
  const [BIG, SMALL] = [138, 17];
  const lay = Math.PI * 1.28;
  const apart = (TOOTH * (BIG + SMALL)) / 2;
  const [py, pz] = [y + apart * Math.sin(lay), dz + apart * Math.cos(lay)];
  // Seven turns a minute.
  const turn = (7 / 60) * TAU;
  const tires = [-3.9, 3.9];
  const [WIDE, ROLL] = [2.02, 0.42];
  const rest = 0.62;
  for (const t of tires)
    for (const s of [-1, 1]) {
      const [ry, rz] = [y - (WIDE + ROLL) * Math.cos(rest), dz + s * (WIDE + ROLL) * Math.sin(rest)];
      k.box(dx + t, 0, rz, 1.5, ry - 0.3, 1.1, "#8f8b80", { rough: 0.95 });
      for (const e of [-0.42, 0.42]) k.box(dx + t + e, ry - 0.3, rz, 0.18, 0.55, 0.5, "#3d4a4f");
    }
  // The motor and gearbox that turn the pinion, and a bearing on its far side.
  k.box(dx + 1.2, 0, pz, 4.2, py - 0.5, 1.3, "#8f8b80", { rough: 0.95 }).box(dx + 1.9, py - 0.5, pz, 1.1, 1.0, 1.1, "#3d5f78").tube(V(dx + 2.5, py, pz), V(dx + 3.9, py, pz), 0.42, "#3d5f78", { seg: 16 });
  k.tube(V(dx - 0.72, py, pz), V(dx + 1.4, py, pz), 0.075, "#8d9398", { seg: 10, rough: 0.3 });
  k.box(dx - 0.5, py - 0.5, pz, 0.26, 0.46, 0.44, "#3d4a4f").tube(V(dx - 0.63, py, pz), V(dx - 0.37, py, pz), 0.17, "#3d4a4f", { seg: 14 });
  // The chute in, with logs on it, and the bark that falls out through the slots.
  k.box(dx - half - 2.4, 0, dz, 2.4, 2.1, 3.2, "#54524b").box(dx - half - 1.8, 2.0, dz, 3.6, 0.14, 2.7, "#7e847d");
  for (const s of [-1, 1]) k.box(dx - half - 1.8, 2.1, dz + s * 1.35, 3.6, 1.3, 0.12, "#7e847d");
  for (const _ of k.piling(dx - half - 1.9, 2.1, dz, 3.4, 2.4, 1.1, "pulp", 91)) await pause();
  await pause();
  heapOf(k, dx - 0.6, dz + 2.6, 2.6, 1.1, "#5b3f2a");
  // Peeled logs drop to the chipper, and a gallery takes the chips up over the pile.
  shed(k, dx + half + 4.6, dz, 6, 5.4, 6, { wall: "#98a09a", roof: "#4c5a55", rise: 1.1 });
  k.box(dx + half + 1.0, 1.0, dz, 1.6, 0.16, 2.5, "#7e847d").box(dx + half + 1.62, 1.0, dz, 0.1, 2.8, 2.6, "#0d0b09");
  const [pile, tip] = [V(-29.5, 0, -y0 - 29), V(-29.5, 11.4, -y0 - 27.4)];
  gallery(k, V(dx + half + 5.6, 3.2, dz - 2.6), tip, 1.4, 1.6, "#a9b1af", [0.52, 0.86]);
  heapOf(k, pile.x, pile.z - 1.2, 9.6, 6.4, "#d9b679");
  heapOf(k, -42, -y0 - 30, 7, 4.6, "#cfa968");
  await pause();
  gallery(k, V(-24.5, 1, -y0 - 27), V(-3, 19, z - 9.6), 1.4, 1.6, "#a9b1af", [0.35, 0.68]);

  // The drum is made here, between rests: made with its moving part, it took 69 to 78 ms in one turn at phone size
  // with the processor slowed four times.
  await pause();
  const drumParts = new Piece();
  drumParts.add(turned([[-half, R], [half, R], [half, R - 0.05], [-half, R - 0.05]], 48), paint("#77807d"));
  // Slots let the bark out. Lifters inside keep the logs tumbling.
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * TAU;
    for (let j = 0; j < 7; j++) drumParts.add(box(0.95, 0.012, 0.09, 0.003), BLACK, place(-half + 1.1 + j * 1.67, (R + 0.002) * Math.sin(a), (R + 0.002) * Math.cos(a), Math.PI / 2 - a));
    if (i % 4 === 0) drumParts.add(box(half * 2 - 0.2, 0.16, 0.1, 0.02), STEEL, place(0, (R - 0.12) * Math.sin(a + 0.2), (R - 0.12) * Math.cos(a + 0.2), Math.PI / 2 - a - 0.2));
  }
  await pause();
  for (const x of tires) drumParts.add(turned([[x - 0.17, R], [x - 0.17, WIDE - 0.02], [x - 0.15, WIDE], [x + 0.15, WIDE], [x + 0.17, WIDE - 0.02], [x + 0.17, R]], 72), STEEL);
  for (const x of [-half + 0.1, half - 0.1]) drumParts.add(ring(x - 0.1, x + 0.1, R + 0.09, R - 0.05, 48), paint("#5d6663"));
  if (cut) drumParts.add(gear(cut(BIG, TOOTH, 0, { steps: 2 }), BIG, -0.17, 0.17, R), GROUND);
  else drumParts.add(ring(-0.17, 0.17, (TOOTH * BIG) / 2, R, 72), GROUND);
  await pause();
  const shell = (p: Kit) => p.take(drumParts);
  // The belt runs at two metres a second, and chips leave its head pulley at that speed and in that direction.
  const belt = tip.clone().sub(V(dx + half + 5.6, 3.2, dz - 2.6)).normalize().multiplyScalar(2);
  const from = tip.clone().add(V(0, 0.2, 0)).addScaledVector(belt, 0.35);
  const fall = (belt.y + Math.sqrt(belt.y ** 2 + 2 * G * (from.y - 6.2))) / G;
  const chips = 110;
  const u = rng(33);
  const each = Array.from({ length: chips }, () => [u() - 0.5, u() - 0.5, u() - 0.5, u() * 6, 4 + 9 * u()] as const);
  const movers: Mover[] = [
    { count: 1, build: shell, pose: (_, t, m) => void m.makeRotationX(-turn * t).setPosition(dx, y, dz) },
    {
      count: 1,
      build: (p) => {
        const t = new Piece();
        if (cut) t.add(gear(cut(SMALL, TOOTH, 0, { steps: 3 }), SMALL, -0.2, 0.2, 0.075), STEEL);
        else t.add(ring(-0.2, 0.2, (TOOTH * SMALL) / 2, 0.075, 24), STEEL);
        p.take(t);
      },
      // A tooth of one stands in a gap of the other on the line between their middles.
      pose: (_, t, m) => void m.makeRotationX(-(lay + Math.PI + Math.PI / SMALL - (BIG / SMALL) * (turn * t - lay))).setPosition(dx, py, pz),
    },
    {
      count: 4,
      build: (p) => p.take(new Piece().add(turned([[-0.24, 0.06], [-0.24, ROLL - 0.02], [-0.22, ROLL], [0.22, ROLL], [0.24, ROLL - 0.02], [0.24, 0.06]], 36), STEEL).add(bar(-0.55, 0.55, 0.07, 16), GROUND).put(box(0.03, 0.5, 0.08, 0.01), YELLOW, 0.255, 0, 0)),
      pose: (i, t, m) => {
        const s = i % 2 ? 1 : -1;
        m.makeRotationX((turn * t * WIDE) / ROLL).setPosition(dx + tires[i >> 1]!, y - (WIDE + ROLL) * Math.cos(rest), dz + s * (WIDE + ROLL) * Math.sin(rest));
      },
    },
    {
      count: chips,
      build: (p) => p.box(0, 0, 0, 0.16, 0.03, 0.12, "#e3c088"),
      pose(i, t, m) {
        const e = each[i]!;
        const s = ((t / fall + i / chips) % 1) * fall;
        m.makeRotationX(e[3] + e[4] * s).multiply(new Matrix4().makeRotationZ(e[3] * 2)).setPosition(from.x + belt.x * s + e[0] * (0.5 + s * 0.5), from.y + belt.y * s - (G / 2) * s * s + e[1] * 0.25, from.z + belt.z * s + e[2] * (0.4 + s * 0.4));
      },
    },
    {
      count: 1,
      build: (p) => {
        p.box(2.95, 1.78, 0, 5.9, 0.16, 0.9, "#c9a22a");
        rail(p, [V(0.4, 1.94, 0.4), V(5.9, 1.94, 0.4)]);
        rail(p, [V(0.4, 1.94, -0.4), V(5.9, 1.94, -0.4)]);
        p.box(5.95, 1.72, 0, 0.5, 0.5, 0.8, "#3d5f78");
      },
      // Its outer wheel walks the rim at three centimetres a second.
      pose: (_, t, m) => void m.makeRotationY((0.03 * t) / 5.95).setPosition(32, 0, -y0 + 3),
    },
  ];
  return { movers };
};

export const MILLS: Mill[] = [sawmill, chipnsaw, pulp];
