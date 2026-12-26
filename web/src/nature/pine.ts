/**
 * The shape of a loblolly pine. Branches come off the trunk in rings, two or three rings for each year's growth, each
 * ring three to five branches. They rise steeply near the top, level off lower down and turn up at their tips. Needles
 * stay on the last two or three years of wood, so the inside of the crown is bare. Below the live crown a plantation pine
 * keeps a ladder of dead branches. Everything is placed as a share of the tree, so one shape serves a tree as it grows,
 * while needles and bark keep their true size.
 */
import { BufferGeometry, Float32BufferAttribute, Quaternion, Uint16BufferAttribute, Uint32BufferAttribute, Vector3 } from "three";
import { finish, rng } from "../figures/lib";
import { COLS, frame, ROWS, SHOOT, SPRAY } from "./needles";

/** The crown's outline, the same curve the sway model uses: widest a third of the way up. */
export const reach = (t: number) => (t < 0.33 ? 0.62 + 0.38 * Math.sin(((t / 0.33) * Math.PI) / 2) : Math.max(0, (1 - t) / 0.67) ** 0.72);

/** Points on a crown: height as a share of the live crown, place around it in crown radii, and what is added in metres. */
class Parts {
  offset: number[] = [];
  place: number[] = [];
  /** Height share, how freely it moves, the branch it is on, and light reaching it. */
  about: number[] = [];
  normal: number[] = [];
  uv: number[] = [];
  index: number[] = [];
  get count() {
    return this.offset.length / 3;
  }
  geometry() {
    const g = new BufferGeometry();
    g.setAttribute("position", new Float32BufferAttribute(this.offset, 3));
    g.setAttribute("place", new Float32BufferAttribute(this.place, 3));
    g.setAttribute("about", new Float32BufferAttribute(this.about, 4));
    g.setAttribute("normal", new Float32BufferAttribute(this.normal, 3));
    g.setAttribute("uv", new Float32BufferAttribute(this.uv, 2));
    g.setIndex(this.count > 65535 ? new Uint32BufferAttribute(this.index, 1) : new Uint16BufferAttribute(this.index, 1));
    return g;
  }
}

interface Path {
  t: number;
  /** In crown radii. */
  points: Vector3[];
  /** In metres, for a crown two metres in radius. */
  thick: (s: number) => number;
  free: (s: number) => number;
  branch: number;
  light: (s: number) => number;
}
function tube(out: Parts, path: Path, sides: number) {
  const first = out.count;
  const { points } = path;
  let f = frame(points[1]!.clone().sub(points[0]!));
  points.forEach((p, i) => {
    const run = points[Math.min(i + 1, points.length - 1)]!.clone().sub(points[Math.max(i - 1, 0)]!).normalize();
    // Carry the ring along the branch without letting it spin.
    const q = new Quaternion().setFromUnitVectors(f.y, run);
    f = { x: f.x.clone().applyQuaternion(q), y: run, z: f.z.clone().applyQuaternion(q) };
    const s = i / (points.length - 1);
    for (let k = 0; k <= sides; k++) {
      const a = (k / sides) * Math.PI * 2;
      const n = f.x.clone().multiplyScalar(Math.cos(a)).addScaledVector(f.z, Math.sin(a));
      const r = path.thick(s);
      out.offset.push(n.x * r, n.y * r, n.z * r);
      out.place.push(p.x, p.y, p.z);
      out.about.push(path.t, path.free(s), path.branch, path.light(s));
      out.normal.push(n.x, n.y, n.z);
      out.uv.push(k / sides, s);
    }
    if (i)
      for (let k = 0; k < sides; k++) {
        const a = first + (i - 1) * (sides + 1) + k;
        out.index.push(a, a + sides + 1, a + 1, a + 1, a + sides + 1, a + sides + 2);
      }
  });
}

/** A flat card showing one cell of the needle texture. `y` runs along the shoot. */
function card(out: Parts, t: number, place: Vector3, middle: Vector3, x: Vector3, y: Vector3, size: number, cell: [number, number], flip: boolean, free: number, branch: number, light: number, face: Vector3) {
  const first = out.count;
  for (const [cx, cy] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) {
    out.offset.push(...middle.clone().addScaledVector(x, (cx * size) / 2).addScaledVector(y, (cy * size) / 2).toArray());
    out.place.push(place.x, place.y, place.z);
    out.about.push(t, free, branch, light);
    out.normal.push(face.x, face.y, face.z);
    const u = (flip ? -cx : cx) * 0.5 + 0.5;
    // Half a texel is kept back so neighbouring cells never bleed in.
    out.uv.push((cell[0] + 0.004 + u * 0.992) / COLS, (cell[1] + 0.004 + (cy * 0.5 + 0.5) * 0.992) / ROWS);
  }
  out.index.push(first, first + 1, first + 2, first, first + 2, first + 3);
}

export interface Shape {
  wood: BufferGeometry;
  leaf: BufferGeometry;
  branches: number;
  shoots: number;
}
/** How closely a tree is drawn: 2 has every shoot, for trees you can walk up to, 1 shares shoots, and 0 is for the back rows. */
export type Grade = 0 | 1 | 2;

/** Hangs one shoot, or a spray of them, on a tree: cards that cross where it leaves the wood. */
function hang(leaf: Parts, u: () => number, grade: Grade, t: number, place: Vector3, dir: Vector3, free: number, branch: number, light: number) {
  const fine = grade === 2;
  const f = frame(dir);
  const spin = u() * Math.PI;
  const x = f.x.clone().multiplyScalar(Math.cos(spin)).addScaledVector(f.z, Math.sin(spin));
  const z = new Vector3().crossVectors(x, f.y);
  const cell = Math.floor(u() * COLS);
  const size = (fine ? SHOOT : grade ? SPRAY : SPRAY * 1.3) * (0.86 + 0.26 * u());
  const row = fine ? 0 : 2;
  // Light falls on a shoot as part of the crown, so cards share a direction that points out of it.
  const face = new Vector3(place.x, 0.35 + 0.5 * t, place.z).normalize().lerp(dir, 0.35).normalize();
  const middle = f.y.clone().multiplyScalar(size * (fine ? 0.3 : 0.12));
  card(leaf, t, place, middle, x, f.y, size, [cell, row], u() < 0.5, free, branch, light, face);
  if (grade) card(leaf, t, place, middle, z, f.y, size, [(cell + 1) % COLS, row], u() < 0.5, free, branch, light, face);
  card(leaf, t, place, middle.clone().multiplyScalar(1.25), x, z, size, [cell, row + 1], false, free, branch, light, face);
}

/**
 * A young loblolly with room around it, up to about six metres tall. It has grown for only a few years, so its rings of
 * branches stand well apart and the stem shows between them. The branches sweep upward. Needles still cover most of their
 * length and the top of the stem, and the leader stands clear above the last ring. Every shoot is drawn at its true size.
 */
export function sapling(seed: number, sides: number): Shape {
  const u = rng(seed * 977 + 5);
  const wood = new Parts();
  const leaf = new Parts();
  let branch = 0;
  let shoots = 0;
  const tuft = (t: number, place: Vector3, dir: Vector3, free: number, light: number) => {
    shoots++;
    hang(leaf, u, 2, t, place, dir, free, branch, light);
  };
  const sunny = u() * Math.PI * 2;
  let turn = u() * 6;
  for (let t = 0.02 + 0.03 * u(); t < 0.84; t += (0.085 + 0.05 * u()) * (1 - 0.3 * t)) {
    turn += 0.9 + u();
    const n = 3 + Math.floor(u() * 2.6);
    for (let k = 0; k < n; k++) {
      if (u() < 0.08) continue;
      branch++;
      const a = turn + (k / n) * Math.PI * 2 + (u() - 0.5) * 0.7;
      // Widest a little above the ground, then a long taper to the leader.
      const full = t < 0.15 ? 0.78 + 1.47 * t : ((1 - t) / 0.85) ** 0.85;
      const long = full * (0.62 + 0.46 * u()) * (1 + 0.14 * Math.cos(a - sunny));
      const rise = 1 / Math.tan(1.27 - 0.72 * t + (u() - 0.5) * 0.2);
      const swerve = (u() - 0.5) * 0.4;
      const at = (s: number) => {
        const b = a + swerve * s * s;
        return new Vector3(Math.cos(b) * long * s, long * (rise * s - 0.2 * (1 - t) * s * s + 0.3 * s ** 3), Math.sin(b) * long * s);
      };
      const ahead = (s: number) => at(Math.min(1, s + 0.04)).sub(at(s - 0.04)).normalize();
      const light = (s: number) => Math.min(1, 0.32 + 0.5 * s + 0.3 * t);
      const width = 0.005 + 0.013 * long;
      tube(wood, { t, points: [0, 0.25, 0.5, 0.75, 1].map(at), thick: (s) => width * (1 - 0.72 * s), free: (s) => s * s * long, branch, light }, sides);
      // Last year's wood and this year's carry needles, so shoots follow each other out along the branch.
      const along = Math.max(1, Math.round(4.4 * long));
      for (let i = 0; i < along; i++) {
        const s = 1 - (0.72 * i) / along;
        tuft(t, at(s), ahead(s).lerp(new Vector3(0, 1, 0), i ? 0.06 : 0.2).normalize(), s * s * long, light(s));
      }
      const twigs = Math.round(4.6 * long * (0.7 + 0.6 * u()));
      for (let i = 0; i < twigs; i++) {
        const s = 0.32 + 0.56 * ((i + 0.7 * u()) / twigs);
        const root = at(s);
        const run = ahead(s);
        const f = frame(run);
        const side = (i % 2 ? 1 : -1) * (0.6 + 0.35 * u());
        const way = run.multiplyScalar(Math.cos(side)).addScaledVector(f.x, Math.sin(side)).add(new Vector3(0, 0.15 + 0.3 * u(), 0)).normalize();
        const l = long * (1.12 - s) * (0.3 + 0.25 * u());
        const tip = root.clone().addScaledVector(way, l);
        tube(wood, { t, points: [root, tip], thick: (v) => (0.003 + 0.005 * l) * (1 - 0.4 * v), free: () => s * s * long, branch, light: () => light(s) }, 3);
        tuft(t, tip, way.clone().lerp(new Vector3(0, 1, 0), 0.15).normalize(), s * s * long, light(s));
        if (l > 0.24) tuft(t, root.clone().addScaledVector(way, l * 0.45), way, s * s * long, light(s) * 0.9);
      }
    }
  }
  // The stem keeps its needles for two years as well: a few shoots' worth beside it, then the leader.
  branch++;
  for (let t = 0.5; t < 0.99; t += 0.055 + 0.02 * u()) {
    const a = u() * Math.PI * 2;
    const tilt = Math.max(0.03, 0.55 * (1 - t) ** 0.5);
    tuft(t, new Vector3(), new Vector3(Math.cos(a) * tilt, 1, Math.sin(a) * tilt).normalize(), 0, Math.min(1, 0.5 + 0.5 * t));
  }
  return { wood: wood.geometry(), leaf: leaf.geometry(), branches: branch, shoots };
}

export function pine(seed: number, grade: Grade): Shape {
  return finish(growPine(seed, grade));
}
/** `pine` in steps, one for each ring of live branches: the finest tree took about 70 ms at phone size with the
 *  processor slowed four times. */
export function* growPine(seed: number, grade: Grade): Generator<void, Shape> {
  const fine = grade === 2;
  const u = rng(seed);
  const wood = new Parts();
  const leaf = new Parts();
  let branch = 0;
  let shoots = 0;
  const lean = u() * Math.PI * 2;
  const turnOf = (a: number, tilt: number) => new Vector3(Math.cos(a) * Math.sin(tilt), Math.cos(tilt), Math.sin(a) * Math.sin(tilt));

  const tuft = (t: number, place: Vector3, dir: Vector3, free: number, light: number) => {
    shoots++;
    hang(leaf, u, grade, t, place, dir, free, branch, light);
  };

  // The leader and the rings of live branches.
  const rings: { t: number; n: number }[] = [];
  for (let t = 0.0; t < 0.985; t += (0.043 + 0.026 * u()) * (1 - 0.45 * t)) rings.push({ t, n: 3 + Math.floor(u() * 2.4) });
  let turn = u() * 6;
  for (const ring of rings) {
    if (ring !== rings[0]) yield;
    turn += 0.9 + u();
    for (let k = 0; k < ring.n; k++) {
      if (u() < 0.06) continue;
      branch++;
      const t = ring.t + 0.01 * (u() - 0.5);
      const a = turn + (k / ring.n) * Math.PI * 2 + (u() - 0.5) * 0.6;
      // Neighbours and chance make some branches longer than others, and one side of the crown fuller.
      const long = reach(t) * (0.72 + 0.36 * u()) * (1 + 0.13 * Math.cos(a - lean));
      const tilt = 0.55 + 0.95 * (1 - t) ** 0.8 + (u() - 0.5) * 0.16;
      const rise = 1 / Math.tan(Math.max(0.35, tilt));
      const sag = 0.1 + 0.32 * (1 - t);
      const swerve = (u() - 0.5) * 0.35;
      const at = (s: number) => {
        const r = long * s;
        const b = a + swerve * s * s;
        return new Vector3(Math.cos(b) * r, long * (rise * s - sag * s * s + 0.3 * s ** 4), Math.sin(b) * r);
      };
      const steps = fine ? 7 : grade ? 4 : 2;
      const width = 0.007 + 0.021 * long * (1.15 - 0.5 * t);
      const light = (s: number) => Math.min(1, 0.3 + 0.7 * s * (0.5 + 0.5 * t) + 0.35 * t);
      tube(wood, { t, points: Array.from({ length: steps + 1 }, (_, i) => at(i / steps)), thick: (s) => width * (1 - 0.78 * s), free: (s) => s * s * long, branch, light }, fine ? 5 : grade ? 3 : 2);
      // Side branches leave the outer part of the branch, left and right in turn, and carry the needles.
      const n = Math.max(1, Math.round((fine ? 13 : grade ? 5 : 4.2) * long * (0.8 + 0.4 * u())));
      for (let i = 0; i <= n; i++) {
        const s = i === n ? 1 : 0.34 + 0.62 * ((i + 0.6 * u()) / n);
        const root = at(s);
        const ahead = at(Math.min(1, s + 0.04)).sub(at(s - 0.04)).normalize();
        if (i === n) {
          tuft(t, root, ahead.lerp(new Vector3(0, 1, 0), 0.25).normalize(), long, light(1));
          continue;
        }
        const f = frame(ahead);
        const side = (i % 2 ? 1 : -1) * (0.7 + 0.35 * u());
        const way = ahead
          .clone()
          .multiplyScalar(Math.cos(side))
          .addScaledVector(f.x, Math.sin(side))
          .addScaledVector(new Vector3(0, 1, 0), 0.12 + 0.3 * u())
          .normalize();
        const l = Math.max(0.05, 0.42 * long * (1.08 - s) + 0.05) * (0.7 + 0.6 * u());
        const tip = (v: number) => root.clone().addScaledVector(way, l * v).add(new Vector3(0, 0.12 * l * v * v, 0));
        if (fine) tube(wood, { t, points: [root, tip(0.5), tip(1)], thick: (v) => (0.0035 + 0.006 * l) * (1 - 0.4 * v), free: () => s * s * long, branch, light: () => light(s) }, 3);
        const each = fine ? 1 + Math.floor(l * 11 + u()) : 1;
        for (let j = 0; j < each; j++) {
          const v = j === 0 ? 1 : 1 - (j / each) * 0.85;
          const b = u() * Math.PI * 2;
          const dir = j === 0 ? way.clone() : way.clone().addScaledVector(turnOf(b, 1.2), 0.75);
          tuft(t, tip(v), dir.lerp(new Vector3(0, 1, 0), 0.22 + 0.12 * u()).normalize(), s * s * long, light(s) * (0.8 + 0.2 * v));
        }
      }
    }
  }
  // The leader: this year's growth stands straight up with a ring of young shoots below it.
  tuft(0.992, new Vector3(), new Vector3(0, 1, 0), 0, 1);
  for (let k = 0; k < (fine ? 5 : 2); k++) tuft(0.972 + 0.008 * u(), new Vector3(), turnOf(k * 1.3 + u(), 0.75), 0, 1);

  // Dead branches below the crown, dry, grey, sagging and mostly snapped short.
  const dead = [5, 14, 34][grade]!;
  for (let k = 0; k < dead; k++) {
    branch++;
    const t = -0.02 - 1.15 * u() ** 1.25;
    const a = u() * Math.PI * 2;
    const long = (0.12 + 0.5 * u() ** 2) * (1 + 0.5 * t);
    if (long < 0.05) continue;
    const drop = 0.1 + 0.5 * u();
    const kink = (u() - 0.5) * 0.4;
    const at = (s: number) => new Vector3(Math.cos(a + kink * s) * long * s, long * (0.12 * s - drop * s * s), Math.sin(a + kink * s) * long * s);
    const w = 0.004 + 0.016 * long;
    tube(wood, { t, points: [0, 0.35, 0.7, 1].map(at), thick: (s) => w * (1 - 0.6 * s), free: () => 0, branch: -branch, light: () => 0.55 }, fine ? 4 : 3);
    if (fine && long > 0.25)
      for (let j = 0; j < 3; j++) {
        const s = 0.35 + 0.2 * j;
        const root = at(s);
        const b = a + (j % 2 ? 0.9 : -0.9);
        tube(wood, { t, points: [root, root.clone().add(new Vector3(Math.cos(b), -0.35, Math.sin(b)).multiplyScalar(long * 0.3))], thick: (v) => 0.003 * (1 - 0.5 * v), free: () => 0, branch: -branch, light: () => 0.55 }, 3);
      }
  }
  return { wood: wood.geometry(), leaf: leaf.geometry(), branches: branch, shoots };
}

/** A trunk one unit tall: rings closer together at the foot, where it flares into the roots. */
export function trunk(sides: number, rings: number) {
  const place: number[] = [];
  const index: number[] = [];
  for (let i = 0; i <= rings; i++) {
    const s = (i / rings) ** 1.5;
    for (let k = 0; k <= sides; k++) place.push((k / sides) * Math.PI * 2, s, 0);
    if (i)
      for (let k = 0; k < sides; k++) {
        const a = (i - 1) * (sides + 1) + k;
        index.push(a, a + sides + 1, a + 1, a + 1, a + sides + 1, a + sides + 2);
      }
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new Float32BufferAttribute(place, 3));
  g.setIndex(index);
  return g;
}
