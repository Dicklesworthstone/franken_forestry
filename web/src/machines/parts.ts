/**
 * Shapes for building machines: turned parts, castings, plates, pipes and gears cut from FrankenSim's tooth outlines.
 * A machine's x axis points forward, y up and z to its right. Lengths are metres.
 */
import { BufferAttribute, BufferGeometry, Color, Matrix4, ShapeUtils, Vector2, Vector3 } from "three";
// Moves shapes' points on their arrays, for everything built from parts and kits.
import "../figures/fast";

export type Point = [number, number];
/** How a surface looks. `grain` roughens it like a casting, `glow` is light it gives off. */
export interface Finish {
  colour: string;
  rough: number;
  metal: number;
  grain?: number;
  glow?: number;
}
const finish = (colour: string, rough: number, metal: number, grain = 0, glow = 0): Finish => ({ colour, rough, metal, grain, glow });
export const paint = (colour: string) => finish(colour, 0.26, 0);
export const CAST = finish("#5d6468", 0.62, 0.55, 0.7);
export const BLOCK = finish("#6d7479", 0.55, 0.35, 0.6);
export const ALLOY = finish("#a8aeb2", 0.42, 0.8, 0.5);
export const GROUND = finish("#cdd2d5", 0.22, 1);
export const STEEL = finish("#8d9398", 0.36, 0.95, 0.1);
export const FRAME = finish("#1d1f21", 0.5, 0.25, 0.15);
export const BLACK = finish("#121314", 0.7, 0.1, 0.2);
export const RUBBER = finish("#141516", 0.93, 0, 0.6);
export const CHROME = finish("#e9edef", 0.07, 1);
export const BRASS = finish("#c49a4a", 0.34, 0.9);
export const LINING = finish("#6b5a48", 0.9, 0, 0.9);
/** Museums paint the faces of a cut casting red, so nobody takes the opening for part of the machine. */
export const CUT = finish("#b23a24", 0.55, 0);

const TAU = Math.PI * 2;

/** The share of a shape's sides that gets built. Machines seen from the air need fewer, and none of their bolts. */
let detail = 1;
/** Sets how far away the shapes built next will be seen from. Set it back to 1 before anything waits. */
export const seenFrom = (share = 1) => void (detail = share);
const sides = (n: number, least: number) => (detail === 1 ? n : Math.max(Math.min(n, least), Math.round(n * detail)));

/* ---------- Triangles ---------- */

class Soup {
  p: number[] = [];
  n: number[] = [];
  /** Every model on the page is made of these, so nothing new is made per triangle. */
  tri(a: number[], b: number[], c: number[], na?: number[], nb?: number[], nc?: number[]) {
    const ux = b[0]! - a[0]!;
    const uy = b[1]! - a[1]!;
    const uz = b[2]! - a[2]!;
    const vx = c[0]! - a[0]!;
    const vy = c[1]! - a[1]!;
    const vz = c[2]! - a[2]!;
    const n0 = uy * vz - uz * vy;
    const n1 = uz * vx - ux * vz;
    const n2 = ux * vy - uy * vx;
    // When the caller knows which way is out, the triangle is wound to match.
    if (na && n0 * na[0]! + n1 * na[1]! + n2 * na[2]! < 0) {
      this.p.push(a[0]!, a[1]!, a[2]!, c[0]!, c[1]!, c[2]!, b[0]!, b[1]!, b[2]!);
      this.facing(na, nc ?? na, nb ?? na);
      return;
    }
    this.p.push(a[0]!, a[1]!, a[2]!, b[0]!, b[1]!, b[2]!, c[0]!, c[1]!, c[2]!);
    if (na) this.facing(na, nb ?? na, nc ?? na);
    else {
      const l = Math.hypot(n0, n1, n2) || 1;
      for (let i = 0; i < 3; i++) this.n.push(n0 / l, n1 / l, n2 / l);
    }
  }
  /** Copies the three corners' given normals, element by element. */
  private facing(x: number[], y: number[], z: number[]) {
    for (let i = 0; i < x.length; i++) this.n.push(x[i]!);
    for (let i = 0; i < y.length; i++) this.n.push(y[i]!);
    for (let i = 0; i < z.length; i++) this.n.push(z[i]!);
  }
  quad(a: number[], b: number[], c: number[], d: number[], na?: number[], nb?: number[], nc?: number[], nd?: number[]) {
    this.tri(a, b, c, na, nb, nc);
    this.tri(a, c, d, na, nc, nd);
  }
  done() {
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(this.p), 3));
    g.setAttribute("normal", new BufferAttribute(new Float32Array(this.n), 3));
    return g;
  }
}

/** A box about the origin with its edges taken off. */
export function box(w: number, h: number, d: number, c = Math.min(w, h, d) * 0.12) {
  const s = new Soup();
  if (detail < 1) c = 0;
  const [x, y, z] = [w / 2, h / 2, d / 2];
  const [a, b, e] = [x - c, y - c, z - c];
  const side = [1, -1] as const;
  const face = (pts: number[][], out: number[]) => {
    const [p, q, r] = pts as [number[], number[], number[]];
    const n = new Vector3(q[0]! - p[0]!, q[1]! - p[1]!, q[2]! - p[2]!).cross(new Vector3(r[0]! - p[0]!, r[1]! - p[1]!, r[2]! - p[2]!));
    const o = n.dot(new Vector3(...(out as [number, number, number]))) > 0 ? pts : [...pts].reverse();
    for (let i = 1; i < o.length - 1; i++) s.tri(o[0]!, o[i]!, o[i + 1]!);
  };
  for (const i of side) {
    face([[i * x, b, e], [i * x, -b, e], [i * x, -b, -e], [i * x, b, -e]], [i, 0, 0]);
    face([[a, i * y, e], [-a, i * y, e], [-a, i * y, -e], [a, i * y, -e]], [0, i, 0]);
    face([[a, b, i * z], [-a, b, i * z], [-a, -b, i * z], [a, -b, i * z]], [0, 0, i]);
    if (!c) continue;
    for (const j of side) {
      face([[i * x, j * b, e], [i * x, j * b, -e], [i * a, j * y, -e], [i * a, j * y, e]], [i, j, 0]);
      face([[i * x, b, j * e], [i * x, -b, j * e], [i * a, -b, j * z], [i * a, b, j * z]], [i, 0, j]);
      face([[a, i * y, j * e], [-a, i * y, j * e], [-a, i * b, j * z], [a, i * b, j * z]], [0, i, j]);
      for (const k of side) face([[i * x, j * b, k * e], [i * a, j * y, k * e], [i * a, j * b, k * z]], [i, j, k]);
    }
  }
  return s.done();
}

/** Turns a closed outline of [x, radius] points about the x axis, from one angle to another. An angle of zero points
 * along +z and a quarter turn points up. Corners sharper than about 35 degrees stay sharp. */
export function turned(outline: Point[], seg = 40, from = 0, to = TAU) {
  const s = new Soup();
  seg = sides(seg, 7);
  const n = outline.length;
  const area = outline.reduce((t, [x, r], i) => t + x * outline[(i + 1) % n]![1] - outline[(i + 1) % n]![0] * r, 0);
  const line = area > 0 ? outline : [...outline].reverse();
  const edge = line.map(([x, r], i) => {
    const [u, v] = line[(i + 1) % n]!;
    const l = Math.hypot(u - x, v - r) || 1;
    return [(v - r) / l, -(u - x) / l] as Point;
  });
  const at = (i: number, j: number): Point => {
    // The normal of edge i at its end j, blended with its neighbour when the corner is soft.
    const e = edge[i]!;
    const o = edge[(i + (j ? 1 : n - 1)) % n]!;
    if (e[0] * o[0] + e[1] * o[1] < 0.82) return e;
    const l = Math.hypot(e[0] + o[0], e[1] + o[1]);
    return [(e[0] + o[0]) / l, (e[1] + o[1]) / l];
  };
  for (let i = 0; i < n; i++) {
    const [a, b] = [line[i]!, line[(i + 1) % n]!];
    if (a[1] < 1e-6 && b[1] < 1e-6) continue;
    const [na, nb] = [at(i, 0), at(i, 1)];
    for (let k = 0; k < seg; k++) {
      const [t, u] = [from + ((to - from) * k) / seg, from + ((to - from) * (k + 1)) / seg];
      const p = (q: Point, w: number) => [q[0], q[1] * Math.sin(w), q[1] * Math.cos(w)];
      s.quad(p(a, t), p(b, t), p(b, u), p(a, u), p(na, t), p(nb, t), p(nb, u), p(na, u));
    }
  }
  return s.done();
}
/** The two faces left where a turned part is cut open at these angles. */
export function cutFaces(outline: Point[], from: number, to: number) {
  const s = new Soup();
  const flat = outline.map(([x, r]) => new Vector2(x, r));
  for (const [w, sign] of [[from, 1], [to, -1]] as const)
    for (const t of ShapeUtils.triangulateShape(flat, [])) {
      const n = [0, -Math.cos(w) * sign, Math.sin(w) * sign];
      const [a, b, c] = t.map((i) => [flat[i]!.x, flat[i]!.y * Math.sin(w), flat[i]!.y * Math.cos(w)]) as [number[], number[], number[]];
      s.tri(a, b, c, n);
      s.tri(a, c, b, n);
    }
  return s.done();
}
/** A plain round bar along x. */
export const bar = (x0: number, x1: number, r: number, seg = 24, chamfer = Math.min(r * 0.12, 0.004)) =>
  turned([[x0, 0], [x0, r - chamfer], [x0 + chamfer, r], [x1 - chamfer, r], [x1, r - chamfer], [x1, 0]], seg);
/** A bar with a hole through it. */
export const ring = (x0: number, x1: number, r: number, bore: number, seg = 32, chamfer = Math.min((r - bore) * 0.15, 0.003)) =>
  turned([[x0, bore], [x0, r - chamfer], [x0 + chamfer, r], [x1 - chamfer, r], [x1, r - chamfer], [x1, bore]], seg);

/** A plate cut to an outline of [z, y] points and given a thickness along x. Holes are outlines too. */
export function plate(outline: Point[], x0: number, x1: number, holes: Point[][] = [], soft = 0.82) {
  const s = new Soup();
  const wind = (o: Point[], want: number) => (Math.sign(ShapeUtils.area(o.map(([z, y]) => new Vector2(z, y)))) === want ? o : [...o].reverse());
  const outer = wind(outline, 1);
  const inner = holes.map((h) => wind(h, -1));
  const all = [outer, ...inner].flat();
  const v = (o: Point[]) => o.map(([z, y]) => new Vector2(z, y));
  for (const [a, b, c] of ShapeUtils.triangulateShape(v(outer), inner.map(v)) as [number, number, number][]) {
    const p = (i: number, x: number) => [x, all[i]![1], all[i]![0]];
    // Counterclockwise in (z, y) faces -x.
    s.tri(p(a, x0), p(b, x0), p(c, x0), [-1, 0, 0]);
    s.tri(p(a, x1), p(c, x1), p(b, x1), [1, 0, 0]);
  }
  for (const o of [outer, ...inner]) {
    const n = o.length;
    const edge = o.map(([z, y], i) => {
      const [w, u] = o[(i + 1) % n]!;
      const l = Math.hypot(w - z, u - y) || 1;
      return [(u - y) / l, -(w - z) / l] as Point;
    });
    const at = (i: number, j: number) => {
      const e = edge[i]!;
      const f = edge[(i + (j ? 1 : n - 1)) % n]!;
      const k = e[0] * f[0] + e[1] * f[1] < soft ? e : ([e[0] + f[0], e[1] + f[1]] as Point);
      const l = Math.hypot(k[0], k[1]) || 1;
      return [0, k[1] / l, k[0] / l];
    };
    for (let i = 0; i < n; i++) {
      const [a, b] = [o[i]!, o[(i + 1) % n]!];
      const [na, nb] = [at(i, 0), at(i, 1)];
      s.quad([x0, a[1], a[0]], [x1, a[1], a[0]], [x1, b[1], b[0]], [x0, b[1], b[0]], na, na, nb, nb);
    }
  }
  return s.done();
}
export const circle = (r: number, n = 24, z = 0, y = 0): Point[] => Array.from({ length: n }, (_, i) => [z + r * Math.cos((i / n) * TAU), y + r * Math.sin((i / n) * TAU)]);

/** A round pipe along a line of points. */
export function pipe(points: Vector3[], r: number | ((t: number) => number), seg = 10, ends = true) {
  const s = new Soup();
  seg = sides(seg, 5);
  const n = points.length;
  const size = typeof r === "number" ? () => r : r;
  let side = new Vector3(0, 1, 0);
  const rings = points.map((p, i) => {
    const way = points[Math.min(n - 1, i + 1)]!.clone().sub(points[Math.max(0, i - 1)]!).normalize();
    if (Math.abs(way.dot(side)) > 0.95) side = Math.abs(way.y) < 0.9 ? new Vector3(0, 1, 0) : new Vector3(0, 0, 1);
    side = side.clone().addScaledVector(way, -side.dot(way)).normalize();
    const other = way.clone().cross(side);
    const w = size(i / (n - 1));
    return Array.from({ length: seg }, (_, k) => {
      const a = (k / seg) * TAU;
      const out = side.clone().multiplyScalar(Math.cos(a)).addScaledVector(other, Math.sin(a));
      return [p.clone().addScaledVector(out, w).toArray(), out.toArray()] as [number[], number[]];
    });
  });
  for (let i = 0; i < n - 1; i++)
    for (let k = 0; k < seg; k++) {
      const [a, b, c, d] = [rings[i]![k]!, rings[i + 1]![k]!, rings[i + 1]![(k + 1) % seg]!, rings[i]![(k + 1) % seg]!];
      s.quad(a[0], d[0], c[0], b[0], a[1], d[1], c[1], b[1]);
    }
  if (ends)
    for (const [i, flip] of [[0, false], [n - 1, true]] as const) {
      const mid = points[i]!.toArray();
      for (let k = 0; k < seg; k++) {
        const [a, b] = [rings[i]![k]![0], rings[i]![(k + 1) % seg]![0]];
        if (flip) s.tri(mid, a, b);
        else s.tri(mid, b, a);
      }
    }
  return s.done();
}

/** Skin over a row of cross-sections with the same number of points, each a loop of [z, y] at its own x. */
export const skin = (loops: { x: number; loop: Point[] }[], ends = true, soft = 0.75) => loft(loops.map(({ x, loop }) => loop.map(([z, y]) => new Vector3(x, y, z))), ends, soft);
/** Skin over a row of loops anywhere in space. Each has the same number of points and goes round the same way, from +z
 * toward +y when the row runs along +x. */
export function loft(p: Vector3[][], ends = true, soft = 0.75) {
  const s = new Soup();
  const m = p[0]!.length;
  const face = (i: number, k: number) => {
    // Which way is out follows from the way the loops go round.
    const [a, b, c, d] = [p[i]![k]!, p[i + 1]![k]!, p[i + 1]![(k + 1) % m]!, p[i]![(k + 1) % m]!];
    return c.clone().sub(a).cross(d.clone().sub(b)).normalize();
  };
  const n = p.slice(1).map((_, i) => Array.from({ length: m }, (_, k) => face(i, k)));
  const normal = (i: number, k: number, di: number, dk: number) => {
    const own = n[i]![k]!;
    const sum = own.clone();
    for (const [u, v] of [[di, 0], [0, dk], [di, dk]] as const) {
      const f = n[i + u]?.[(k + v + m) % m];
      if (f && f.dot(own) > soft) sum.add(f);
    }
    return sum.normalize().toArray();
  };
  for (let i = 0; i < p.length - 1; i++)
    for (let k = 0; k < m; k++) {
      const l = (k + 1) % m;
      s.quad(p[i]![k]!.toArray(), p[i + 1]![k]!.toArray(), p[i + 1]![l]!.toArray(), p[i]![l]!.toArray(), normal(i, k, -1, -1), normal(i, k, 1, -1), normal(i, k, 1, 1), normal(i, k, -1, 1));
    }
  if (ends)
    for (const [i, flip] of [[0, true], [p.length - 1, false]] as const) {
      // Flatten the end along its own plane before cutting it into triangles.
      const o = p[i]![0]!;
      const n = new Vector3();
      for (let k = 1; k < m - 1; k++) n.add(p[i]![k]!.clone().sub(o).cross(p[i]![k + 1]!.clone().sub(o)));
      const u = new Vector3(0, 1, 0).cross(n).lengthSq() > 1e-12 * n.lengthSq() ? new Vector3(0, 1, 0) : new Vector3(1, 0, 0);
      const right = u.cross(n.normalize()).normalize();
      const up = n.clone().cross(right);
      for (const [a, b, c] of ShapeUtils.triangulateShape(p[i]!.map((v) => new Vector2(v.dot(right), v.dot(up))), []) as [number, number, number][]) {
        const q = [a, b, c].map((j): number[] => p[i]![j]!.toArray()) as [number[], number[], number[]];
        // The two ends look opposite ways.
        const way = flip ? p[0]![0]!.clone().sub(p[1]![0]!) : p[p.length - 1]![0]!.clone().sub(p[p.length - 2]![0]!);
        const out = (Math.sign(way.dot(n)) || 1) as 1 | -1;
        s.tri(q[0], q[1], q[2], [n.x * out, n.y * out, n.z * out]);
      }
    }
  return s.done();
}
/** A loop round a rectangle with rounded corners, from its middle. */
export function rounded(w: number, h: number, r: number, z = 0, y = 0, n = 5): Point[] {
  const out: Point[] = [];
  for (const [cz, cy, a] of [[1, 1, 0], [-1, 1, 1], [-1, -1, 2], [1, -1, 3]] as const)
    for (let i = 0; i <= n; i++) {
      const t = (a + i / n) * (Math.PI / 2);
      out.push([z + cz * (w / 2 - r) + r * Math.cos(t), y + cy * (h / 2 - r) + r * Math.sin(t)]);
    }
  return out;
}

/* ---------- Gears ---------- */

/** Cuts teeth. `outline` is one tooth centred on angle zero, or one gap for a ring gear, as FrankenSim gives it. */
export type Cutter = (teeth: number, module: number, shift: number, o?: { internal?: boolean; pressure?: number; steps?: number }) => Point[];

const spun = (tooth: Point[], teeth: number, twist = 0): Point[] =>
  Array.from({ length: teeth }, (_, k) => {
    const a = (k / teeth) * TAU + twist;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    return tooth.map(([x, y]) => [x * c - y * s, x * s + y * c] as Point);
  }).flat();

/** A spur or helical gear along x with a bore. Its tooth zero points along +z at angle zero, and it turns the way the
 * page turns shafts. `lean` is how far the teeth twist, in radians, from one face to the other. */
export function gear(tooth: Point[], teeth: number, x0: number, x1: number, bore: number, lean = 0) {
  const s = new Soup();
  const layers = lean ? 4 : 1;
  const loops = Array.from({ length: layers + 1 }, (_, i) => spun(tooth, teeth, (lean * i) / layers));
  const n = loops[0]!.length;
  const edges = loops.map((o) =>
    o.map(([z, y], i) => {
      const [w, u] = o[(i + 1) % n]!;
      const l = Math.hypot(w - z, u - y) || 1;
      return [(u - y) / l, -(w - z) / l] as Point;
    }),
  );
  const at = (j: number, i: number, next: boolean) => {
    const e = edges[j]![i]!;
    const f = edges[j]![(i + (next ? 1 : n - 1)) % n]!;
    const k = e[0] * f[0] + e[1] * f[1] < 0.8 ? e : ([e[0] + f[0], e[1] + f[1]] as Point);
    const l = Math.hypot(k[0], k[1]) || 1;
    return [0, k[1] / l, k[0] / l];
  };
  for (let j = 0; j < layers; j++) {
    const [xa, xb] = [x0 + ((x1 - x0) * j) / layers, x0 + ((x1 - x0) * (j + 1)) / layers];
    const [p, q] = [loops[j]!, loops[j + 1]!];
    for (let i = 0; i < n; i++) {
      const k = (i + 1) % n;
      s.quad([xa, p[i]![1], p[i]![0]], [xb, q[i]![1], q[i]![0]], [xb, q[k]![1], q[k]![0]], [xa, p[k]![1], p[k]![0]], at(j, i, false), at(j + 1, i, false), at(j + 1, i, true), at(j, i, true));
    }
  }
  for (const [x, o, sign] of [[x0, loops[0]!, -1], [x1, loops[layers]!, 1]] as const)
    for (let i = 0; i < n; i++) {
      const [a, b] = [o[i]!, o[(i + 1) % n]!];
      const inner = ([z, y]: Point) => {
        const r = Math.hypot(z, y);
        return [x, (y / r) * bore, (z / r) * bore];
      };
      const [p, q, u, v] = [[x, a[1], a[0]], [x, b[1], b[0]], inner(b), inner(a)];
      if (sign < 0) s.quad(p, q, u, v, [-1, 0, 0]);
      else s.quad(p, v, u, q, [1, 0, 0]);
    }
  const seg = Math.max(18, Math.min(48, teeth));
  for (let k = 0; k < seg; k++) {
    const [t, u] = [(k / seg) * TAU, ((k + 1) / seg) * TAU];
    const p = (x: number, w: number) => [x, bore * Math.sin(w), bore * Math.cos(w)];
    const m = (w: number) => [0, -Math.sin(w), -Math.cos(w)];
    s.quad(p(x0, t), p(x0, u), p(x1, u), p(x1, t), m(t), m(u), m(u), m(t));
  }
  return s.done();
}

/**
 * A bevel gear about x, its small end toward +x when `way` is 1. `cone` is the pitch cone's half angle, `outer` its
 * length along the cone and `face` how much of that length has teeth. The teeth are the involute of the equivalent spur
 * gear on the back cone (Tredgold), so `tooth` is cut for `count / cos(cone)` teeth. `spiral` is the angle the teeth
 * make with the cone at the middle of the face.
 */
export function bevel(tooth: Point[], count: number, cone: number, module: number, outer: number, face: number, bore: number, spiral = 0, way = 1, layers = 8) {
  const s = new Soup();
  const [sn, cs] = [Math.sin(cone), Math.cos(cone)];
  const flat = outer * Math.tan(cone);
  const mean = outer - face / 2;
  const steps = tooth.length;
  const loops = Array.from({ length: layers + 1 }, (_, j) => {
    const far = outer - (face * j) / layers;
    const k = far / outer;
    // The angle a spiral tooth has turned through at this distance along the cone.
    const turn = spiral ? (Math.tan(spiral) / sn) * Math.log(far / mean) : 0;
    const out: Vector3[] = [];
    for (let t = 0; t < count; t++)
      for (const [x, y] of tooth) {
        const radius = Math.hypot(x, y);
        const rise = (radius - flat) * k;
        const wide = Math.atan2(y, x) * flat * k;
        const r = far * sn + rise * cs;
        const a = (t / count) * TAU + turn + wide / (far * sn);
        out.push(new Vector3(way * (outer * cs - (far * cs - rise * sn)), r * Math.sin(a), r * Math.cos(a)));
      }
    return out;
  });
  const n = steps * count;
  const flip = way < 0;
  const put = (a: Vector3, b: Vector3, c: Vector3, d: Vector3) => {
    const [p, q, u, v] = [a, b, c, d].map((w): number[] => w.toArray()) as [number[], number[], number[], number[]];
    if (flip) s.quad(p, v, u, q);
    else s.quad(p, q, u, v);
  };
  for (let j = 0; j < layers; j++) for (let i = 0; i < n; i++) put(loops[j]![i]!, loops[j + 1]![i]!, loops[j + 1]![(i + 1) % n]!, loops[j]![(i + 1) % n]!);
  const close = (loop: Vector3[], r: number, dx: number, back: boolean) => {
    const inner = loop.map((v) => {
      const l = Math.hypot(v.y, v.z);
      return new Vector3(v.x + dx, (v.y / l) * r, (v.z / l) * r);
    });
    for (let i = 0; i < n; i++) {
      const k = (i + 1) % n;
      if (back) put(loop[i]!, loop[k]!, inner[k]!, inner[i]!);
      else put(loop[i]!, inner[i]!, inner[k]!, loop[k]!);
    }
    return inner;
  };
  void module;
  const back = close(loops[0]!, bore, 0, true);
  const front = close(loops[layers]!, bore, 0, false);
  for (let i = 0; i < n; i++) put(back[i]!, back[(i + 1) % n]!, front[(i + 1) % n]!, front[i]!);
  return s.done();
}

/** A strip of sheet or wall this thick along a line of [z, y] points, as an outline for `plate`. */
export function band(line: Point[], thick: number): Point[] {
  const side = (sign: number) =>
    line.map(([z, y], i) => {
      const [a, b] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      // At a corner the strip keeps its thickness.
      const [p, q] = [line[i - 1] ?? line[i]!, line[i + 1] ?? line[i]!];
      const bend = Math.hypot(q[0] - p[0], q[1] - p[1]) / (Math.hypot(z - p[0], y - p[1]) + Math.hypot(q[0] - z, q[1] - y) || 1);
      const k = (sign * thick) / 2 / Math.max(0.5, bend);
      return [z + (-(b[1] - a[1]) / l) * k, y + ((b[0] - a[0]) / l) * k] as Point;
    });
  return [...side(1), ...side(-1).reverse()];
}
/** Points along part of a circle, in radians from +z toward +y. */
export const arc = (r: number, from: number, to: number, n: number, z = 0, y = 0): Point[] =>
  Array.from({ length: n + 1 }, (_, i) => {
    const a = from + ((to - from) * i) / n;
    return [z + r * Math.cos(a), y + r * Math.sin(a)];
  });
/** A coil spring standing on y, `long` high. */
export function coil(r: number, wire: number, long: number, turns: number, seg = 14) {
  const n = Math.round(turns * seg);
  return pipe(
    Array.from({ length: n + 1 }, (_, i) => {
      const a = (i / seg) * TAU;
      return new Vector3(r * Math.cos(a), (i / n) * long, r * Math.sin(a));
    }),
    wire,
    6,
  );
}

/* ---------- Putting shapes together ---------- */

/** The red of a cut face, as the mesh stores colours. */
const RED = [0xb2, 0x2f, 0x1c].map((v) => Math.round(Math.sqrt((v / 255) ** 2.2) * 255));

/** One rigid piece of a machine: shapes merged into a single mesh, each with its own finish. A piece that is cut open
 * along the plane z = `cut` shows the faces of the cut in red. */
/** The finish of a face cut through: rough, not metal, no grain, no glow. */
const CUT_LOOK = [140, 0, 0, 0];
export class Piece {
  private parts: { g: BufferGeometry; f: Finish }[] = [];
  private at = new Matrix4();
  constructor(private readonly cut?: number) {}
  /** Everything added until the next call sits in this frame. */
  frame(m: Matrix4 | null = null) {
    this.at = m ?? new Matrix4();
    return this;
  }
  add(g: BufferGeometry, f: Finish, m?: Matrix4) {
    if (m) g.applyMatrix4(m);
    g.applyMatrix4(this.at);
    this.parts.push({ g, f });
    return this;
  }
  /** Adds a shape at a point, turned about x, y and z. */
  put(g: BufferGeometry, f: Finish, x: number, y: number, z: number, rx = 0, ry = 0, rz = 0) {
    return this.add(g, f, place(x, y, z, rx, ry, rz));
  }
  get empty() {
    return !this.parts.length;
  }
  build() {
    const n = this.parts.reduce((t, { g }) => t + g.getAttribute("position").count, 0);
    const [p, m, c, l] = [new Float32Array(n * 3), new Int8Array(n * 3), new Uint8Array(n * 3), new Uint8Array(n * 4)];
    let at = 0;
    const colour = new Color();
    for (const { g, f } of this.parts) {
      const [pos, nor] = [g.getAttribute("position").array, g.getAttribute("normal").array];
      p.set(pos, at * 3);
      for (let i = 0; i < nor.length; i++) m[at * 3 + i] = Math.round(nor[i]! * 127);
      colour.set(f.colour);
      const rgb = [colour.r, colour.g, colour.b].map((v) => Math.round(Math.sqrt(v) * 255));
      const look = [f.rough, f.metal, f.grain ?? 0, f.glow ?? 0].map((v) => Math.round(v * 255));
      const [r, gr, b] = rgb as [number, number, number];
      const [ro, me, gn, gl] = look as [number, number, number, number];
      for (let i = 0, j = at * 3, k = at * 4; i < pos.length / 3; i++, j += 3, k += 4) {
        c[j] = r;
        c[j + 1] = gr;
        c[j + 2] = b;
        l[k] = ro;
        l[k + 1] = me;
        l[k + 2] = gn;
        l[k + 3] = gl;
      }
      const cut = this.cut;
      if (cut !== undefined)
        for (let i = 0; i < pos.length / 9; i++) {
          const o = i * 9 + 2;
          if (!(Math.abs(pos[o]! - cut) < 1e-4 && Math.abs(pos[o + 3]! - cut) < 1e-4 && Math.abs(pos[o + 6]! - cut) < 1e-4)) continue;
          for (let k = 0; k < 3; k++) {
            c.set(RED, (at + i * 3 + k) * 3);
            l.set(CUT_LOOK, (at + i * 3 + k) * 4);
          }
        }
      at += pos.length / 3;
      g.dispose();
    }
    this.parts = [];
    const out = new BufferGeometry();
    out.setAttribute("position", new BufferAttribute(p, 3));
    out.setAttribute("normal", new BufferAttribute(m, 3, true));
    out.setAttribute("tone", new BufferAttribute(c, 3, true));
    out.setAttribute("look", new BufferAttribute(l, 4, true));
    out.computeBoundingSphere();
    return out;
  }
}
export const place = (x: number, y: number, z: number, rx = 0, ry = 0, rz = 0) => {
  const m = new Matrix4();
  if (rz) m.multiply(new Matrix4().makeRotationZ(rz));
  if (ry) m.multiply(new Matrix4().makeRotationY(ry));
  if (rx) m.multiply(new Matrix4().makeRotationX(rx));
  return m.setPosition(x, y, z);
};
export const V = (x: number, y: number, z: number) => new Vector3(x, y, z);
/** A bolt head with its washer, standing on a face that looks along +x. */
export const bolt = (r: number) => detail < 1 ? new Soup().done() : turned([[0, 0], [0, r * 1.7], [r * 0.25, r * 1.7], [r * 0.25, r * 1.15], [r * 1.1, r * 1.1], [r * 1.3, r * 0.8], [r * 1.3, 0]], 6);
