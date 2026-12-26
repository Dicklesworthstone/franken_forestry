/**
 * Broadleaf trees of the creek bottoms: sweetgum, water oak and the wax myrtle under them. A crown fills with points of
 * open light and the branches grow toward whichever are nearest, so limbs fork, bend and keep out of each other's way
 * (space colonization, Runions, Lane and Prusinkiewicz, 2007). A limb is as thick as the twigs it feeds call for.
 */
import { CanvasTexture, LinearFilter, LinearMipmapLinearFilter, Vector3 } from "three";
import { rng } from "../figures/lib";
import { frame } from "./needles";

export type Leaf = "star" | "oak" | "myrtle";
export interface Habit {
  /** Height, trunk width at breast height and crown radius, in metres. */
  tall: number;
  dbh: number;
  spread: number;
  /** The share of the height below the first live limb, and how far up a single trunk leads. */
  clear: number;
  lead: number;
  /** The crown's half width from its base (0) to its top (1), as a share of the spread. */
  outline(t: number): number;
  /** How many points of light the crown fills, and how close a branch comes before a point is used up. */
  light: number;
  near: number;
  step: number;
  leaf: Leaf;
  /** Leaf colours, as light reflected. */
  tints: [number, number, number][];
  bark: [number, number, number];
}
export interface Grown {
  /** Tapered pieces of wood: both ends, both radii and how much light reaches them. */
  wood: { a: Vector3; b: Vector3; ra: number; rb: number; light: number }[];
  /** Leafy twigs: where, which way they grow, how long, their colour and light. */
  twigs: { at: Vector3; dir: Vector3; size: number; tint: [number, number, number]; light: number }[];
}

/** da Vinci's rule with the exponent measured on real trees (Eloy, 2011, puts it between 1.8 and 2.3). */
const RULE = 2.2;

/** In steps, one for each round of growth toward the light, so a caller can let the page draw. */
export function* grow(h: Habit, seed: number): Generator<void, Grown> {
  const u = rng(seed);
  const at: Vector3[] = [];
  const from: number[] = [];
  const kids: number[] = [];
  const put = (p: Vector3, parent: number) => {
    at.push(p);
    from.push(parent);
    kids.push(0);
    if (parent >= 0) kids[parent]!++;
    return at.length - 1;
  };
  const base = h.tall * h.clear;
  const crown = h.tall - base;
  const crook = [u() * 6, u() * 6, 0.02 + 0.03 * u()] as const;
  let last = put(new Vector3(), -1);
  for (let y = h.step; y < h.tall * h.lead; y += h.step) {
    const s = y / h.tall;
    last = put(new Vector3(Math.sin(s * 5 + crook[0]) - Math.sin(crook[0]), 0, Math.cos(s * 4 + crook[1]) - Math.cos(crook[1])).multiplyScalar(h.tall * crook[2] * s).setY(y), last);
  }

  // Points of light, thicker toward the outside of the crown where the sun gets in.
  const light: { p: Vector3; near: number; far: number }[] = [];
  const lobes = [u() * 6, u() * 6];
  while (light.length < h.light) {
    const t = u();
    const wide = h.outline(t);
    if (u() > wide) continue;
    const a = u() * Math.PI * 2;
    const r = h.spread * wide * u() ** 0.42 * (1 + 0.14 * Math.sin(3 * a + lobes[0]!) + 0.1 * Math.sin(2 * a + lobes[1]! + t * 4));
    light.push({ p: new Vector3(Math.cos(a) * r, base + crown * t, Math.sin(a) * r), near: 0, far: Infinity });
  }
  const look = (first: number) => {
    for (const l of light)
      for (let i = first; i < at.length; i++) {
        if (at[i]!.y < base * 0.8) continue;
        const d = at[i]!.distanceToSquared(l.p);
        if (d < l.far) [l.far, l.near] = [d, i];
      }
  };
  look(0);
  const kill = h.near ** 2;
  for (let round = 0; round < 160 && light.length; round++) {
    if (round) yield;
    const pull = new Map<number, Vector3>();
    for (const l of light) {
      const way = l.p.clone().sub(at[l.near]!).normalize();
      const sum = pull.get(l.near);
      if (sum) sum.add(way);
      else pull.set(l.near, way);
    }
    const first = at.length;
    for (const [i, way] of pull) {
      if (kids[i]! > 3) continue;
      way.normalize().add(new Vector3((u() - 0.5) * 0.5, 0.12 + (u() - 0.5) * 0.3, (u() - 0.5) * 0.5));
      // New wood carries on the way its parent was going for a while.
      if (from[i]! >= 0) way.addScaledVector(at[i]!.clone().sub(at[from[i]!]!).normalize(), 0.35);
      put(at[i]!.clone().addScaledVector(way.normalize(), h.step), i);
    }
    if (at.length === first || at.length > 9000) break;
    look(first);
    for (let i = light.length - 1; i >= 0; i--) if (light[i]!.far < kill) light.splice(i, 1);
  }

  // Every node carries what its twigs add up to.
  const load = new Float64Array(at.length);
  const twigs = new Int32Array(at.length);
  for (let i = at.length - 1; i > 0; i--) {
    if (!kids[i]) [load[i], twigs[i]] = [1, 1];
    load[from[i]!]! += load[i]!;
    twigs[from[i]!]! += twigs[i]!;
  }
  const thick = (i: number) => load[i]! ** (1 / RULE);
  const foot = at.findIndex((p) => p.y > 1.3);
  const unit = h.dbh / 2 / thick(Math.max(foot, 1));
  const radius = (i: number) => Math.max(0.004, thick(i) * unit);
  const middle = new Vector3(0, base + crown * 0.42, 0);
  const lit = (p: Vector3) => {
    const t = Math.min(1, Math.max(0, (p.y - base) / crown));
    const out = Math.hypot(p.x, p.z) / (h.spread * Math.max(0.25, h.outline(t)));
    return Math.min(1, 0.22 + 0.5 * Math.min(1, out) ** 1.6 + 0.42 * t);
  };
  const wood: Grown["wood"] = [];
  const leaves: Grown["twigs"] = [];
  for (let i = 1; i < at.length; i++) {
    const p = from[i]!;
    // A limb leaves its parent at its own width.
    const ra = kids[p]! > 1 && radius(i) < radius(p) * 0.7 ? radius(i) * 1.15 : radius(p);
    const flare = 1 + 0.55 * Math.exp(-at[p]!.y * 2.6);
    wood.push({ a: at[p]!, b: at[i]!, ra: ra * flare, rb: radius(i) * (1 + 0.55 * Math.exp(-at[i]!.y * 2.6)), light: lit(at[i]!) });
    if (twigs[i]! > 5) continue;
    const dir = at[i]!.clone().sub(at[p]!).normalize();
    const n = kids[i] ? 1 : 2;
    for (let k = 0; k < n; k++) {
      const out = at[i]!.clone().sub(middle).normalize();
      const way = dir.clone().addScaledVector(out, 0.5).add(new Vector3((u() - 0.5) * 1.1, (u() - 0.3) * 0.9, (u() - 0.5) * 1.1)).normalize();
      leaves.push({ at: at[i]!.clone(), dir: way, size: h.step * (1.5 + 0.7 * u()), tint: h.tints[Math.floor(u() * h.tints.length)]!, light: lit(at[i]!) });
    }
  }
  return { wood, twigs: leaves };
}

/* ---------- The species ---------- */
const GREEN: [number, number, number][] = [[0.1, 0.15, 0.035], [0.13, 0.17, 0.04], [0.085, 0.125, 0.032]];
/** Sweetgum turns early and never all at once: green, gold, orange and wine red on one tree. */
const TURNING: [number, number, number][] = [[0.5, 0.25, 0.04], [0.55, 0.36, 0.06], [0.42, 0.1, 0.035], [0.22, 0.2, 0.045]];
export const sweetgum = (turned: boolean): Habit => ({
  tall: 14, dbh: 0.27, spread: 3.3, clear: 0.24, lead: 0.93, outline: (t) => Math.min(1, 0.55 + 1.6 * t) * (1 - t) ** 0.62 * 1.12 + 0.04,
  light: 760, near: 0.62, step: 0.36, leaf: "star", tints: turned ? TURNING : [...GREEN, [0.15, 0.15, 0.035]], bark: [0.17, 0.145, 0.12],
});
export const oak: Habit = {
  tall: 13, dbh: 0.38, spread: 5, clear: 0.22, lead: 0.5, outline: (t) => Math.sin(Math.PI * Math.min(1, 0.2 + 0.78 * t)) ** 0.6,
  light: 1050, near: 0.72, step: 0.42, leaf: "oak", tints: GREEN.map(([r, g, b]) => [r * 0.8, g * 0.78, b * 0.85]), bark: [0.14, 0.125, 0.11],
};
/** Many stems from one root, evergreen, about head high. */
export const myrtle: Habit = {
  tall: 2.1, dbh: 0.05, spread: 1.25, clear: 0.1, lead: 0.2, outline: (t) => Math.sin(Math.PI * Math.min(1, 0.24 + 0.72 * t)) ** 0.5,
  light: 260, near: 0.2, step: 0.13, leaf: "myrtle", tints: [[0.075, 0.1, 0.035], [0.1, 0.125, 0.04], [0.06, 0.085, 0.03]], bark: [0.2, 0.18, 0.155],
};

/* ---------- Leaves ---------- */
export const LEAVES: Leaf[] = ["star", "oak", "myrtle"];
/** One leafy twig of each kind, drawn from above, side by side. White is a fully lit leaf. */
export function leafPicture() {
  const S = 256;
  const canvas = document.createElement("canvas");
  canvas.width = S * LEAVES.length;
  canvas.height = S;
  const g = canvas.getContext("2d")!;
  const u = rng(41);
  LEAVES.forEach((kind, cell) => {
    g.save();
    g.beginPath();
    g.rect(cell * S, 0, S, S);
    g.clip();
    g.translate(cell * S + S / 2, S);
    g.lineCap = "round";
    g.strokeStyle = "rgb(120 95 70)";
    g.lineWidth = 3.4;
    g.beginPath();
    g.moveTo(0, 0);
    g.quadraticCurveTo(8, -S * 0.45, 0, -S * 0.82);
    g.stroke();
    const n = kind === "star" ? 13 : kind === "oak" ? 24 : 34;
    for (let i = 0; i < n; i++) {
      const t = 0.14 + 0.78 * (i / (n - 1));
      const side = i % 2 ? 1 : -1;
      const lean = side * (kind === "star" ? 1.05 : 0.8) * (1.15 - 0.75 * t) + (u() - 0.5) * 0.5;
      const stalk = kind === "star" ? 40 * (1.1 - 0.4 * t) : 9;
      const long = kind === "star" ? 27 + 9 * u() : kind === "oak" ? 46 + 14 * u() : 34 + 10 * u();
      const v = Math.round(150 + 95 * u());
      g.save();
      g.translate(Math.sin(t * 2) * 5, -S * 0.82 * t);
      g.rotate(lean);
      g.lineWidth = 1.6;
      g.beginPath();
      g.moveTo(0, 0);
      g.lineTo(0, -stalk);
      g.stroke();
      g.translate(0, -stalk);
      g.fillStyle = `rgb(${v} ${v} ${v})`;
      g.beginPath();
      if (kind === "star")
        // Five pointed lobes, like a star.
        for (let k = 0; k <= 10; k++) {
          const a = ((k - 5) / 5) * 2.35;
          const r = k % 2 ? long : long * 0.42;
          g.lineTo(Math.sin(a) * r, -Math.cos(a) * r - long * 0.2);
        }
      else {
        // Narrow at the stalk and widest near the tip.
        const w = long * (kind === "oak" ? 0.27 : 0.17);
        g.moveTo(0, 0);
        g.bezierCurveTo(w * 0.3, -long * 0.4, w * 1.5, -long * 0.75, 0, -long);
        g.bezierCurveTo(-w * 1.5, -long * 0.75, -w * 0.3, -long * 0.4, 0, 0);
      }
      g.closePath();
      g.fill();
      g.restore();
    }
    g.restore();
  });
  const t = new CanvasTexture(canvas);
  t.minFilter = LinearMipmapLinearFilter;
  t.magFilter = LinearFilter;
  return t;
}
export { frame };
