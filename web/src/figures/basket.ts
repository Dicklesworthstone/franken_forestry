/**
 * The wood basket: a tract being logged, its roads, twelve loaded log trucks and three mills, early in the morning.
 *
 * It shows what haul.ts tells it and reports what was clicked; it knows no prices. The land, the mills and the trucks
 * are built here from boxes, tubes and noise, merged into a few dozen draws. Trucks follow real paths: out of the bay,
 * round the yard, down the road in the right-hand lane and into the next bay, tractor and trailer each on the path.
 */
import {
  ACESFilmicToneMapping, AdditiveBlending, BackSide, BoxGeometry, BufferAttribute, BufferGeometry, CanvasTexture, CatmullRomCurve3, Color,
  CylinderGeometry, DataTexture, DirectionalLight, DoubleSide, DynamicDrawUsage, Fog, Group, HemisphereLight, IcosahedronGeometry,
  LineBasicMaterial, LineSegments, InstancedBufferAttribute, InstancedBufferGeometry, InstancedMesh, LinearFilter, LinearMipmapLinearFilter, Matrix4, Mesh,
  MeshLambertMaterial, MeshStandardMaterial, Object3D, PCFSoftShadowMap, PerspectiveCamera, PlaneGeometry, PMREMGenerator, Quaternion, Ray,
  RepeatWrapping, RGBAFormat, Scene, ShaderChunk, ShaderMaterial, SphereGeometry, SRGBColorSpace, Vector2, Vector3, Vector4, WebGLRenderer,
  type Material,
} from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import type { Plan } from "../model/dispatch";
import { BAY, DEEP, landing, LANE, mainRoad, tractRoad, trucks, yards, type Kind, type Yard } from "./haul";
import { $, breathe, clamp, fit, loop, mix, pace, reduced, rng, smooth } from "./lib";

export interface Shown {
  plan: Plan;
  held: string;
  shut: string;
  /** The truck to ring, and the mill it is being offered to. */
  over: string;
  aim: string;
  /** Mills with room for the held truck. */
  open: string[];
  tags: Record<string, string>;
  tag: string;
}
export interface Basket {
  show(next: Shown): void;
}
interface Hooks {
  pick(truck: string): void;
  send(mill: string): void;
  look(truck: string, mill: string): void;
}
interface P {
  x: number;
  z: number;
}

/** Trucks are drawn a little larger than life, so that they read from the air. */
const TS = 1.14;
const NOSE = 5.8 * TS;
const TAIL = 12.6 * TS;
/** Where a parked truck's drive axles stand along its bay. */
const PARK = 3.6;
const HALF_ROAD = 5;
const LANE_OFF = 2.65;
const PAINT: Record<Kind, string> = { saw: "#e8843a", chip: "#e3bf3f", pulp: "#45b482" };
const LOGS: Record<Kind, { r: number; bark: string[]; end: string }> = {
  saw: { r: 0.33, bark: ["#7d5a40", "#6d4d36", "#8d684b"], end: "#f4b981" },
  chip: { r: 0.225, bark: ["#8a7347", "#7a653d", "#9a8252"], end: "#f2e096" },
  pulp: { r: 0.15, bark: ["#727a5c", "#656c51", "#828a6a"], end: "#bfe9d0" },
};
const SUN = new Vector3(-0.8, 0.5, 0.26).normalize();
const FOG = "#4a4a34";

/* ---------- Lines on the ground ---------- */
const spline = (pts: [number, number][], step = 2): P[] => {
  const c = new CatmullRomCurve3(pts.map(([x, z]) => new Vector3(x, 0, z)), false, "centripetal");
  return c.getSpacedPoints(Math.max(2, Math.round(c.getLength() / step))).map((v) => ({ x: v.x, z: v.z }));
};
const bezier = (a: P, b: P, c: P, d: P, n = 16): P[] =>
  Array.from({ length: n + 1 }, (_, i) => {
    const t = i / n;
    const u = 1 - t;
    const [p, q, r, s] = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
    return { x: p * a.x + q * b.x + r * c.x + s * d.x, z: p * a.z + q * b.z + r * c.z + s * d.z };
  });
/** The direction of a line at point i. */
const way = (l: P[], i: number): P => {
  const a = l[Math.max(0, i - 1)]!;
  const b = l[Math.min(l.length - 1, i + 1)]!;
  const d = Math.hypot(b.x - a.x, b.z - a.z) || 1;
  return { x: (b.x - a.x) / d, z: (b.z - a.z) / d };
};
/** A line moved to its own right. */
const beside = (l: P[], by: number): P[] =>
  l.map((p, i) => {
    const d = way(l, i);
    return { x: p.x - d.z * by, z: p.z + d.x * by };
  });

/** The line without its last `by` metres. */
const trim = (l: P[], by: number): P[] => {
  const out = [...l];
  let left = by;
  while (out.length > 2) {
    const a = out[out.length - 2]!;
    const b = out[out.length - 1]!;
    const d = Math.hypot(b.x - a.x, b.z - a.z);
    if (d > left) {
      const k = 1 - left / d;
      out[out.length - 1] = { x: a.x + (b.x - a.x) * k, z: a.z + (b.z - a.z) * k };
      break;
    }
    out.pop();
    left -= d;
  }
  return out;
};
/** One line driven into the next with a turn where they cross. */
function turnInto(a: P[], b: P[], cut: number): P[] {
  const p = trim(a, cut);
  const q = trim([...b].reverse(), cut).reverse();
  const s = p[p.length - 1]!;
  const e = q[0]!;
  const ds = way(p, p.length - 1);
  const de = way(q, 0);
  const reach = Math.hypot(e.x - s.x, e.z - s.z) * 0.46;
  return [...p, ...bezier(s, { x: s.x + ds.x * reach, z: s.z + ds.z * reach }, { x: e.x - de.x * reach, z: e.z - de.z * reach }, e, 14), ...q];
}

/* ---------- The yards and the ways through them ---------- */
interface Plot extends Yard {
  /** Yard coordinates to the world: `u` along a bay in the direction trucks drive through it, `v` in from the gate. */
  at(u: number, v: number): P;
  back(x: number, z: number): { u: number; v: number };
  bay(i: number): number;
  deep: number;
  level: number;
  angle: number;
  access: P[];
}
const plots: Plot[] = yards.map((y) => {
  const a = (y.turn * Math.PI) / 180;
  const v = { x: Math.sin(a), z: -Math.cos(a) };
  const u = { x: v.z, z: -v.x };
  const [gx, gz] = y.gate;
  const at = (p: number, q: number) => ({ x: gx + u.x * p + v.x * q, z: gz + u.z * p + v.z * q });
  const gate = at(0, 0);
  const fork = { x: y.fork[0], z: y.fork[1] };
  const reach = Math.hypot(gate.x - fork.x, gate.z - fork.z) * 0.42;
  return {
    ...y,
    at,
    back: (x, z) => ({ u: (x - gx) * u.x + (z - gz) * u.z, v: (x - gx) * v.x + (z - gz) * v.z }),
    bay: (i) => DEEP + (i + 0.5) * BAY,
    deep: DEEP + y.bays * BAY + 4,
    level: 0,
    angle: -a,
    // From the gate down to the main road.
    access: bezier(at(0, -5), at(0, -5 - reach), { x: fork.x, z: fork.z - reach }, fork, 14),
  };
});
const plotOf = Object.fromEntries(plots.map((p) => [p.name, p]));
const main = spline(mainRoad);
const tractWay = spline(tractRoad);
const nearest = (l: P[], p: P) => {
  let best = 0;
  let d = Infinity;
  l.forEach((q, i) => {
    const e = (q.x - p.x) ** 2 + (q.z - p.z) ** 2;
    if (e < d) [d, best] = [e, i];
  });
  return best;
};

/** Out of the bay, along the far lane and back to the gate. */
function exitFrom(p: Plot, i: number): P[] {
  const v = p.bay(i);
  const r = 7;
  const lane = [p.at(PARK, v), p.at(LANE - r, v), ...bezier(p.at(LANE - r, v), p.at(LANE - r * 0.42, v), p.at(LANE, v - r * 0.58), p.at(LANE, v - r), 10)];
  return [...lane, ...bezier(p.at(LANE, 14), p.at(LANE, 4), p.at(LANE_OFF, 6), p.at(LANE_OFF, -5), 14)];
}
/** From the gate along the near lane and into the bay. */
function enter(p: Plot, i: number): P[] {
  const v = p.bay(i);
  const r = 7;
  return [
    ...bezier(p.at(-LANE_OFF, -5), p.at(-LANE_OFF, 6), p.at(-LANE, 4), p.at(-LANE, 14), 14),
    ...bezier(p.at(-LANE, v - r), p.at(-LANE, v - r * 0.42), p.at(-LANE + r * 0.58, v), p.at(-LANE + r, v), 10),
    p.at(PARK, v),
  ];
}
/** In at the gate and straight back out, for a truck sent on while it is still on the road. */
const uturn = (p: Plot) =>
  spline([[-LANE_OFF, -5], [-4.6, -0.5], [-6.6, 3.8], [-4.6, 7.2], [0, 8.2], [4.6, 7.2], [6.6, 3.8], [4.6, -0.5], [LANE_OFF, -5]].map(([u, v]) => { const q = p.at(u!, v!); return [q.x, q.z]; }), 1);
/** The other way about, on the road just outside the gate. */
const roundabout = (p: Plot) =>
  spline([[LANE_OFF, -5], [3.4, -9], [2.6, -14], [0, -16], [-2.6, -14], [-3.4, -9], [-LANE_OFF, -5]].map(([u, v]) => { const q = p.at(u!, v!); return [q.x, q.z]; }), 1);
function leg(a: Plot, b: Plot): P[] {
  const i = nearest(main, a.access[a.access.length - 1]!);
  const j = nearest(main, b.access[b.access.length - 1]!);
  const run = i < j ? main.slice(i, j + 1) : main.slice(j, i + 1).reverse();
  const out = beside(a.access, LANE_OFF);
  const inn = beside([...b.access].reverse(), LANE_OFF);
  return turnInto(turnInto(out, beside(run, LANE_OFF), 9), inn, 9);
}

/* ---------- The land ---------- */
const creek = spline([[60, -330], [44, -230], [34, -170], [40, -120], [34, -84], [38, -50], [34, -18], [38, 6], [36, 22.7], [44, 40], [58, 56], [78, 72]], 3);
const pond = { x: 92, z: 82, rx: 24, rz: 13, level: 0 };
const tract: [number, number][] = [[-46, 40], [-30, 33], [-8, 30], [14, 34], [30, 42], [42, 62], [44, 88], [20, 112], [-24, 114], [-50, 98], [-56, 68]];
const bump = (x: number, z: number, cx: number, cz: number, rx: number, rz: number) => Math.exp(-(((x - cx) / rx) ** 2) - ((z - cz) / rz) ** 2);
const roll = (x: number, z: number) =>
  1.7 * Math.sin(x * 0.026 + 1.1) * Math.cos(z * 0.03 - 0.7) +
  1.1 * Math.sin(x * 0.055 + z * 0.037) +
  0.6 * Math.sin(z * 0.09 - x * 0.021) +
  11 * bump(x, z, -96, -58, 62, 60) +
  20 * bump(x, z, -190, -230, 120, 90) +
  15 * bump(x, z, 190, -240, 110, 90) +
  4 * bump(x, z, 12, -92, 46, 40) -
  3.6 * bump(x, z, 60, 40, 70, 60) +
  5 * smooth((-z - 170) / 160) * (2 + Math.sin(x * 0.018));
/** How far a point is outside a mill's ground, in metres. */
const outside = (p: Plot, x: number, z: number) => {
  const { u, v } = p.back(x, z);
  const du = Math.abs(u) - 34;
  const dv = Math.max(4 - v, v - (p.deep + 34));
  return Math.hypot(Math.max(0, du), Math.max(0, dv));
};
/** The surface people drive on: rolling ground, level at each mill. */
function deck(x: number, z: number) {
  let y = roll(x, z);
  for (const p of plots) {
    const d = outside(p, x, z);
    if (d < 26) y = mix(p.level, y, smooth(d / 26));
  }
  const q = Math.hypot((x - pond.x) / pond.rx, (z - pond.z) / pond.rz);
  if (q < 2.4) y = mix(pond.level, y, smooth((q - 1) / 1.4));
  return y;
}
for (const p of plots) {
  const c = p.at(0, p.deep / 2);
  p.level = roll(c.x, c.z);
}
pond.level = roll(pond.x, pond.z);
const toCreek = (x: number, z: number) => {
  let d = Infinity;
  for (const p of creek) d = Math.min(d, (p.x - x) ** 2 + (p.z - z) ** 2);
  return Math.sqrt(d);
};

/* ---------- What grows and stands where, as a picture from above ---------- */
const MAP = { x: -260, z: -340, w: 520, d: 480, k: 1.25 };
type Paint = (g: CanvasRenderingContext2D) => void;
/** Paints with metres for units and reads the picture back. */
function plan(paint: Paint) {
  const canvas = document.createElement("canvas");
  canvas.width = MAP.w * MAP.k;
  canvas.height = MAP.d * MAP.k;
  const g = canvas.getContext("2d", { willReadFrequently: true })!;
  g.fillStyle = "#000";
  g.fillRect(0, 0, canvas.width, canvas.height);
  g.scale(MAP.k, MAP.k);
  g.translate(-MAP.x, -MAP.z);
  g.globalCompositeOperation = "lighter";
  g.lineCap = g.lineJoin = "round";
  paint(g);
  const { data, width, height } = g.getImageData(0, 0, canvas.width, canvas.height);
  return {
    data,
    width,
    height,
    /** 0 to 1, of one colour at a point. */
    at(channel: number, x: number, z: number) {
      const px = Math.round((x - MAP.x) * MAP.k);
      const pz = Math.round((z - MAP.z) * MAP.k);
      return px < 0 || pz < 0 || px >= width || pz >= height ? 0 : data[(pz * width + px) * 4 + channel]! / 255;
    },
  };
}
const trace = (g: CanvasRenderingContext2D, l: P[], width: number, colour: string) => {
  g.beginPath();
  l.forEach((p, i) => (i ? g.lineTo(p.x, p.z) : g.moveTo(p.x, p.z)));
  g.lineWidth = width;
  g.strokeStyle = colour;
  g.stroke();
};
/** Ground beside each mill's yard for its piles, stacks and tanks: x, then how far in, and half sizes, seen from the gate. */
const aprons: Record<string, [x: number, v: number, w: number, d: number][]> = {
  Ridge: [[36, 38, 12, 12]],
  Fork: [[-35, 41, 9, 20]],
  Valley: [[-32, 75, 13, 24], [32, 61, 8, 8]],
};
const block = (g: CanvasRenderingContext2D, p: Plot, u: number, v0: number, v1: number, colour: string, mid = 0) => {
  g.beginPath();
  for (const [a, b] of [[mid - u, v0], [mid + u, v0], [mid + u, v1], [mid - u, v1]] as const) {
    const q = p.at(a, b);
    g.lineTo(q.x, q.z);
  }
  g.closePath();
  g.fillStyle = colour;
  g.fill();
};
/** Red: driven ground. Green: the cut. Blue: grass. */
const paintUse: Paint = (g) => {
  for (const p of plots) {
    block(g, p, 24, 6, p.deep + 27, "#f00");
    block(g, p, 31, 0, p.deep + 34, "#00f");
    for (const [x, v, w, d] of aprons[p.name]!) block(g, p, w, v - d, v + d, "#f00", -x);
    trace(g, p.access, 11.4, "#f00");
    trace(g, p.access, 36, "#00f");
  }
  trace(g, main, 12, "#f00");
  trace(g, main, 38, "#00f");
  trace(g, tractWay, 6.5, "#a00");
  g.beginPath();
  tract.forEach(([x, z]) => g.lineTo(x, z));
  g.closePath();
  g.fillStyle = "#0f0";
  g.fill();
  g.beginPath();
  g.ellipse(landing[0] + 3, landing[1] + 3, 21, 10, 0.4, 0, 7);
  g.fillStyle = "#b00";
  g.fill();
  g.beginPath();
  g.ellipse(pond.x, pond.z, pond.rx + 12, pond.rz + 10, 0, 0, 7);
  g.fillStyle = "#00f";
  g.fill();
};

/* ---------- Building with parts ---------- */

const UP = new Vector3(0, 1, 0);
interface Look {
  /** Light the surface gives off, 0 to 1. */
  glow?: number;
  rough?: number;
  /** 1 sheet seams, 2 windows, 3 stacked boards, 4 panels, 5 red and white bands. */
  pattern?: number;
  /** The colour of a tube's ends. */
  cap?: string;
  turn?: number;
  seg?: number;
}
class Kit {
  private parts: BufferGeometry[] = [];
  /** Which mill's power the part's lights run on; 0 for none. */
  zone = 0;
  base = new Matrix4();
  add(g: BufferGeometry, colour: string, m: Matrix4 | null, o: Look = {}) {
    const n = g.getAttribute("position").count;
    const c = new Color(colour);
    const cap = o.cap ? new Color(o.cap) : c;
    const col = new Float32Array(n * 3);
    const look = new Float32Array(n * 4);
    const nor = g.getAttribute("normal");
    for (let i = 0; i < n; i++) {
      (o.cap && Math.abs(nor.getY(i)) > 0.9 ? cap : c).toArray(col, i * 3);
      look.set([o.glow ?? 0, o.rough ?? 0.8, o.pattern ?? 0, this.zone], i * 4);
    }
    g.setAttribute("color", new BufferAttribute(col, 3));
    g.setAttribute("look", new BufferAttribute(look, 4));
    if (m) g.applyMatrix4(m);
    g.applyMatrix4(this.base);
    this.parts.push(g);
  }
  /** A box standing on y. */
  box(x: number, y: number, z: number, w: number, h: number, d: number, colour: string, o: Look = {}) {
    const g = new BoxGeometry(w, h, d);
    const uv = g.getAttribute("uv") as BufferAttribute;
    const size = [[d, h], [d, h], [w, d], [w, d], [w, h], [w, h]];
    for (let i = 0; i < uv.count; i++) {
      const [a, b] = size[Math.floor(i / 4)]!;
      uv.setXY(i, uv.getX(i) * a!, uv.getY(i) * b!);
    }
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y + h / 2, z);
    this.add(g, colour, m, o);
  }
  /** An upright cylinder or cone standing on y. */
  drum(x: number, y: number, z: number, r: number, h: number, colour: string, o: Look & { top?: number } = {}) {
    const seg = o.seg ?? 16;
    const g = new CylinderGeometry(o.top ?? r, r, h, seg, 1);
    const uv = g.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * Math.PI * 2 * r, uv.getY(i) * h);
    this.add(g, colour, new Matrix4().makeTranslation(x, y + h / 2, z), o);
  }
  dome(x: number, y: number, z: number, r: number, h: number, colour: string, o: Look = {}) {
    const g = new SphereGeometry(r, 14, 6, 0, Math.PI * 2, 0, Math.PI / 2);
    this.add(g, colour, new Matrix4().makeScale(1, h / r, 1).setPosition(x, y, z), o);
  }
  /** A round or square bar between two points. */
  tube(a: Vector3, b: Vector3, r: number, colour: string, o: Look = {}) {
    const len = a.distanceTo(b);
    const g = new CylinderGeometry(r, r, len, o.seg ?? 7, 1);
    const uv = g.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * 6.28 * r, uv.getY(i) * len);
    const q = new Quaternion().setFromUnitVectors(UP, b.clone().sub(a).normalize());
    this.add(g, colour, new Matrix4().compose(a.clone().lerp(b, 0.5), q, new Vector3(1, 1, 1)), o);
  }
  /** A gabled roof over w by d, its ridge along x, standing on y, with eaves. */
  gable(x: number, y: number, z: number, w: number, h: number, d: number, colour: string, wall: string, o: Look = {}) {
    const e = 0.7;
    const hw = w / 2 + e;
    const hd = d / 2 + e;
    const drop = (h / (d / 2)) * e;
    const slope = Math.hypot(hd, h + drop);
    const g = new BufferGeometry();
    const p: number[] = [];
    const uv: number[] = [];
    const quad = (v: number[][], t: number[][]) => {
      for (const k of [0, 1, 2, 0, 2, 3]) {
        p.push(...v[k]!);
        uv.push(...t[k]!);
      }
    };
    const t = [[0, 0], [w, 0], [w, slope], [0, slope]];
    quad([[-hw, -drop, hd], [hw, -drop, hd], [hw, h, 0], [-hw, h, 0]], t);
    quad([[hw, -drop, -hd], [-hw, -drop, -hd], [-hw, h, 0], [hw, h, 0]], t);
    g.setAttribute("position", new BufferAttribute(new Float32Array(p), 3));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(uv), 2));
    g.computeVertexNormals();
    g.setIndex(Array.from({ length: p.length / 3 }, (_, i) => i));
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y, z);
    this.add(g, colour, m, { rough: 0.42, pattern: 1, ...o });
    const tri = new BufferGeometry();
    const s = w / 2;
    tri.setAttribute("position", new BufferAttribute(new Float32Array([s, 0, d / 2, s, 0, -d / 2, s, h, 0, -s, 0, -d / 2, -s, 0, d / 2, -s, h, 0]), 3));
    tri.setAttribute("uv", new BufferAttribute(new Float32Array(12), 2));
    tri.computeVertexNormals();
    tri.setIndex([0, 1, 2, 3, 4, 5]);
    this.add(tri, wall, m, { rough: 0.8 });
  }
  /** A pile of logs along x, `rows` high, standing on y. */
  pile(x: number, y: number, z: number, len: number, wide: number, high: number, kind: Kind, seed: number, o: { turn?: number; seg?: number } = {}) {
    const u = rng(seed);
    const { r, bark, end } = LOGS[kind];
    const R = r * 1.5;
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y, z);
    const keep = this.base.clone();
    this.base.multiply(m);
    const n = Math.floor(wide / (2 * R));
    const rows = Math.min(n - 1, Math.floor((high - 2 * R) / (R * 1.74)) + 1);
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < n - j; i++) {
        const cz = (i - (n - j - 1) / 2) * 2 * R + (u() - 0.5) * 0.1;
        const cy = R + j * R * 1.74;
        const slip = (u() - 0.5) * 1.1;
        const rr = R * (0.86 + u() * 0.2);
        this.tube(new Vector3(-len / 2 + slip, cy, cz), new Vector3(len / 2 + slip, cy + (u() - 0.5) * 0.08, cz + (u() - 0.5) * 0.1), rr, bark[Math.floor(u() * 3)]!, { cap: end, seg: o.seg ?? 7, rough: 0.95 });
      }
    this.base = keep;
  }
  build() {
    const g = mergeGeometries(this.parts, false);
    if (!g) throw Error("Parts did not merge");
    this.parts.forEach((p) => p.dispose());
    this.parts = [];
    return g;
  }
}
const V = (x: number, y: number, z: number) => new Vector3(x, y, z);

/* ---------- A log truck ---------- */
/** The tractor, facing +x, its drive axles over the origin. */
function tractorParts(kind: Kind) {
  const k = new Kit();
  const paint = PAINT[kind];
  const dark = "#17181a";
  const chrome = "#d9dde0";
  const wheel = (x: number, z: number, w: number) => {
    const s = Math.sign(z);
    k.tube(V(x, 0.53, z - w / 2), V(x, 0.53, z + w / 2), 0.53, "#121212", { cap: "#1d1d1d", seg: 14, rough: 0.9 });
    k.tube(V(x, 0.53, z + s * (w / 2 - 0.04)), V(x, 0.53, z + s * (w / 2 + 0.03)), 0.27, chrome, { seg: 10, rough: 0.2 });
  };
  for (const z of [-1.05, 1.05]) {
    wheel(4.55, z, 0.34);
    wheel(0.68, z * 0.94, 0.6);
    wheel(-0.68, z * 0.94, 0.6);
  }
  for (const z of [-0.42, 0.42]) k.box(1.9, 0.8, z, 7, 0.28, 0.16, dark);
  k.box(0, 1.08, 0, 1.1, 0.16, 1, "#2b2c2e");
  // The hood, with a crown and a grille, and fenders over the steering wheels.
  k.box(4.4, 0.95, 0, 2.25, 1.05, 1.5, paint, { rough: 0.32 });
  k.box(4.3, 2, 0, 1.95, 0.16, 1.24, paint, { rough: 0.32 });
  k.box(5.55, 0.95, 0, 0.08, 0.98, 1.2, chrome, { rough: 0.2 });
  for (const z of [-0.96, 0.96]) {
    k.box(4.55, 1.08, z, 1.7, 0.14, 0.52, paint, { rough: 0.32 });
    k.box(5.42, 0.86, z, 0.14, 0.3, 0.44, paint, { rough: 0.32 });
    k.box(5.52, 0.93, z * 0.98, 0.08, 0.2, 0.3, "#fff2cf", { glow: 0.9 });
  }
  k.box(5.72, 0.5, 0, 0.16, 0.4, 2.4, chrome, { rough: 0.2 });
  // The cab: doors, a glass band, a roof and its marker lamps.
  k.box(2.5, 0.95, 0, 1.75, 1.25, 2.16, paint, { rough: 0.32 });
  k.box(2.46, 2.2, 0, 1.6, 0.72, 2.02, "#0d1518", { rough: 0.12 });
  k.box(2.4, 2.9, 0, 1.72, 0.2, 2.14, paint, { rough: 0.32 });
  for (const z of [-0.97, 0, 0.97]) k.box(3.22, 3.02, z, 0.1, 0.1, 0.2, "#ffbe55", { glow: 1 });
  for (const x of [1.7, 3.2]) for (const z of [-1, 1]) k.box(x, 2.2, z, 0.12, 0.74, 0.08, paint);
  for (const z of [-1.38, 1.38]) k.box(3.3, 1.9, z, 0.1, 0.62, 0.26, dark);
  for (const z of [-1.16, 1.16]) {
    k.tube(V(1.42, 0.9, z * 0.93), V(1.42, 3.85, z * 0.93), 0.1, chrome, { rough: 0.2, seg: 8 });
    k.tube(V(1.7, 0.78, z * 0.92), V(3.2, 0.78, z * 0.92), 0.32, chrome, { rough: 0.2, seg: 10 });
  }
  // The rack that keeps a sliding log out of the cab.
  k.box(1.22, 0.95, 0, 0.1, 2.35, 2.2, "#2c2e30");
  return k.build();
}
/** The trailer and its load, running back along -x from the hitch. */
function trailerParts(kind: Kind, seed: number) {
  const k = new Kit();
  const u = rng(seed);
  const steel = "#3a3c3e";
  for (const x of [-10.5, -11.85])
    for (const z of [-0.98, 0.98]) {
      k.tube(V(x, 0.53, z - 0.3), V(x, 0.53, z + 0.3), 0.53, "#121212", { cap: "#1d1d1d", seg: 14, rough: 0.9 });
      k.tube(V(x, 0.53, z + Math.sign(z) * 0.27), V(x, 0.53, z + Math.sign(z) * 0.33), 0.27, "#c9cdd0", { seg: 10, rough: 0.2 });
    }
  for (const z of [-0.45, 0.45]) k.box(-5.6, 1.06, z, 13, 0.3, 0.16, steel);
  k.box(-11.2, 0.75, 0, 2.6, 0.3, 1, steel);
  const posts = [0.1, -3.4, -8, -11.3];
  for (const x of posts) {
    k.box(x, 1.3, 0, 0.24, 0.2, 2.5, steel);
    for (const z of [-1.24, 1.24]) k.box(x, 1.3, z, 0.15, 2.5, 0.12, "#8a8f92", { rough: 0.35 });
  }
  k.box(-12.2, 0.9, 0, 0.1, 0.24, 2.3, "#a8261c", { glow: 0.35 });
  const { r, bark, end } = LOGS[kind];
  const n = Math.floor(2.36 / (2 * r));
  const top = 3.92;
  for (let j = 0; ; j++) {
    const y = 1.5 + r + j * r * 1.76;
    if (y + r > top) break;
    const odd = j % 2;
    for (let i = 0; i < n - odd; i++) {
      const z = (i - (n - odd - 1) / 2) * (2.36 / n);
      const rr = r * (0.88 + 0.16 * u());
      const a = 0.85 - u() * 0.5;
      const b = -12.1 - u() * 0.9;
      k.tube(V(a, y, z), V(b, y - 0.03, z + (u() - 0.5) * 0.06), rr, bark[Math.floor(u() * 3)]!, { cap: end, seg: kind === "pulp" ? 6 : 9, rough: 0.95 });
    }
  }
  // Two chains over the load.
  for (const x of [-2.4, -8.6]) k.box(x, top - 0.12, 0, 0.12, 0.1, 2.1, "#b9bdc0", { rough: 0.3 });
  k.box(-12.75, 2.3, 0.4, 0.06, 0.5, 0.5, "#ff5a34", { glow: 0.5 });
  return k.build();
}

/* ---------- The mills ---------- */
/** In a mill's own frame: x to the right seen from the gate, z back toward the gate, the ground at 0. */
function sawmill(k: Kit, y0: number) {
  const z = -y0 - 15;
  const red = "#8b3f2a";
  // The mill: a long shed with a raised monitor, a lit door and an infeed ladder.
  k.box(2, 0, z, 34, 7.2, 13, "#7c6a55", { pattern: 1 });
  k.gable(2, 7.2, z, 34, 3.6, 13, red, "#7c6a55");
  k.box(2, 9.6, z, 20, 2.2, 3.4, "#d8c9a4", { pattern: 2, glow: 0.7 });
  k.gable(2, 11.8, z, 20, 1.3, 3.4, red, "#7c6a55");
  k.box(-3, 0, z + 6.6, 7, 5, 0.2, "#e8964a", { glow: 0.55 });
  k.box(9, 1.6, z + 6.6, 11, 1.8, 0.2, "#d8c9a4", { pattern: 2, glow: 0.7 });
  k.box(-20.4, 0, z + 1, 11, 4.8, 9, "#6f5f4d", { pattern: 1 });
  k.gable(-20.4, 4.8, z + 1, 11, 2, 9, "#9a4a31", "#6f5f4d");
  // Infeed: a deck of logs and a sloping chain into the shed.
  k.tube(V(24, 2.6, z + 1), V(18, 5.4, z), 0.7, "#c79a3b", { seg: 4 });
  k.box(25.6, 0, z + 1, 6, 2.6, 6, "#54524b");
  // The blower: a pipe out of the roof, a cyclone on legs and the sawdust under it.
  k.tube(V(12, 10, z), V(12, 14.4, z), 0.38, "#aab0ae", { rough: 0.35 });
  k.tube(V(12, 14.4, z), V(24, 14.4, z - 3), 0.38, "#aab0ae", { rough: 0.35 });
  k.drum(24, 11.6, z - 3, 1.7, 3, "#b7bcb9", { rough: 0.35 });
  k.drum(24, 8.6, z - 3, 0.35, 3, "#b7bcb9", { top: 1.7, rough: 0.35 });
  for (const [a, b] of [[-1.5, -1.5], [1.5, -1.5], [-1.5, 1.5], [1.5, 1.5]] as const) k.tube(V(24 + a, 0, z - 3 + b), V(24 + a, 11.6, z - 3 + b), 0.13, "#6c706d", { seg: 5 });
  k.drum(24, 0, z - 3, 5, 4.6, "#d6a45c", { top: 0.25, seg: 14, rough: 1 });
  // Kilns with their vents.
  for (const x of [-22, -14]) {
    k.box(x, 0, z - 13, 6.6, 5, 10, "#a59a86", { pattern: 4 });
    for (const d of [-3, 0, 3]) k.box(x, 5, z - 13 + d, 1.2, 0.8, 1.2, "#6c706d");
  }
  // Lumber, in stickered packs with a gap for the forklift.
  const u = rng(4);
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 5; j++) {
      const h = 1.25 * (1 + Math.floor(u() * 3));
      const tone = ["#e0b268", "#d8a85c", "#e8c07c"][Math.floor(u() * 3)]!;
      k.box(29 + i * 4.6, 0.2, z + 14 + j * 3.4 + (i % 2) * 0.4, 3.9, h, 1.9, tone, { pattern: 3 });
    }
}
function millFork(k: Kit, y0: number) {
  const z = -y0 - 13;
  const blue = "#3d5f78";
  // Two sheds side by side, with a lit clerestory between them.
  for (const [x, w] of [[-10, 22], [13, 20]] as const) {
    k.box(x, 0, z, w, 7.6, 12, "#7f8a8c", { pattern: 1 });
    k.gable(x, 7.6, z, w, 2.8, 12, blue, "#7f8a8c");
    k.box(x, 2.2, z + 6.1, w - 5, 2, 0.2, "#ddd2b4", { pattern: 2, glow: 0.7 });
  }
  k.box(-15, 0, z + 6.1, 5.4, 5, 0.25, "#e8964a", { glow: 0.55 });
  k.box(18, 0, z + 6.1, 4.6, 4.6, 0.25, "#e8964a", { glow: 0.4 });
  // The drum debarker and the belt up to a chip bin.
  k.tube(V(-6, 9, z - 14), V(8, 9.6, z - 14), 2.1, "#8f9896", { seg: 14, rough: 0.4 });
  k.drum(19, 5, z - 14, 3.2, 8, "#a9b1af", { rough: 0.4 });
  k.drum(19, 2.2, z - 14, 1, 2.8, "#a9b1af", { top: 3.2, rough: 0.4 });
  for (const [a, b] of [[-2.3, -2.3], [2.3, -2.3], [-2.3, 2.3], [2.3, 2.3]] as const) k.tube(V(19 + a, 0, z - 14 + b), V(19 + a, 6, z - 14 + b), 0.2, "#5d6462", { seg: 5 });
  k.tube(V(8, 8.6, z - 12), V(18, 13.6, z - 14), 0.6, "#c79a3b", { seg: 4 });
  k.dome(19, 13, z - 14, 3.2, 1.3, "#a9b1af", { rough: 0.4 });
  // A portal crane over the log yard.
  const cx = -36;
  const rail = -y0 + 14;
  for (const dz of [-15, 15]) {
    for (const dx of [-3, 3]) k.tube(V(cx + dx, 0, rail + dz), V(cx + dx * 0.3, 14, rail + dz), 0.34, "#e0a52e", { seg: 6, rough: 0.45 });
    k.box(cx, 0.1, rail + dz, 8, 0.7, 1, "#c18d24");
  }
  for (const dx of [-1, 1]) k.box(cx + dx, 13.6, rail, 0.5, 1.4, 36, "#e0a52e", { rough: 0.45 });
  k.box(cx, 13, rail + 4, 3, 1.6, 3, "#d8dcd9");
  for (const dx of [-0.6, 0.6]) k.tube(V(cx + dx, 6.6, rail + 4), V(cx + dx, 13, rail + 4), 0.06, "#222", { seg: 4 });
  k.box(cx, 5.6, rail + 4, 2.4, 1, 1.4, "#a8322a");
  k.pile(cx, 0, rail - 6.5, 9, 8, 5.4, "saw", 61, { turn: 0 });
  k.pile(cx, 0, rail + 6, 9, 9, 4.2, "chip", 62, { turn: 0 });
}
/** Where Valley's stack stands in its own frame, and how high. */
const STACK = V(-31, 33, 5);
function pulpMill(k: Kit, y0: number) {
  const z = -y0 - 14;
  // The boiler house, the machine hall and a control block.
  k.box(-9, 0, z, 13, 22, 13, "#a7aca4", { pattern: 4 });
  k.box(-9, 22, z, 10, 3, 10, "#7e847d", { pattern: 1 });
  k.box(-9, 8, z + 6.6, 9, 9, 0.2, "#d8d2ba", { pattern: 2, glow: 0.6 });
  k.box(14, 0, z + 1, 30, 9, 12, "#98a09a", { pattern: 1 });
  k.gable(14, 9, z + 1, 30, 1.8, 12, "#58645f", "#98a09a");
  k.box(14, 2.4, z + 7.1, 26, 2.4, 0.2, "#ddd2b4", { pattern: 2, glow: 0.7 });
  k.box(24, 0, z + 7.1, 5, 5.4, 0.25, "#e8964a", { glow: 0.5 });
  k.tube(V(-15, 14, z + 2), V(STACK.x + 1.5, 14, -y0 + STACK.z), 1, "#8b918e", { seg: 8, rough: 0.4 });
  k.tube(V(-23, 0, -y0 - 3.6), V(-23, 13.4, -y0 - 3.6), 0.3, "#6c726f", { seg: 5 });
  // The stack, banded at the top.
  k.drum(STACK.x, 0, -y0 + STACK.z, 2.3, STACK.y - 9, "#bdbbb0", { top: 1.75, seg: 18, pattern: 4 });
  k.drum(STACK.x, STACK.y - 9, -y0 + STACK.z, 1.75, 9, "#d6d2c6", { top: 1.5, seg: 18, pattern: 5 });
  for (const h of [11, 22]) k.drum(STACK.x, h, -y0 + STACK.z, 2.5, 0.3, "#6d726e", { seg: 14 });
  // Digesters in a row, piped together.
  for (let i = 0; i < 4; i++) {
    const x = 4 + i * 6.2;
    k.drum(x, 0, z - 12, 2.4, 15 - (i % 2) * 2, "#b9c0bb", { rough: 0.35, seg: 18 });
    k.dome(x, 15 - (i % 2) * 2, z - 12, 2.4, 1.6, "#b9c0bb", { rough: 0.35 });
    k.tube(V(x, 16.5, z - 12), V(x, 18.5, z - 12), 0.25, "#8b918e", { seg: 6 });
  }
  k.tube(V(-3, 18.5, z - 12), V(23, 18.5, z - 12), 0.42, "#8b918e", { seg: 8, rough: 0.4 });
  // Chip piles and the belts that feed them.
  k.drum(-27, 0, -y0 - 13, 7, 6, "#d9b679", { top: 0.4, seg: 20, rough: 1 });
  k.drum(-39, 0, -y0 - 10, 6, 5, "#cfa968", { top: 0.4, seg: 18, rough: 1 });
  k.tube(V(-27, 7.8, -y0 - 13), V(-13, 20, z - 2), 0.75, "#7f8683", { seg: 4 });
  for (const t of [0.05, 0.5]) {
    const at = V(-27, 7.8, -y0 - 13).lerp(V(-13, 20, z - 2), t);
    for (const s of [-1, 1]) k.tube(V(at.x + s * 1.2, 0, at.z), at.clone().add(V(0, -0.5, 0)), 0.16, "#6c726f", { seg: 5 });
  }
  // A clarifier with its bridge.
  k.drum(32, 0, -y0 + 3, 6, 1.6, "#9da29b", { seg: 28 });
  k.drum(32, 1.5, -y0 + 3, 5.5, 0.14, "#2b4a49", { seg: 28, rough: 0.1 });
  k.box(32, 1.7, -y0 + 3, 11.6, 0.3, 0.8, "#6d726e");
}

/* ---------- Trees ---------- */
/** Needle sprays, a leafy cluster and an opaque corner, in one picture. */
function foliage() {
  const S = 512;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = S;
  const g = canvas.getContext("2d")!;
  g.fillStyle = "#fff";
  g.fillRect(S / 2, S / 2, S / 2, S / 2);
  const u = rng(9);
  g.lineCap = "round";
  /** One spray of needles: long bundles fanning out from a shoot, lighter toward the top of the pile. */
  const spray = (cx: number, cy: number, reach: number, lift: number) => {
    const n = 22;
    for (let i = 0; i < n; i++) {
      const w = (i / n) * 6.283 + (u() - 0.5) * 0.4;
      const len = reach * (0.45 + 0.75 * u());
      g.strokeStyle = tone(Math.round(clamp(lift * (0.5 + 0.95 * u()), 40, 255)));
      g.lineWidth = 2.6 + u() * 2.8;
      g.beginPath();
      g.moveTo(cx, cy);
      g.lineTo(cx + Math.cos(w) * len, cy + Math.sin(w) * len);
      g.stroke();
    }
  };
  const cell = (x: number, y: number, paint: () => void) => {
    g.save();
    g.beginPath();
    g.rect(x, y, S / 2, S / 2);
    g.clip();
    g.translate(x + S / 4, y + S / 4);
    paint();
    g.restore();
  };
  const tone = (v: number) => `rgb(${v} ${v} ${v})`;
  for (const x of [0, S / 2])
    cell(x, 0, () => {
      for (let k = 0; k < 9; k++) {
        const a = k * 2.4 + u() * 0.9;
        const r = k < 2 ? 14 : 48 + 26 * u();
        const order = (k * 5) % 9;
        spray(Math.cos(a) * r, Math.sin(a) * r, 54, 90 + 15 * order);
      }
    });
  cell(0, S / 2, () => {
    // Twigs of leaves with air between them.
    for (let k = 0; k < 15; k++) {
      const a = k * 2.4 + u();
      const r = 26 + 62 * Math.sqrt((k + 1) / 15);
      const lift = 90 + 11 * ((k * 4) % 15);
      for (let i = 0; i < 26; i++) {
        const b = u() * 6.283;
        const s = 30 * Math.sqrt(u());
        g.fillStyle = tone(Math.round(clamp(lift * (0.55 + 0.9 * u()), 40, 255)));
        g.beginPath();
        g.ellipse(Math.cos(a) * r + Math.cos(b) * s, Math.sin(a) * r + Math.sin(b) * s, 6 + 5 * u(), 3.5 + 2.5 * u(), u() * 3, 0, 7);
        g.fill();
      }
    }
  });
  const t = new CanvasTexture(canvas);
  t.minFilter = LinearMipmapLinearFilter;
  t.magFilter = LinearFilter;
  t.anisotropy = 4;
  return t;
}
interface TreeShape {
  h: number;
  /** The share of the height that carries needles, and the crown's half-width. */
  crown: number;
  r: number;
  cards: number;
  size: number;
  /** The crown's outline, from its base (0) to its tip (1). */
  outline(t: number): number;
  leaf: "pine" | "broad";
  trunk: number;
}
function treeGeometry(s: TreeShape, seed: number) {
  const u = rng(seed);
  const pos: number[] = [];
  const nor: number[] = [];
  const uv: number[] = [];
  const col: number[] = [];
  const idx: number[] = [];
  const solid = [0.75, 0.25];
  const base = s.h * (1 - s.crown);
  const mid = base + s.h * s.crown * 0.42;
  const append = (g: BufferGeometry, tint: (x: number, y: number, z: number) => [number, number, number]) => {
    const p = g.getAttribute("position");
    const n = g.getAttribute("normal");
    const o = pos.length / 3;
    for (let i = 0; i < p.count; i++) {
      pos.push(p.getX(i), p.getY(i), p.getZ(i));
      nor.push(n.getX(i), n.getY(i), n.getZ(i));
      uv.push(solid[0]!, solid[1]!);
      col.push(...tint(p.getX(i), p.getY(i), p.getZ(i)));
    }
    const index = g.index ? Array.from(g.index.array) : Array.from({ length: p.count }, (_, i) => i);
    for (const i of index) idx.push(i + o);
  };
  const trunk = new CylinderGeometry(s.trunk * 0.4, s.trunk, s.h * 0.9, 5, 1, true);
  trunk.translate(0, s.h * 0.45, 0);
  append(trunk, () => [0.36, 0.2, 0.11]);
  // A dark heart, so that light never shows through the middle of a crown.
  const heart = new IcosahedronGeometry(1, 1);
  const low = s.outline(0) > 1;
  heart.scale(s.r * (low ? 0.5 : 0.56), s.h * s.crown * (low ? 0.3 : 0.36), s.r * (low ? 0.5 : 0.56));
  heart.translate(0, base + s.h * s.crown * (low ? 0.34 : 0.43), 0);
  append(heart, () => [0.1, 0.15, 0.07]);
  for (let i = 0; i < s.cards; i++) {
    const t = clamp((i + 0.6 * u()) / s.cards, 0, 1);
    const a = i * 2.39996 + u() * 0.6;
    const r = s.r * s.outline(t) * (0.62 + 0.3 * u());
    const y = base + s.h * s.crown * (0.04 + 0.9 * t);
    const c = V(Math.cos(a) * r, y, Math.sin(a) * r);
    // The card faces up and out; the shading comes from the crown's round shape, not from the flat card.
    const n = V(Math.cos(a) * 0.75 + (u() - 0.5) * 0.9, 0.7 + 0.6 * t, Math.sin(a) * 0.75 + (u() - 0.5) * 0.9).normalize();
    const side = V(-Math.sin(a), 0, Math.cos(a));
    const up = n.clone().cross(side).normalize();
    const roll = u() * 6.283;
    const e1 = side.clone().multiplyScalar(Math.cos(roll)).addScaledVector(up, Math.sin(roll));
    const e2 = side.clone().multiplyScalar(-Math.sin(roll)).addScaledVector(up, Math.cos(roll));
    const w = s.size * (0.8 + 0.45 * u()) * (1 - 0.35 * t);
    const o = pos.length / 3;
    const cx = s.leaf === "broad" ? 0 : u() < 0.5 ? 0 : 0.5;
    const cy = s.leaf === "broad" ? 0 : 0.5;
    const shade = (0.4 + 0.6 * t) * (0.78 + 0.44 * u());
    for (const [p, q] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) {
      const v = c.clone().addScaledVector(e1, p * w).addScaledVector(e2, q * w);
      const m = v.clone().sub(V(0, mid, 0));
      m.y = m.y * 0.9 + 0.7;
      m.normalize();
      pos.push(v.x, v.y - 0.12 * w, v.z);
      nor.push(m.x, m.y, m.z);
      uv.push(cx + (p * 0.5 + 0.5) * 0.5, cy + (q * 0.5 + 0.5) * 0.5);
      col.push(shade, shade, shade);
    }
    idx.push(o, o + 1, o + 2, o, o + 2, o + 3);
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(pos), 3));
  g.setAttribute("normal", new BufferAttribute(new Float32Array(nor), 3));
  g.setAttribute("uv", new BufferAttribute(new Float32Array(uv), 2));
  g.setAttribute("color", new BufferAttribute(new Float32Array(col), 3));
  g.setIndex(idx);
  return g;
}

/* ---------- Shaders ---------- */
/** A hex colour as a linear vec3. */
const lin = (hex: string) => {
  const c = new Color(hex);
  return `vec3(${c.r.toFixed(4)}, ${c.g.toFixed(4)}, ${c.b.toFixed(4)})`;
};
const NOISE = `
float hash21(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vnoise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y);
}`;
/** A thin line every \`period\` metres, as wide on screen as it needs to be, fading out where it would shimmer. */
const LINES = `
float rule(float x, float period, float w) {
  float fw = fwidth(x);
  float d = (0.5 - abs(fract(x / period) - 0.5)) * period;
  return (1.0 - smoothstep(w, w + fw * 1.4, d)) * smoothstep(period * 0.6, period * 0.25, fw);
}`;

export async function basket(view: HTMLElement, first: Shown, hooks: Hooks): Promise<Basket> {
  const canvas = $<HTMLCanvasElement>(view, "canvas");
  const tagLayer = $(view, ".scene-labels");
  const small = innerWidth < 800;
  // Opening the graphics context takes the browser a while, so it gets a turn of its own.
  await breathe();
  const renderer = new WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.2;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFSoftShadowMap;
  // Trees and mills stand still, so shadows are drawn again only when a truck or a gate moves.
  renderer.shadowMap.autoUpdate = false;
  renderer.debug.checkShaderErrors = location.search.includes("shaders");
  await breathe();
  const scene = new Scene();
  scene.background = new Color(FOG);
  scene.fog = new Fog(FOG, 250, 820);
  const camera = new PerspectiveCamera(28, 1, 30, 1500);

  const shared = {
    uTime: { value: 0 },
    /** Whether each mill's lights are on: x for none, then the three mills in order. */
    uPower: { value: new Vector4(1, 1, 1, 1) },
  };
  /** Adds to a stock material: the world position, passing cloud, and this scene's own shading. */
  let made = 0;
  function dress<M extends Material>(m: M, o: { head?: string; vhead?: string; vertex?: string; colour?: string; rough?: string; metal?: string; emit?: string; normal?: string; uniforms?: Record<string, { value: unknown }> } = {}) {
    // three.js tells programs apart by the text of this function, which is the same for all of them.
    const key = `basket ${made++}`;
    m.customProgramCacheKey = () => key;
    m.onBeforeCompile = (sh) => {
      Object.assign(sh.uniforms, shared, o.uniforms);
      const swap = (at: "vertexShader" | "fragmentShader", chunk: string, more: string, before = false) => {
        sh[at] = sh[at].replace(`#include <${chunk}>`, before ? `${more}\n#include <${chunk}>` : `#include <${chunk}>\n${more}`);
      };
      swap("vertexShader", "common", `varying vec3 wPos; varying float vCloud; uniform float uTime; ${NOISE} ${o.vhead ?? ""}`);
      if (o.vertex) swap("vertexShader", "begin_vertex", o.vertex);
      swap(
        "vertexShader",
        "project_vertex",
        `vec4 wAt = vec4(transformed, 1.0);
#ifdef USE_INSTANCING
wAt = instanceMatrix * wAt;
#endif
wPos = (modelMatrix * wAt).xyz;
vec2 cAt = wPos.xz * 0.0085 + vec2(uTime * 0.012, -uTime * 0.004);
vCloud = mix(0.42, 1.0, smoothstep(0.26, 0.5, vnoise(cAt) * 0.7 + vnoise(cAt * 2.7 + 9.0) * 0.3));`,
      );
      swap("fragmentShader", "common", `varying vec3 wPos; varying float vCloud; uniform float uTime; uniform vec4 uPower; ${NOISE} ${LINES} ${o.head ?? ""}`);
      if (o.colour) swap("fragmentShader", "color_fragment", o.colour);
      if (o.rough) swap("fragmentShader", "roughnessmap_fragment", o.rough);
      if (o.metal) swap("fragmentShader", "metalnessmap_fragment", o.metal);
      if (o.normal) swap("fragmentShader", "normal_fragment_maps", o.normal);
      if (o.emit) swap("fragmentShader", "emissivemap_fragment", o.emit);
      sh.fragmentShader = sh.fragmentShader.replace(
        "#include <lights_fragment_begin>",
        LIGHTS,
      );
    };
    return m;
  }
  const LIGHTS = ShaderChunk.lights_fragment_begin.replace(
    "getDirectionalLightInfo( directionalLight, directLight );",
    "getDirectionalLightInfo( directionalLight, directLight );\n\t\tdirectLight.color *= vCloud;",
  );

  /* ---------- Light ---------- */
  const sun = new DirectionalLight("#ffcf9c", 5.2);
  sun.castShadow = true;
  const sm = small ? 2048 : 4096;
  sun.shadow.mapSize.set(sm, sm);
  sun.shadow.bias = -0.0006;
  sun.shadow.normalBias = 0.25;
  sun.shadow.radius = 2.2;
  Object.assign(sun.shadow.camera, { left: -165, right: 165, top: 120, bottom: -120, near: 40, far: 620 });
  sun.target.position.set(6, 0, -14);
  sun.position.copy(sun.target.position).addScaledVector(SUN, 300);
  scene.add(sun, sun.target, new HemisphereLight("#a3bcc4", "#4a4128", 1.55));
  {
    // Something for paint, glass and water to reflect: a cool sky with a warm edge where the sun stands.
    const dome = new Mesh(
      new SphereGeometry(10, 24, 16),
      new ShaderMaterial({
        side: BackSide,
        uniforms: { sun: { value: SUN } },
        vertexShader: "varying vec3 d; void main() { d = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
        fragmentShader: `varying vec3 d; uniform vec3 sun; void main() { vec3 n = normalize(d); float s = max(dot(n, sun), 0.0);
          vec3 c = mix(vec3(0.75, 0.62, 0.45), vec3(0.24, 0.36, 0.45), smoothstep(0.0, 0.55, n.y)); c = mix(vec3(0.05, 0.05, 0.03), c, smoothstep(-0.12, 0.04, n.y));
          gl_FragColor = vec4(c + vec3(4.0, 2.6, 1.3) * pow(s, 14.0), 1.0); }`,
      }),
    );
    const room = new Scene();
    room.add(dome);
    const pmrem = new PMREMGenerator(renderer);
    scene.environment = pmrem.fromScene(room, 0.02).texture;
    scene.environmentIntensity = 0.4;
    pmrem.dispose();
  }
  await breathe();

  /* ---------- Ground ---------- */
  const use = plan(paintUse);
  await breathe();
  /** The ground as drawn: a little under the roads and yards laid on it, and cut by the creek and the pond. */
  const ground = (x: number, z: number) => {
    let y = deck(x, z) - 0.45 * smooth(use.at(0, x, z) * 1.6);
    if (x > 20 && x < 110) {
      const d = toCreek(x, z);
      if (d < 9) y -= 2.3 * (1 - smooth((d - 1.6) / 7));
      const q = Math.hypot((x - pond.x) / pond.rx, (z - pond.z) / pond.rz);
      if (q < 1.25) y = Math.min(y, pond.level - 2.6 * (1 - smooth((q - 0.72) / 0.5)));
    }
    return y;
  };
  const axis = (from: number, to: number, step: number, out: number) => {
    const a: number[] = [];
    for (let v = from; v <= to + 0.01; v += step) a.push(v);
    for (let d = step * 1.5, v = to; v < out; d *= 1.35) a.push((v += d));
    for (let d = step * 1.5, v = from; v > -out; d *= 1.35) a.unshift((v -= d));
    return a;
  };
  function* land(): Generator<unknown, BufferGeometry> {
    const step = small ? 2.8 : 2;
    const ax = axis(-150, 150, step, 900);
    const az = axis(-130, 124, step, 1100);
    const n = ax.length;
    const p = new Float32Array(n * az.length * 3);
    for (let j = 0; j < az.length; j++) {
      for (let i = 0; i < n; i++) p.set([ax[i]!, ground(ax[i]!, az[j]!), az[j]!], (j * n + i) * 3);
      if (j % 4 === 0) yield;
    }
    const index: number[] = [];
    for (let j = 0; j < az.length - 1; j++) for (let i = 0; i < n - 1; i++) index.push(j * n + i, (j + 1) * n + i, j * n + i + 1, j * n + i + 1, (j + 1) * n + i, (j + 1) * n + i + 1);
    yield;
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(p, 3));
    g.setIndex(index);
    g.computeVertexNormals();
    return g;
  }

  /* ---------- Trees: where they stand ---------- */
  interface Tree {
    x: number;
    z: number;
    h: number;
    kind: 0 | 1 | 2 | 3;
    tint: number;
  }
  const inTract = (x: number, z: number) => use.at(1, x, z) > 0.5;
  /** How tall a tree may be before it hides a road or a yard behind it, or throws the whole of its shadow on one. */
  const headroom = (x: number, z: number) => {
    let h = 99;
    for (let d = 4; d <= 24; d += 4) if (use.at(0, x, z - d) > 0.4) h = Math.min(h, d * 0.62);
    for (let d = 4; d <= 16; d += 4) if (use.at(0, x + d * 0.95, z - d * 0.3) > 0.4) h = Math.min(h, d * 0.95);
    return h;
  };
  /** Planted blocks: rows of one age, the way pine is grown here. */
  const planted = [
    { x: -118, z: 84, w: 34, d: 24, a: 0.32, h: 5.4 },
    { x: 142, z: -8, w: 26, d: 34, a: -0.24, h: 7 },
    { x: -152, z: -26, w: 24, d: 32, a: 0.16, h: 8.5 },
    { x: -26, z: -128, w: 34, d: 20, a: -0.1, h: 6.5 },
  ];
  const inBlock = (x: number, z: number, grow = 0) =>
    planted.find((b) => {
      const c = Math.cos(b.a);
      const s = Math.sin(b.a);
      const u = (x - b.x) * c + (z - b.z) * s;
      const v = -(x - b.x) * s + (z - b.z) * c;
      return Math.abs(u) < b.w + grow && Math.abs(v) < b.d + grow;
    });
  function* forest(): Generator<unknown, Tree[]> {
    const u = rng(77);
    const out: Tree[] = [];
    const wet = (x: number, z: number) => x > 10 && x < 130 && (toCreek(x, z) < 5 || Math.hypot((x - pond.x) / (pond.rx + 4), (z - pond.z) / (pond.rz + 4)) < 1);
    const step = small ? 7.4 : 5.9;
    let n = 0;
    for (let z = -330; z < 128; z += z < -150 ? step * 1.3 : step)
      for (let x = -235; x < 236; x += z < -150 ? step * 1.3 : step) {
        if (++n % 400 === 0) yield;
        const px = x + (u() - 0.5) * step * 0.95;
        const pz = z + (u() - 0.5) * step * 0.95;
        const tint = u();
        const pick = u();
        // The camera stands over the near corners; what grows there is never seen.
        if (Math.abs(px) > 105 + (140 - pz) * 0.62) continue;
        if (use.at(0, px, pz) > 0.02 || inTract(px, pz) || inBlock(px, pz, 4) || wet(px, pz)) continue;
        const grass = use.at(2, px, pz) > 0.5;
        if (grass && pick > 0.14) {
          // Brush in the verges, thick in some places and missing in others.
          if (Math.sin(px * 0.13 + pz * 0.05) + Math.sin(pz * 0.19 + px * 0.04) + pick > 1.35) for (let i = 0; i < 3; i++) out.push({ x: px + 3.2 * (u() - 0.5), z: pz + 3.2 * (u() - 0.5), h: 0.5 + 1.4 * u() ** 2, kind: 3, tint: u() });
          continue;
        }
        // Nothing in front of a gate.
        if (plots.some((p) => Math.hypot(px - p.gate[0], (pz - p.gate[1] - 5) * 0.8) < 13)) continue;
        const near = px > 10 && px < 90 ? toCreek(px, pz) : 99;
        const room = headroom(px, pz);
        const age = 11 + 5 * Math.sin(px * 0.031 + 2) * Math.cos(pz * 0.027) + 4.5 * u();
        const h = Math.min(age, room);
        if (h < 2.4) continue;
        const kind = near < 17 && pick < 0.75 ? 2 : pick > 0.93 && !grass ? 2 : h < 7.6 ? 1 : 0;
        out.push({ x: px, z: pz, h: kind === 2 ? Math.min(h, 10) : h, kind, tint });
      }
    for (const b of planted)
      for (let r = -b.w; r <= b.w; r += 4.3)
        for (let s = -b.d; s <= b.d; s += 3.1) {
          if (++n % 400 === 0) yield;
          const px = b.x + r * Math.cos(b.a) - s * Math.sin(b.a) + (u() - 0.5) * 0.5;
          const pz = b.z + r * Math.sin(b.a) + s * Math.cos(b.a) + (u() - 0.5) * 0.7;
          if (use.at(0, px, pz) > 0.02 || use.at(2, px, pz) > 0.5 || inTract(px, pz) || wet(px, pz)) continue;
          out.push({ x: px, z: pz, h: Math.min(b.h * (0.85 + 0.3 * u()), headroom(px, pz)), kind: 1, tint: 0.55 + 0.4 * u() });
        }
    // A few seed trees left standing in the cut.
    for (const [x, z] of [[-43, 66], [-30, 92], [34, 78], [12, 101], [-51, 82], [37, 67]] as const) out.push({ x, z, h: 15 + 2 * u(), kind: 0, tint: u() });
    return out.filter((t) => t.h > 2.2 || t.kind === 3);
  }
  const trees = await pace(forest(), 12);
  await breathe();

  /** What the ground shader reads: driven ground, the cut, grass, and shade under the trees. */
  const shade = plan((g) => {
    g.fillStyle = "rgb(120 0 0 / 0.5)";
    for (const t of trees) {
      g.beginPath();
      g.arc(t.x + 1.2, t.z - 0.4, 1 + t.h * 0.24, 0, 7);
      g.fill();
    }
  });
  for (let i = 0; i < use.data.length; i += 4) use.data[i + 3] = Math.min(255, shade.data[i]! * 1.6);
  const cover = new DataTexture(new Uint8Array(use.data.buffer), use.width, use.height, RGBAFormat);
  cover.magFilter = cover.minFilter = LinearFilter;
  cover.needsUpdate = true;
  await breathe();

  const landMesh = new Mesh(
    await pace(land(), 12),
    dress(new MeshLambertMaterial({ color: "#ffffff" }), {
      uniforms: { uCover: { value: cover }, uBox: { value: new Vector4(MAP.x, MAP.z, MAP.w, MAP.d) } },
      head: "uniform sampler2D uCover; uniform vec4 uBox;",
      colour: `{
  vec2 p = wPos.xz;
  float a = vnoise(p * 0.07), b = vnoise(p * 0.31), c = vnoise(p * 1.1), e = vnoise(p * 3.7);
  vec2 warp = (vec2(b, vnoise(p * 0.29 + 31.0)) - 0.5) * 3.6 + (vec2(c, vnoise(p * 1.1 + 17.0)) - 0.5) * 1.1;
  float ragged = (e - 0.5) * 0.5 + (vnoise(p * 7.0) - 0.5) * 0.3;
  vec2 at = (p + warp - uBox.xy) / uBox.zw;
  vec4 m = texture2D(uCover, at);
  float inside = step(abs(at.x - 0.5), 0.5) * step(abs(at.y - 0.5), 0.5);
  m = mix(vec4(0.0, 0.0, 0.0, 0.75), m, inside);
  vec3 straw = mix(${lin("#3a2c1e")}, ${lin("#665036")}, c * 0.6 + e * 0.4);
  vec3 under = mix(${lin("#26301a")}, ${lin("#4a5228")}, b * 0.5 + e * 0.5);
  vec3 col = mix(straw, under, smoothstep(0.35, 0.65, a * 0.6 + b * 0.4));
  vec3 grass = mix(${lin("#4d5a2a")}, ${lin("#84803f")}, b * 0.55 + c * 0.45);
  grass = mix(grass, ${lin("#5f6a30")}, smoothstep(0.5, 0.8, a)) * (0.82 + 0.36 * e);
  col = mix(col, grass, smoothstep(0.1, 0.9, m.b + ragged * 0.8));
  vec3 cut = mix(${lin("#8a5a38")}, ${lin("#a98a5c")}, smoothstep(0.35, 0.7, b * 0.55 + c * 0.45));
  cut = mix(cut, ${lin("#6d6a35")}, smoothstep(0.55, 0.8, a * 0.5 + c * 0.5) * 0.7);
  cut *= 0.72 + 0.5 * e;
  col = mix(col, cut, smoothstep(0.15, 0.85, m.g + ragged));
  vec3 bare = mix(${lin("#8f6a48")}, ${lin("#b39470")}, c * 0.5 + b * 0.5) * (0.85 + 0.25 * e);
  col = mix(col, bare, smoothstep(0.2, 0.9, m.r + ragged));
  col *= 1.0 - 0.62 * smoothstep(0.0, 0.9, m.a) * (1.0 - smoothstep(0.3, 0.8, m.r));
  // Far off, where no trees are drawn, the ground takes the colour of the tops of trees.
  float far = max(1.0 - inside, smoothstep(230.0, 330.0, -p.y));
  col = mix(col, mix(${lin("#1c2614")}, ${lin("#34401f")}, b), far);
  diffuseColor.rgb = col;
}`,
    }),
  );
  landMesh.receiveShadow = true;
  scene.add(landMesh);
  await breathe();

  /* ---------- Roads, yards and water ---------- */
  /** A strip laid along a line: its cross-section as [offset, lift] pairs. `uv` is metres across and along. */
  function strip(l: P[], cross: [number, number][], y: (x: number, z: number) => number) {
    const n = cross.length;
    const p: number[] = [];
    const uv: number[] = [];
    const index: number[] = [];
    let run = 0;
    l.forEach((q, i) => {
      if (i) run += Math.hypot(q.x - l[i - 1]!.x, q.z - l[i - 1]!.z);
      const d = way(l, i);
      cross.forEach(([off, lift], k) => {
        const x = q.x - d.z * off;
        const z = q.z + d.x * off;
        p.push(x, y(x, z) + lift, z);
        uv.push(off, run);
        if (i && k) {
          const a = (i - 1) * n + k - 1;
          index.push(a, a + 1, a + n, a + 1, a + n + 1, a + n);
        }
      });
    });
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(p), 3));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(uv), 2));
    g.setIndex(index);
    g.computeVertexNormals();
    return g;
  }
  const road = (half: number): [number, number][] => [[-half - 1.3, -0.3], [-half, 0.06], [0, 0.14], [half, 0.06], [half + 1.3, -0.3]];
  const laid = { transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 } as const;
  const paved = dress(new MeshLambertMaterial({ ...laid }), {
    head: "varying vec2 vWay;",
    vhead: "varying vec2 vWay;",
    vertex: "vWay = uv;",
    colour: `{
  float a = abs(vWay.x), n = vnoise(wPos.xz * 2.2), b = vnoise(wPos.xz * 0.35);
  vec3 col = mix(${lin("#4c4a47")}, ${lin("#66625c")}, n * 0.5 + b * 0.5);
  col *= 1.0 - 0.2 * smoothstep(0.75, 0.0, abs(a - 1.35)) - 0.2 * smoothstep(0.75, 0.0, abs(a - 3.0));
  float fw = fwidth(vWay.x);
  float edge = 1.0 - smoothstep(0.1, 0.1 + fw, abs(a - ${(HALF_ROAD - 0.35).toFixed(2)}));
  float mid = (1.0 - smoothstep(0.12, 0.12 + fw, a)) * step(fract(vWay.y / 9.0), 0.52);
  col = mix(col, ${lin("#cfc9b8")}, edge * 0.55);
  col = mix(col, ${lin("#e5b13c")}, mid * 0.9);
  diffuseColor = vec4(col, 1.0 - smoothstep(${HALF_ROAD.toFixed(2)}, ${(HALF_ROAD + 0.9).toFixed(2)}, a + (n - 0.5) * 0.9));
}`,
  });
  const dirt = (half: number) =>
    dress(new MeshLambertMaterial({ ...laid }), {
      head: "varying vec2 vWay;",
      vhead: "varying vec2 vWay;",
      vertex: "vWay = uv;",
      colour: `{
  float a = abs(vWay.x), n = vnoise(wPos.xz * 1.6), b = vnoise(wPos.xz * 0.3), e = vnoise(wPos.xz * 5.0);
  vec3 col = mix(${lin("#9a6a45")}, ${lin("#c39a6e")}, n * 0.4 + b * 0.6) * (0.86 + 0.24 * e);
  float rut = smoothstep(0.55, 0.1, abs(a - ${half > 3.5 ? "1.35" : "0.95"}));
  ${half > 3.5 ? "rut = max(rut, smoothstep(0.5, 0.1, abs(a - 3.0)));" : ""}
  col = mix(col, ${lin("#7d5133")}, rut * 0.55);
  diffuseColor = vec4(col, (1.0 - smoothstep(${(half - 0.5).toFixed(2)}, ${(half + 0.8).toFixed(2)}, a + (n - 0.5) * 1.6)) * 0.96);
}`,
    });
  const lay = (g: BufferGeometry, m: Material, order: number) => {
    const mesh = new Mesh(g, m);
    mesh.receiveShadow = true;
    mesh.renderOrder = order;
    scene.add(mesh);
    return mesh;
  };
  const gravel = dirt(HALF_ROAD);
  lay(strip(tractWay, road(2.6), deck), dirt(2.6), 1);
  for (const p of plots) lay(strip([p.at(0, 9), ...p.access], road(HALF_ROAD), deck), p.name === "Valley" ? paved : gravel, 2);
  lay(strip(main, road(HALF_ROAD), deck), paved, 3);

  /** Yards: hard-packed gravel with a concrete slab for each bay, drawn in the yard's own metres. */
  plots.forEach((p, k) => {
    const w = LANE * 2 + 13;
    const d = p.deep + 2;
    const g = new PlaneGeometry(w, d);
    g.rotateX(-Math.PI / 2);
    g.translate(0, 0, -d / 2 - 1);
    const spots = { value: new Vector4(p.bays, 0, 0, k + 1) };
    const m = dress(new MeshLambertMaterial({ ...laid }), {
      uniforms: { uYard: spots },
      head: `varying vec2 vWay; uniform vec4 uYard;
float slab(vec2 p, vec2 h, float r) { vec2 q = abs(p) - h + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }`,
      vhead: "varying vec2 vWay;",
      vertex: "vWay = vec2(-position.x, -position.z);",
      colour: `{
  vec2 q = vWay; float n = vnoise(wPos.xz * 1.7), b = vnoise(wPos.xz * 0.27), e = vnoise(wPos.xz * 5.5);
  float power = uYard.w < 1.5 ? uPower.y : uYard.w < 2.5 ? uPower.z : uPower.w;
  vec3 col = mix(${lin("#83715a")}, ${lin("#a5937a")}, n * 0.45 + b * 0.55) * (0.88 + 0.2 * e);
  // The one-way lanes, worn smooth.
  float lane = smoothstep(3.6, 1.2, abs(abs(q.x) - ${LANE.toFixed(1)})) * step(8.0, q.y);
  col = mix(col, ${lin("#6c5f4f")}, lane * 0.5);
  float fw = fwidth(q.y) * 1.2;
  float v = (q.y - ${DEEP.toFixed(1)}) / ${BAY.toFixed(1)};
  float in0 = step(0.0, v) * step(v, uYard.x);
  float cy = (fract(v) - 0.5) * ${BAY.toFixed(1)};
  float s = slab(vec2(q.x, cy), vec2(11.4, ${(BAY / 2 - 0.42).toFixed(2)}), 0.5);
  float on = in0 * (1.0 - smoothstep(-0.05, fw, s));
  vec3 slabs = mix(${lin("#a8a596")}, ${lin("#c4bfae")}, b * 0.6 + n * 0.4) * (0.94 + 0.1 * e);
  slabs *= 1.0 - 0.16 * smoothstep(0.8, 0.0, abs(abs(cy) - 1.1));
  col = mix(col, slabs, on);
  float line = in0 * (1.0 - smoothstep(0.13, 0.13 + fw, abs(s + 0.42)));
  col = mix(col, ${lin("#f6e2b0")}, line * 0.85);
  float stop = on * (1.0 - smoothstep(0.24, 0.24 + fw, abs(q.x - 10.2)));
  col = mix(col, ${lin("#f0b04a")}, stop * 0.8);
  col *= mix(0.34, 1.0, power);
  float r = slab(q - vec2(0.0, ${(d / 2 + 1).toFixed(2)}), vec2(${(w / 2 - 1.6).toFixed(2)}, ${(d / 2 - 1.6).toFixed(2)}), 7.0);
  diffuseColor = vec4(col, 1.0 - smoothstep(-1.4, 1.0, r + (n - 0.5) * 2.0));
}`,
    });
    const mesh = lay(g, m, 4);
    mesh.position.set(p.gate[0], p.level + 0.1, p.gate[1]);
    mesh.rotation.y = p.angle;
  });



  const water = dress(new MeshStandardMaterial({ color: "#6f8a80", roughness: 0.1, metalness: 0.75, envMapIntensity: 0.95 }), {
    normal: `{
  vec2 p = wPos.xz * vec2(0.8, 1.5); float t = uTime * 0.6;
  float a = vnoise(p + vec2(t, 0.3 * t)) - vnoise(p + vec2(t + 0.45, 0.3 * t));
  float b = vnoise(p * 1.9 - vec2(0.2 * t, t)) - vnoise(p * 1.9 - vec2(0.2 * t, t + 0.45));
  float c = vnoise(p * 0.24 + t * 0.2) - 0.5;
  normal = normalize(normal + (viewMatrix * vec4(a * 0.6 + c * 0.35, 0.0, b * 0.6 + c * 0.2, 0.0)).xyz);
}`,
    colour: `diffuseColor.rgb *= 0.55 + 0.7 * vnoise(wPos.xz * vec2(0.16, 0.3) + 4.0);`,
  });
  const stream = strip(creek, [[-2.8, 0], [2.8, 0]], (x, z) => deck(x, z) - 1.35);
  const pool = new CylinderGeometry(1, 1, 0.02, 40);
  pool.scale(pond.rx * 1.06, 1, pond.rz * 1.08);
  pool.translate(pond.x, pond.level - 1.1, pond.z);
  for (const g of [stream, pool]) {
    const mesh = new Mesh(g, water);
    mesh.receiveShadow = true;
    scene.add(mesh);
  }
  await breathe();

  /* ---------- Trees: drawn ---------- */
  const leaves = foliage();
  const dense = small ? 0.65 : 1;
  const shapes: TreeShape[] = [
    { h: 14, crown: 0.64, r: 2.7, cards: Math.round(38 * dense), size: 1.62, outline: (t) => Math.sin(Math.PI * (0.22 + 0.74 * t)) ** 0.75, leaf: "pine", trunk: 0.24 },
    { h: 6, crown: 0.94, r: 1.65, cards: Math.round(26 * dense), size: 1.02, outline: (t) => 1.08 - t, leaf: "pine", trunk: 0.13 },
    { h: 9, crown: 0.78, r: 3.3, cards: Math.round(38 * dense), size: 1.75, outline: (t) => Math.sin(Math.PI * (0.24 + 0.66 * t)) ** 0.6, leaf: "broad", trunk: 0.22 },
    { h: 1.6, crown: 1, r: 1.35, cards: Math.round(9 * dense), size: 0.95, outline: () => 0.7, leaf: "broad", trunk: 0.05 },
  ];
  const TINTS = [["#8fae52", "#577a3e", "#b3bf62"], ["#a5bf58", "#769a48", "#c3cd6c"], ["#a9b04c", "#7f9240", "#d59a45"], ["#a3ab50", "#87964a", "#c9a552"]];
  const needles = dress(new MeshLambertMaterial({ map: leaves, alphaTest: 0.42, alphaToCoverage: true, vertexColors: true, side: DoubleSide }), {
    vertex: `{
  float at = instanceMatrix[3].x * 0.21 + instanceMatrix[3].z * 0.13;
  float s = sin(uTime * 0.9 + at) + 0.5 * sin(uTime * 2.1 + at * 3.1 + position.y);
  transformed.xz += vec2(s, s * 0.5) * 0.0011 * position.y * position.y;
}`,
    colour: `{
  // Small copies of the picture lose the tips of the needles; this gives them back. Then tufts, finer than a card.
  float lod = max(0.0, log2(max(length(dFdx(vMapUv)), length(dFdy(vMapUv))) * 512.0));
  float tuft = vnoise(vec2(wPos.x * 2.3 + wPos.y * 1.4, wPos.z * 2.3 - wPos.y * 1.7));
  diffuseColor.a = min(1.0, diffuseColor.a * (1.0 + 0.16 * lod)) - (1.0 - tuft) * 0.34;
  diffuseColor.rgb *= 0.58 + 0.84 * tuft;
}`,
  });
  // Leaves are lit by the round shape of the crown, whichever side of the card faces the camera.
  const soften = needles.onBeforeCompile;
  needles.onBeforeCompile = (sh, r) => {
    soften(sh, r);
    sh.fragmentShader = sh.fragmentShader.replace("#include <normal_fragment_begin>", "float faceDirection = 1.0; vec3 normal = normalize(vNormal); vec3 nonPerturbedNormal = normal;");
  };
  const spot = new Object3D();
  for (const [kind, shape] of shapes.entries()) {
    const list = trees.filter((t) => t.kind === kind);
    const mesh = new InstancedMesh(treeGeometry(shape, 31 + kind), needles, list.length);
    const u = rng(5 + kind);
    const tints = TINTS[kind]!.map((c) => new Color(c));
    const c = new Color();
    list.forEach((t, i) => {
      const s = t.h / shape.h;
      const wide = Math.max(s, 0.55) * (0.86 + 0.3 * u());
      spot.position.set(t.x, ground(t.x, t.z) - 0.15, t.z);
      spot.rotation.set((u() - 0.5) * 0.07, u() * 6.283, (u() - 0.5) * 0.07);
      spot.scale.set(wide, s, wide);
      spot.updateMatrix();
      mesh.setMatrixAt(i, spot.matrix);
      c.copy(tints[0]!).lerp(tints[1]!, smooth(t.tint * 1.6)).lerp(tints[2]!, clamp((t.tint - 0.72) * 2.4, 0, 0.65)).multiplyScalar(0.85 + 0.3 * u());
      mesh.setColorAt(i, c);
    });
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    scene.add(mesh);
    await breathe();
  }

  /* ---------- Everything built ---------- */
  const solid = dress(new MeshStandardMaterial({ vertexColors: true, roughness: 1, metalness: 0 }), {
    vhead: "attribute vec4 look; varying vec4 vLook; varying vec2 vFace;",
    head: "varying vec4 vLook; varying vec2 vFace;",
    vertex: "vLook = look; vFace = uv;",
    colour: `
float zPower = vLook.w < 0.5 ? 1.0 : vLook.w < 1.5 ? uPower.y : vLook.w < 2.5 ? uPower.z : uPower.w;
float lit = vLook.x;
vec3 shine;
{
  float pat = floor(vLook.z + 0.5);
  float dust = vnoise(wPos.xz * 0.6 + wPos.y * 0.9);
  vec3 col = diffuseColor.rgb * (0.86 + 0.26 * dust);
  if (pat == 1.0) col *= 1.0 - 0.42 * rule(vFace.x, 1.15, 0.05) - 0.1 * step(0.5, fract(vFace.x / 9.2));
  else if (pat == 2.0) {
    vec2 cell = floor(vFace / vec2(1.7, 2.1));
    float bar = max(rule(vFace.x, 1.7, 0.16), rule(vFace.y, 2.1, 0.16));
    float some = 0.35 + 0.65 * step(0.3, hash21(cell + 3.7));
    col = mix(${lin("#ffb95c")}, ${lin("#3a332a")}, bar);
    lit *= (1.0 - bar) * some;
  } else if (pat == 3.0) col *= 1.0 - 0.45 * rule(vFace.y, 0.42, 0.05) - 0.2 * rule(vFace.x, 1.3, 0.05);
  else if (pat == 4.0) col *= 1.0 - 0.3 * max(rule(vFace.y, 3.1, 0.06), rule(vFace.x, 3.4, 0.05));
  else if (pat == 5.0) col = mix(col, ${lin("#b8412f")}, step(0.5, fract(vFace.y / 4.5)));
  col *= mix(0.3, 1.0, zPower);
  shine = col * lit * zPower;
  diffuseColor.rgb = col * (1.0 - 0.7 * lit * zPower);
}`,
    rough: "roughnessFactor = vLook.y;",
    metal: "metalnessFactor = vLook.y < 0.22 && vLook.y > 0.15 ? 0.85 : 0.0;",
    emit: "totalEmissiveRadiance += shine * (vLook.w < 0.5 ? 3.0 : 1.35);",
  });
  const stand = (g: BufferGeometry, receive = true) => {
    const mesh = new Mesh(g, solid);
    mesh.castShadow = true;
    mesh.receiveShadow = receive;
    return mesh;
  };
  const MILLS = [sawmill, millFork, pulpMill];
  /** Lamps that shine over the yards: x, y, z and the mill they belong to. */
  const lamps: number[][] = [];
  for (const [i, p] of plots.entries()) {
    const k = new Kit();
    k.zone = i + 1;
    k.base.makeRotationY(p.angle).setPosition(p.gate[0], p.level, p.gate[1]);
    MILLS[i]!(k, p.deep);
    // Posts beyond the far lane and at the gate, each with a lamp, all clear of a turning trailer.
    const post = (x: number, z: number, h: number) => {
      k.tube(V(x, 0, z), V(x, h, z), 0.11, "#4b4f4d", { seg: 5 });
      k.box(x, h, z, 0.9, 0.16, 0.5, "#ffd9a0", { glow: 1 });
      const q = V(x, h, z).applyMatrix4(k.base);
      lamps.push([q.x, q.y, q.z, i + 1]);
    };
    for (let b = 0; b <= p.bays; b += 2) post(-21.4, -(DEEP + b * BAY), 6.4);
    post(8.6, 9.2, 5.4);
    // The booth beside the gate, and the scale house inside the turning lanes with a few pickups by it.
    k.box(-8.8, 0, 9, 2.2, 2.4, 2.2, "#d9cfb8", { pattern: 2, glow: 0.6 });
    k.box(-8.8, 2.4, 9, 2.8, 0.2, 2.8, "#4e5552");
    k.box(6.8, 0, 9.5, 0.5, 1.25, 0.5, "#e8b13b");
    k.box(-4.4, 0, -12.6, 7.6, 2.8, 3.8, "#cfc6b4", { pattern: 2, glow: 0.45 });
    k.box(-4.4, 2.8, -12.6, 8.4, 0.25, 4.6, "#59615d");
    const u = rng(80 + i);
    for (let c = 0; c < 3; c++) {
      const x = 2.6 + c * 2.7;
      const z = -12.4 + (u() - 0.5) * 0.6;
      const paint = ["#8b2f2a", "#d5d8d6", "#3b5468", "#4d5248", "#c9c2ae"][Math.floor(u() * 5)]!;
      k.box(x, 0.35, z, 1.75, 0.72, 4.7, paint, { rough: 0.35 });
      k.box(x, 1.05, z - 0.5, 1.5, 0.62, 1.8, "#1a2225", { rough: 0.12 });
    }
    scene.add(stand(k.build()));
    await breathe();
  }
  {
    // The landing: decks sorted by product, a skidder, power poles along the road, rails on the bridge.
    const k = new Kit();
    const [lx, lz] = landing;
    const at = (x: number, z: number) => deck(x, z) - 0.1;
    k.pile(lx - 20, at(lx - 20, lz + 7), lz + 7, 13, 9, 4.6, "saw", 11, { turn: 0.45 });
    k.pile(lx - 2, at(lx - 2, lz + 15), lz + 15, 12, 8, 3.8, "chip", 12, { turn: 0.3 });
    k.pile(lx + 23, at(lx + 23, lz - 2), lz - 2, 11, 7.5, 3, "pulp", 13, { turn: -0.3, seg: 5 });
    const poles: P[] = [];
    for (let i = 8, run = 0; i < main.length - 8; i++) {
      run += Math.hypot(main[i]!.x - main[i - 1]!.x, main[i]!.z - main[i - 1]!.z);
      if (run < 32) continue;
      run = 0;
      const d = way(main, i);
      poles.push({ x: main[i]!.x - d.z * 8.4, z: main[i]!.z + d.x * 8.4 });
    }
    poles.forEach((p, i) => {
      const y = deck(p.x, p.z);
      const d = way(poles, i);
      k.tube(V(p.x, y - 0.5, p.z), V(p.x, y + 9, p.z), 0.14, "#5a4632", { seg: 5 });
      k.tube(V(p.x + d.z * 1.1, y + 8.4, p.z - d.x * 1.1), V(p.x - d.z * 1.1, y + 8.4, p.z + d.x * 1.1), 0.08, "#5a4632", { seg: 4 });
    });
        // Wires, hanging a little between the poles.
    const wires: number[] = [];
    for (let i = 0; i < poles.length - 1; i++)
      for (const s of [-1, 1]) {
        const [a, b] = [poles[i]!, poles[i + 1]!].map((p, j) => {
          const d = way(poles, i + j);
          return V(p.x + s * d.z, deck(p.x, p.z) + 8.6, p.z - s * d.x);
        }) as [Vector3, Vector3];
        for (let t = 0; t < 8; t++) for (const q of [t / 8, (t + 1) / 8]) wires.push(mix(a.x, b.x, q), mix(a.y, b.y, q) - 4 * 1.1 * q * (1 - q), mix(a.z, b.z, q));
      }
    const wire = new BufferGeometry();
    wire.setAttribute("position", new BufferAttribute(new Float32Array(wires), 3));
    scene.add(new LineSegments(wire, new LineBasicMaterial({ color: "#1b1712", transparent: true, opacity: 0.55 })));
    // A skidder on its way back for another stem.
    const keep = k.base.clone();
    const [sx, sz] = [lx + 19, lz + 14];
    k.base.makeRotationY(2.5).setPosition(sx, deck(sx, sz) + 0.05, sz);
    for (const x of [-1.9, 1.9]) for (const s of [-1, 1]) k.tube(V(x, 0.85, s * 1.05), V(x, 0.85, s * 1.65), 0.85, "#161616", { cap: "#c08a2a", seg: 14 });
    k.box(1.7, 1, 0, 2.6, 0.9, 1.5, "#d9912a", { rough: 0.45 });
    k.box(-0.1, 1, 0, 1.5, 2.1, 1.6, "#22292b", { rough: 0.12 });
    k.box(-0.1, 3.1, 0, 1.8, 0.16, 1.8, "#d9912a", { rough: 0.45 });
    k.box(-1.9, 0.9, 0, 2, 0.8, 1.3, "#d9912a", { rough: 0.45 });
    k.tube(V(-2.6, 1.6, 0), V(-3.7, 2.5, 0), 0.16, "#d9912a", { seg: 5 });
    for (const s of [-0.5, 0, 0.5]) k.tube(V(-3.4, 1.1, s), V(-12.5, 0.25, s * 2.6), 0.24, "#6d4d36", { cap: "#f4b981", seg: 7 });
    k.base = keep;
const over = nearest(main, { x: 36, z: 23 });
    for (const s of [-1, 1]) {
      const side = beside(main.slice(over - 4, over + 5), s * (HALF_ROAD + 0.5));
      side.forEach((p, i) => {
        const y = deck(p.x, p.z);
        k.box(p.x, y - 1.6, p.z, 0.2, 2.6, 0.2, "#b9b4a4");
        const q = side[i + 1];
        if (q) k.tube(V(p.x, y + 0.85, p.z), V(q.x, deck(q.x, q.z) + 0.85, q.z), 0.1, "#cfcab9", { seg: 4 });
      });
    }
    scene.add(stand(k.build()));
  }
  await breathe();

  /* The loader: tracks, and a cab and boom that swing. */
  const swing = new Group();
  {
    const y = "#e2a62c";
    const k = new Kit();
    for (const z of [-1.3, 1.3]) k.box(0, 0, z, 4.4, 0.95, 0.75, "#232323");
    k.box(0, 0.7, 0, 2.6, 0.5, 2, "#3a3a38");
    const base = stand(k.build());
    k.box(-0.7, 1.2, 0, 3.6, 1.3, 2.7, y, { rough: 0.45 });
    k.box(0.5, 2.5, -0.75, 1.7, 1.7, 1.2, "#1b2427", { rough: 0.12 });
    k.box(0.5, 4.15, -0.75, 1.9, 0.18, 1.4, y);
    k.tube(V(0.6, 2.3, 0.5), V(3.4, 6.8, 0.5), 0.27, y, { seg: 6 });
    k.tube(V(3.4, 6.8, 0.5), V(8, 5, 0.5), 0.21, y, { seg: 6 });
    k.tube(V(1.8, 2.6, 0.5), V(3, 5.6, 0.5), 0.12, "#d5d8da", { seg: 6, rough: 0.2 });
    k.tube(V(8, 5, 0.5), V(8, 3.7, 0.5), 0.1, "#2a2a2a", { seg: 5 });
    for (const s of [-1, 1]) k.box(8, 2.9, 0.5 + s * 0.45, 0.5, 1, 0.12, "#2a2a2a");
    for (const [dy, dz] of [[2.9, 0.25], [2.9, 0.75], [3.3, 0.5]] as const) k.tube(V(8 + dz, dy, -5), V(8 - dz * 0.4, dy + 0.05, 6), 0.3, "#7a4b2e", { cap: "#f2b27a", seg: 8 });
    swing.add(stand(k.build()));
    const loader = new Group();
    loader.add(base, swing);
    loader.position.set(landing[0] - 8, deck(landing[0] - 8, landing[1] + 4), landing[1] + 4);
    loader.scale.setScalar(1.15);
    scene.add(loader);
  }

  /* Stumps, and the slash left between them. */
  {
    const u = rng(17);
    const stump = new CylinderGeometry(0.34, 0.44, 0.5, 8);
    stump.translate(0, 0.25, 0);
    const k = new Kit();
    k.add(stump, "#5b402b", null, { cap: "#d6a56c", rough: 1 });
    const stumps: [number, number][] = [];
    const sticks: [number, number][] = [];
    for (let i = 0; i < 2600; i++) {
      const x = -62 + 108 * u();
      const z = 30 + 84 * u();
      if (!inTract(x, z) || use.at(0, x, z) > 0.12) continue;
      if (i % 3) sticks.push([x, z]);
      else stumps.push([x, z]);
    }
    const many = (g: BufferGeometry, list: [number, number][], pose: (o: Object3D) => void) => {
      const mesh = new InstancedMesh(g, solid, list.length);
      list.forEach(([x, z], i) => {
        spot.position.set(x, ground(x, z), z);
        pose(spot);
        spot.updateMatrix();
        mesh.setMatrixAt(i, spot.matrix);
      });
      mesh.receiveShadow = true;
      mesh.castShadow = true;
      scene.add(mesh);
    };
    many(k.build(), stumps.slice(0, small ? 220 : 420), (o) => {
      o.rotation.set(0, u() * 6, 0);
      o.scale.setScalar(0.8 + 0.7 * u());
    });
    k.tube(V(-1.6, 0.16, 0), V(1.6, 0.2, 0.1), 0.11, "#8a6a48", { seg: 4, cap: "#c79b69" });
    k.tube(V(-0.2, 0.2, -0.6), V(0.9, 0.5, 0.9), 0.07, "#6f5538", { seg: 4 });
    many(k.build(), sticks.slice(0, small ? 300 : 800), (o) => {
      o.rotation.set(0, u() * 6, 0);
      o.scale.setScalar(0.5 + 0.9 * u());
    });
  }
  await breathe();

  /* ---------- The gates ---------- */
  const booms = plots.map((p, i) => {
    const k = new Kit();
    for (let j = 0; j < 9; j++) k.box(-0.45 - j * 0.86, -0.13, 0, 0.86, 0.3, 0.2, j % 2 ? "#f2eee2" : "#d33a2c", { rough: 0.5, glow: 0.14 });
    const boom = new Group();
    boom.add(stand(k.build()));
    boom.position.set(6.8, 1.15, 9.5);
    const at = new Group();
    at.add(boom);
    at.position.set(p.gate[0], p.level, p.gate[1]);
    at.rotation.y = p.angle;
    scene.add(at);
    return { boom, angle: 1.35, want: 1.35, i };
  });

  /* ---------- Light laid on the ground ---------- */
  const lightsOut = { transparent: true, depthWrite: false, blending: AdditiveBlending, polygonOffset: true, polygonOffsetFactor: -6, polygonOffsetUnits: -6 } as const;
  /** Round the yard of a mill that has room, with the bay the truck would take. */
  const halos = plots.map((p) => {
    const w = LANE * 2 + 26;
    const d = p.deep + 16;
    const g = new PlaneGeometry(w, d);
    g.rotateX(-Math.PI / 2);
    g.translate(0, 0, -d / 2 + 6);
    const uniforms = { uTime: shared.uTime, on: { value: 0 }, bay: { value: 0 }, size: { value: new Vector2(LANE + 6, p.deep / 2) } };
    const mesh = new Mesh(
      g,
      new ShaderMaterial({
        ...lightsOut,
        uniforms,
        vertexShader: "varying vec2 q; void main() { q = vec2(-position.x, -position.z); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
        fragmentShader: `varying vec2 q; uniform float uTime, on, bay; uniform vec2 size;
float box(vec2 p, vec2 h, float r) { vec2 k = abs(p) - h + r; return length(max(k, 0.0)) + min(max(k.x, k.y), 0.0) - r; }
void main() {
  float d = box(q - vec2(0.0, size.y + 1.0), size, 7.0);
  float beat = 0.8 + 0.2 * sin(uTime * 3.0);
  float edge = exp(-abs(d) * 2.2) * 0.95 + exp(-abs(d) * 0.34) * 0.3;
  float b = box(q - vec2(0.0, bay), vec2(11.4, 2.5), 0.5);
  float run = smoothstep(0.55, 0.9, sin(q.x * 0.9 - uTime * 7.0 - abs(q.y - bay) * 0.9) * 0.5 + 0.5);
  float fill = b < 0.0 ? 0.24 + 0.5 * run : exp(-b * 1.6) * 0.3;
  vec3 c = vec3(1.0, 0.47, 0.17) * edge * beat + vec3(1.0, 0.62, 0.28) * fill;
  gl_FragColor = vec4(c * on, 1.0);
}`,
      }),
    );
    mesh.position.set(p.gate[0], p.level + 0.24, p.gate[1]);
    mesh.rotation.y = p.angle;
    mesh.renderOrder = 6;
    mesh.visible = false;
    scene.add(mesh);
    return { mesh, uniforms, want: 0 };
  });
  /** Round the truck in hand. */
  const ring = (() => {
    const g = new PlaneGeometry(40, 18);
    g.rotateX(-Math.PI / 2);
    const uniforms = { uTime: shared.uTime, on: { value: 0 }, hue: { value: new Color("#fff") } };
    const mesh = new Mesh(
      g,
      new ShaderMaterial({
        ...lightsOut,
        uniforms,
        vertexShader: "varying vec2 q; void main() { q = position.xz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
        fragmentShader: `varying vec2 q; uniform float uTime, on; uniform vec3 hue;
void main() {
  vec2 k = vec2(max(abs(q.x) - ${((NOSE + TAIL) / 2 - 1.6).toFixed(2)}, 0.0), q.y);
  float d = length(k) - 2.85;
  float a = atan(q.y * 3.0, q.x);
  float spin = 0.62 + 0.38 * sin(a * 2.0 - uTime * 3.2);
  float line = exp(-d * d * 26.0) * (1.1 + 1.6 * spin);
  float glow = d > 0.0 ? exp(-d * 0.62) * 0.55 : exp(d * 1.1) * 0.35;
  gl_FragColor = vec4((mix(hue, vec3(1.0), 0.55) * line + hue * glow) * on, 1.0);
}`,
      }),
    );
    mesh.renderOrder = 7;
    mesh.visible = false;
    scene.add(mesh);
    return { mesh, uniforms, want: 0 };
  })();
  /** The way a truck would go, or is going. */
  const MAX = 700;
  const route = (() => {
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(MAX * 6), 3).setUsage(DynamicDrawUsage));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(MAX * 4), 2).setUsage(DynamicDrawUsage));
    const index: number[] = [];
    for (let i = 0; i < MAX - 1; i++) index.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 1, i * 2 + 3, i * 2 + 2);
    g.setIndex(index);
    const uniforms = { uTime: shared.uTime, on: { value: 0 }, len: { value: 1 } };
    const mesh = new Mesh(
      g,
      new ShaderMaterial({
        ...lightsOut,
        side: DoubleSide,
        uniforms,
        vertexShader: "varying vec2 q; void main() { q = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
        fragmentShader: `varying vec2 q; uniform float uTime, on, len;
void main() {
  float side = 1.0 - smoothstep(0.35, 1.0, abs(q.x));
  float dash = smoothstep(0.42, 0.5, abs(fract((q.y + abs(q.x) * 1.6) / 7.0 - uTime * 1.7) - 0.5) * 2.0);
  float ends = smoothstep(0.0, 10.0, q.y) * smoothstep(0.0, 6.0, len - q.y);
  gl_FragColor = vec4(vec3(1.0, 0.55, 0.2) * side * (0.2 + 0.95 * dash) * ends * on, 1.0);
}`,
      }),
    );
    mesh.frustumCulled = false;
    mesh.renderOrder = 5;
    mesh.visible = false;
    scene.add(mesh);
    return { mesh, uniforms, want: 0, key: "" };
  })();

  /* Lamp glare. */
  {
    const quad = new PlaneGeometry(1, 1);
    const g = new InstancedBufferGeometry();
    g.index = quad.index;
    g.setAttribute("position", quad.getAttribute("position"));
    g.setAttribute("lamp", new InstancedBufferAttribute(new Float32Array(lamps.flat()), 4));
    g.instanceCount = lamps.length;
    const mesh = new Mesh(
      g,
      new ShaderMaterial({
        transparent: true,
        depthWrite: false,
        blending: AdditiveBlending,
        uniforms: shared,
        vertexShader: `attribute vec4 lamp; varying vec2 q; varying float p; uniform vec4 uPower;
void main() { q = position.xy * 2.0; p = lamp.w < 1.5 ? uPower.y : lamp.w < 2.5 ? uPower.z : uPower.w;
  vec4 v = viewMatrix * vec4(lamp.xyz, 1.0); v.xy += position.xy * 5.0; v.z += 1.0; gl_Position = projectionMatrix * v; }`,
        fragmentShader: `varying vec2 q; varying float p; void main() { float d = length(q); if (d > 1.0) discard;
  gl_FragColor = vec4(vec3(1.0, 0.68, 0.33) * (pow(1.0 - d, 3.0) * 0.55 + pow(1.0 - d, 12.0) * 1.2) * p, 1.0); }`,
      }),
    );
    mesh.frustumCulled = false;
    mesh.renderOrder = 9;
    scene.add(mesh);
  }

  /* ---------- Smoke, steam and dust ---------- */
  /** Soft round puffs. Each instance holds where it is and how big, and how thick, how warm and which noise it takes. */
  function puffs(n: number, light: string, dark: string) {
    const quad = new PlaneGeometry(1, 1);
    const g = new InstancedBufferGeometry();
    g.index = quad.index;
    g.setAttribute("position", quad.getAttribute("position"));
    const at = new InstancedBufferAttribute(new Float32Array(n * 4), 4).setUsage(DynamicDrawUsage);
    const how = new InstancedBufferAttribute(new Float32Array(n * 2), 2).setUsage(DynamicDrawUsage);
    g.setAttribute("at", at);
    g.setAttribute("how", how);
    g.instanceCount = n;
    const mesh = new Mesh(
      g,
      new ShaderMaterial({
        transparent: true,
        depthWrite: false,
        uniforms: shared,
        vertexShader: `attribute vec4 at; attribute vec2 how; varying vec2 q; varying vec2 h;
void main() { q = position.xy * 2.0; h = how; vec4 v = viewMatrix * vec4(at.xyz, 1.0); v.xy += position.xy * at.w; gl_Position = projectionMatrix * v; }`,
        fragmentShader: `varying vec2 q; varying vec2 h; ${NOISE}
void main() { float d = length(q); float n = vnoise(q * 1.8 + h.y * 37.0) * 0.65 + vnoise(q * 4.1 + h.y * 91.0) * 0.35;
  float a = smoothstep(1.0, 0.15, d + (n - 0.5) * 0.85) * h.x; if (a < 0.003) discard;
  float lit = clamp(0.5 - q.x * 0.42 + q.y * 0.34 + (n - 0.5) * 0.7, 0.0, 1.0);
  gl_FragColor = vec4(mix(${lin(dark)}, ${lin(light)}, lit), a);
  #include <colorspace_fragment>
}`,
      }),
    );
    mesh.frustumCulled = false;
    mesh.renderOrder = 10;
    scene.add(mesh);
    return { at, how, n };
  }
  const valley = plotOf.Valley!;
  const stackTop = (() => {
    const q = valley.at(-STACK.x, valley.deep - STACK.z);
    return V(q.x, valley.level + STACK.y, q.z);
  })();
  const ridge = plotOf.Ridge!;
  const kiln = (() => {
    const q = ridge.at(18, ridge.deep + 28);
    return V(q.x, ridge.level + 6, q.z);
  })();
  const PLUME = small ? 22 : 34;
  const STEAM = small ? 6 : 10;
  const smoke = puffs(PLUME + STEAM, "#fbe2c4", "#77716a");
  const drift = (t: number) => {
    const u = rng(3);
    for (let i = 0; i < PLUME + STEAM; i++) {
      const plume = i < PLUME;
      const life = plume ? 15 : 8;
      const from = plume ? stackTop : kiln;
      const seed = u();
      const wob = u() - 0.5;
      const count = plume ? PLUME : STEAM;
      const k = (t / life + (plume ? i : i - PLUME) / count + seed * 0.02) % 1;
      const age = k * life;
      const on = plume ? shared.uPower.value.w : shared.uPower.value.y;
      const s = plume ? 1 : 0.5;
      smoke.at.setXYZW(i, from.x - (age * 1.9 + age * age * 0.12) * s + wob * age * 0.5, from.y + (age * 2.1 - age * age * 0.05) * s, from.z - age * 1.1 * s + wob * age * 0.4, (2.6 + age * 1.25) * s * 1.2);
      smoke.how.setXY(i, smooth(k * 9) * (1 - k) ** 1.2 * (plume ? 0.85 : 0.36) * on, seed);
    }
    smoke.at.needsUpdate = smoke.how.needsUpdate = true;
  };
  const DUST = small ? 60 : 130;
  const dust = puffs(DUST, "#d8ad7c", "#6d5238");
  const motes = Array.from({ length: DUST }, () => ({ x: 0, y: 0, z: 0, age: 9, life: 1, size: 1, seed: 0, vx: 0, vz: 0 }));
  let mote = 0;
  let stirring = false;
  const puff = (x: number, y: number, z: number, vx: number, vz: number) => {
    const m = motes[(mote = (mote + 1) % DUST)]!;
    Object.assign(m, { x, y, z, age: 0, life: 0.9 + Math.random() * 0.8, size: 2 + Math.random() * 1.6, seed: Math.random(), vx, vz });
    stirring = true;
  };
  /* Mist lying in the low ground and against the far trees. */
  const MIST = small ? 10 : 20;
  const mist = puffs(MIST, "#ffe9c9", "#a9b3a4");
  const banks = Array.from({ length: MIST }, (_, i) => {
    const u = rng(300 + i);
    if (i % 2) {
      const p = creek[Math.floor((0.08 + 0.55 * u()) * creek.length)]!;
      return { x: p.x + (u() - 0.5) * 16, z: p.z, y: deck(p.x, p.z) + 5 + 3 * u(), size: 34 + 22 * u(), thick: 0.13 };
    }
    const x = -170 + 340 * u();
    const z = -135 - 80 * u();
    return { x, z, y: deck(x, z) + 14, size: 70 + 40 * u(), thick: 0.15 };
  });
  const lieLow = (t: number) => {
    banks.forEach((b, i) => {
      mist.at.setXYZW(i, b.x + 9 * Math.sin(t * 0.03 + i * 2.1), b.y, b.z, b.size);
      mist.how.setXY(i, b.thick * (0.7 + 0.3 * Math.sin(t * 0.09 + i)), i * 0.137);
    });
    mist.at.needsUpdate = mist.how.needsUpdate = true;
  };
  const settle = (dt: number) => {
    if (!stirring) return;
    stirring = false;
    motes.forEach((m, i) => {
      m.age += dt;
      const k = m.age / m.life;
      if (k < 1) stirring = true;
      m.x += m.vx * dt;
      m.z += m.vz * dt;
      dust.at.setXYZW(i, m.x, m.y + k * 1.8, m.z, m.size * (1 + k * 1.9));
      dust.how.setXY(i, k < 1 ? smooth(k * 6) * (1 - k) * 0.42 : 0, m.seed);
    });
    dust.at.needsUpdate = dust.how.needsUpdate = true;
  };
  await breathe();

  /* ---------- The trucks ---------- */
  /** A way for a truck, sampled every half metre, with the speed it can hold at each point and where its parts end. */
  interface Track {
    x: Float32Array;
    z: Float32Array;
    n: number;
    limit: Float32Array;
    ends: number[];
    length: number;
  }
  const STEP = 0.5;
  const SPEED = 118;
  const PULL = 150;
  const BRAKE = 130;
  const GRIP = 330;
  function track(parts: P[][]): Track {
    const all: P[] = [];
    const ends: number[] = [];
    const run: number[] = [];
    for (const part of parts) {
      for (const p of part) {
        const q = all[all.length - 1];
        const d = q ? Math.hypot(p.x - q.x, p.z - q.z) : 0;
        if (q && d < 0.02) continue;
        run.push((run[run.length - 1] ?? 0) + d);
        all.push(p);
      }
      ends.push(run[run.length - 1]!);
    }
    const length = run[run.length - 1]!;
    const n = Math.floor(length / STEP) + 1;
    const x = new Float32Array(n);
    const z = new Float32Array(n);
    for (let i = 0, k = 0; i < n; i++) {
      const s = i * STEP;
      while (k < run.length - 2 && run[k + 1]! < s) k++;
      const t = clamp((s - run[k]!) / (run[k + 1]! - run[k]!), 0, 1);
      x[i] = mix(all[k]!.x, all[k + 1]!.x, t);
      z[i] = mix(all[k]!.z, all[k + 1]!.z, t);
    }
    const limit = new Float32Array(n);
    const w = 6;
    for (let i = 0; i < n; i++) {
      const [a, b, c] = [Math.max(0, i - w), i, Math.min(n - 1, i + w)];
      let turn = Math.atan2(z[c]! - z[b]!, x[c]! - x[b]!) - Math.atan2(z[b]! - z[a]!, x[b]! - x[a]!);
      turn = Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn)));
      limit[i] = a === b || b === c ? SPEED : Math.min(SPEED, Math.sqrt(GRIP / Math.max(0.001, turn / (w * STEP))));
    }
    limit[n - 1] = 2;
    for (let i = n - 2; i >= 0; i--) limit[i] = Math.min(limit[i]!, Math.sqrt(limit[i + 1]! ** 2 + 2 * BRAKE * STEP));
    return { x, z, n, limit, ends, length };
  }
  /** The point `s` metres along; before the start and past the end it runs straight on. */
  const along = (t: Track, s: number, out: Vector3) => {
    const f = s / STEP;
    const i = clamp(Math.floor(f), 0, t.n - 2);
    const k = f - i;
    out.x = t.x[i]! + (t.x[i + 1]! - t.x[i]!) * k;
    out.z = t.z[i]! + (t.z[i + 1]! - t.z[i]!) * k;
    out.y = deck(out.x, out.z) + 0.16;
    return out;
  };
  /** How long the drive takes at full pace. */
  const lasts = (t: Track, from: number) => {
    let v = 0;
    let time = 0;
    for (let i = Math.floor(from / STEP); i < t.n; i++) {
      v = Math.max(3, Math.min(t.limit[i]!, Math.sqrt(v * v + 2 * PULL * STEP)));
      time += STEP / v;
    }
    return time;
  };
  type Leg = { kind: "exit" | "leg" | "enter" | "turn"; mill: string };
  interface Rig {
    id: string;
    kind: Kind;
    cab: Group;
    trailer: Group;
    mill: string;
    bay: number;
    path: Track;
    legs: Leg[];
    s: number;
    v: number;
    /** Seconds it brakes or stands before it drives on, and how much faster than full pace it runs. */
    hold: number;
    pace: number;
    moving: boolean;
    roll: number;
  }
  const parked = (mill: string, bay: number) => {
    const p = plotOf[mill]!;
    return track([[p.at(PARK - 26, p.bay(bay)), p.at(PARK, p.bay(bay))]]);
  };
  const cabs = {} as Record<Kind, BufferGeometry>;
  const loads = {} as Record<Kind, BufferGeometry>;
  for (const [i, k] of (["saw", "chip", "pulp"] as const).entries()) {
    cabs[k] = tractorParts(k);
    loads[k] = trailerParts(k, 40 + i);
    await breathe();
  }
  const rigs: Rig[] = trucks.map(([id, kind]) => {
    const cab = new Group();
    const trailer = new Group();
    cab.add(stand(cabs[kind]));
    trailer.add(stand(loads[kind]));
    cab.scale.setScalar(TS);
    trailer.scale.setScalar(TS);
    cab.matrixAutoUpdate = trailer.matrixAutoUpdate = false;
    scene.add(cab, trailer);
    return { id, kind, cab, trailer, mill: "", bay: 0, path: undefined as unknown as Track, legs: [], s: 0, v: 0, hold: 0, pace: 1, moving: false, roll: Math.random() };
  });
  const rigOf = Object.fromEntries(rigs.map((r) => [r.id, r]));
  /* What the headlights throw on the ground ahead of a truck under way. */
  const beams = (() => {
    const g = new PlaneGeometry(17, 9);
    g.rotateX(-Math.PI / 2);
    g.translate(8.5, 0, 0);
    const mesh = new InstancedMesh(
      g,
      new ShaderMaterial({
        ...lightsOut,
        vertexShader: "varying vec2 q; varying float on; void main() { q = uv; on = instanceColor.r; gl_Position = projectionMatrix * modelViewMatrix * instanceMatrix * vec4(position, 1.0); }",
        fragmentShader: `varying vec2 q; varying float on; void main() { float w = abs(q.y - 0.5) * 2.0; float spread = 0.42 + 0.58 * q.x;
  float a = smoothstep(spread, spread * 0.25, w) * pow(1.0 - q.x, 1.7) * smoothstep(0.0, 0.3, q.x); gl_FragColor = vec4(vec3(1.0, 0.82, 0.52) * a * on * 0.8, 1.0); }`,
      }),
      rigs.length,
    );
    mesh.frustumCulled = false;
    mesh.renderOrder = 8;
    rigs.forEach((_, i) => mesh.setColorAt(i, new Color(0, 0, 0)));
    scene.add(mesh);
    const glow = rigs.map(() => 0);
    const c = new Color();
    const m = new Matrix4();
    return (dt: number) => {
      let any = false;
      rigs.forEach((r, i) => {
        const was = glow[i]!;
        glow[i] = mix(was, r.moving && r.hold <= 0 ? 1 : 0, 1 - Math.exp(-dt * 5));
        if (glow[i]! < 0.004 && was < 0.004) return;
        any = true;
        mesh.setColorAt(i, c.setRGB(glow[i]!, 0, 0));
        m.copy(r.cab.matrix);
        m.elements[12] += m.elements[0]! * 5.6;
        m.elements[13] += m.elements[1]! * 5.6 + 0.1;
        m.elements[14] += m.elements[2]! * 5.6;
        mesh.setMatrixAt(i, m);
      });
      mesh.visible = any;
      if (any) mesh.instanceMatrix.needsUpdate = mesh.instanceColor!.needsUpdate = true;
    };
  })();
  const [pa, pb, ax, ay, az] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)];
  /** Stands a part of a truck between two points of its way, its own origin `lead` metres ahead of the first. */
  const seat = (g: Group, rear: Vector3, front: Vector3, lead: number) => {
    ax.copy(front).sub(rear).normalize();
    az.copy(ax).cross(UP).normalize();
    ay.copy(az).cross(ax);
    g.matrix.makeBasis(ax, ay, az).scale(g.scale);
    g.matrix.setPosition(rear.x + ax.x * lead, rear.y + ax.y * lead, rear.z + ax.z * lead);
    g.matrixWorldNeedsUpdate = true;
  };
  const place = (r: Rig) => {
    seat(r.cab, along(r.path, r.s, pa), along(r.path, r.s + 4.55 * TS, pb), 0);
    along(r.path, r.s, pb);
    pb.y += 0.05;
    seat(r.trailer, along(r.path, r.s - 11.2 * TS, pa), pb, pa.distanceTo(pb));
  };
  const goTo = (r: Rig, mill: string, bay: number) => {
    const b = plotOf[mill]!;
    const last: [P[], Leg] = [enter(b, bay), { kind: "enter", mill }];
    const travel = (a: Plot): [P[], Leg] => (a === b ? [roundabout(a), { kind: "turn", mill }] : [leg(a, b), { kind: "leg", mill }]);
    let keep: P[] = [];
    let keptLegs: Leg[] = [];
    let next: [P[], Leg][];
    if (!r.moving) {
      const a = plotOf[r.mill]!;
      next = [[exitFrom(a, r.bay), { kind: "exit", mill: r.mill }], travel(a), last];
      r.s = 0;
      r.v = 0;
    } else {
      // Under way: finish this part of the drive, then go on from where it leads.
      const now = r.path.ends.findIndex((e) => r.s < e - 1);
      const at = now < 0 ? r.legs.length - 1 : now;
      const here = r.legs[at]!;
      const from = Math.max(0, r.s - 30);
      const until = r.path.ends[at]!;
      for (let i = Math.ceil(from / STEP); i * STEP <= until && i < r.path.n; i++) keep.push({ x: r.path.x[i]!, z: r.path.z[i]! });
      r.s -= Math.ceil(from / STEP) * STEP;
      keptLegs = [here];
      const a = plotOf[here.mill]!;
      if (here.kind === "exit") next = [travel(a), last];
      else if (here.kind === "enter") next = [[exitFrom(a, r.bay), { kind: "exit", mill: here.mill }], travel(a), last];
      else if (a === b) next = [last];
      else next = [[uturn(a), { kind: "exit", mill: here.mill }], travel(a), last];
    }
    r.path = track([...(keep.length ? [keep] : []), ...next.map(([p]) => p)]);
    r.legs = [...keptLegs, ...next.map(([, l]) => l)];
    r.mill = mill;
    r.bay = bay;
    r.moving = true;
  };

  type Motion = Pick<Rig, "path" | "s" | "v" | "hold" | "pace">;
  const advance = (m: Motion, dt: number) => {
    for (let left = dt; left > 1e-6; ) {
      const h = Math.min(left, 0.006);
      left -= h;
      const k = h * m.pace;
      if (m.hold > 0) {
        m.hold -= h;
        m.v = Math.max(0, m.v - 420 * k);
      } else m.v = Math.max(3, Math.min(m.v + PULL * k, m.path.limit[clamp(Math.floor(m.s / STEP), 0, m.path.n - 1)]!));
      m.s = Math.min(m.path.length, m.s + m.v * k);
    }
  };

  /* Before trucks set off, each drive is run through ahead of time and holds back until it is clear of the others. */
  const TICK = 0.03;
  const BODY = 10;
  /** Where a truck's two bodies are at each tick: middle, direction and half length of each. */
  const foresee = (m: Motion) => {
    const at: Motion = { path: m.path, s: m.s, v: m.v, hold: m.hold, pace: m.pace };
    const out: number[] = [];
    const point = (s: number): [number, number] => {
      const f = s / STEP;
      const i = clamp(Math.floor(f), 0, m.path.n - 2);
      return [mix(m.path.x[i]!, m.path.x[i + 1]!, f - i), mix(m.path.z[i]!, m.path.z[i + 1]!, f - i)];
    };
    for (let t = 0; t < 400; t++) {
      for (const [a, b] of [[-1, NOSE], [-TAIL, -1]] as const) {
        const [px, pz] = point(at.s + a);
        const [qx, qz] = point(at.s + b);
        const l = Math.hypot(qx - px, qz - pz) || 1;
        out.push((px + qx) / 2, (pz + qz) / 2, (qx - px) / l, (qz - pz) / l, (b - a) / 2);
      }
      if (at.s >= m.path.length - 0.02) break;
      advance(at, TICK);
    }
    return out;
  };
  /** How deep two bodies overlap, with a little room to spare around each. */
  const overlap = (a: number[], i: number, b: number[], j: number) => {
    const dx = a[i]! - b[j]!;
    const dz = a[i + 1]! - b[j + 1]!;
    if (dx * dx + dz * dz > (a[i + 4]! + b[j + 4]! + 3.4) ** 2) return 0;
    let least = Infinity;
    for (const [o, k] of [[a, i], [b, j]] as const)
      for (const side of [0, 1]) {
        const x = side ? -o[k + 3]! : o[k + 2]!;
        const z = side ? o[k + 2]! : o[k + 3]!;
        let reach = 0;
        for (const [q, n] of [[a, i], [b, j]] as const) reach += q[n + 4]! * Math.abs(q[n + 2]! * x + q[n + 3]! * z) + 1.62 * Math.abs(-q[n + 3]! * x + q[n + 2]! * z);
        const d = reach - Math.abs(dx * x + dz * z);
        if (d <= 0) return 0;
        least = Math.min(least, d);
      }
    return least;
  };
  /** How much one drive runs into the others, added up over time; it stops counting past `enough`. */
  const clash = (a: number[], others: number[][], enough: number) => {
    let sum = 0;
    for (const b of others) {
      const n = Math.max(a.length, b.length);
      for (let t = 0; t < n; t += BODY) {
        const i = Math.min(t, a.length - BODY);
        const j = Math.min(t, b.length - BODY);
        const dx = a[i]! - b[j]!;
        const dz = a[i + 1]! - b[j + 1]!;
        if (dx * dx + dz * dz > 2500) continue;
        sum += Math.max(overlap(a, i, b, j), overlap(a, i, b, j + 5), overlap(a, i + 5, b, j), overlap(a, i + 5, b, j + 5));
        if (sum >= enough) return sum;
      }
    }
    return sum;
  };
  const schedule = (go: Rig[]) => {
    const rest = rigs.filter((r) => !go.includes(r)).map(foresee);
    const underWay = go.filter((r) => r.v > 0);
    const left = (r: Rig) => r.path.length - r.s;
    const orders = underWay.length ? [[...go].sort((a, b) => left(a) - left(b)), [...go].sort((a, b) => left(b) - left(a)), go] : [go];
    let best = { cost: Infinity, holds: [] as [Rig, number][] };
    for (const order of orders) {
      const seen = [...rest];
      const holds: [Rig, number][] = [];
      let cost = 0;
      for (const r of order) {
        let least = { bad: Infinity, hold: 0, way: [] as number[] };
        for (let hold = 0; hold < 3.6; hold += 0.06) {
          const way = foresee({ path: r.path, s: r.s, v: r.v, pace: r.pace, hold });
          const bad = clash(way, seen, least.bad);
          if (bad < least.bad) least = { bad, hold, way };
          if (bad === 0) break;
        }
        seen.push(least.way);
        holds.push([r, least.hold]);
        cost += least.bad * 100 + least.way.length / BODY;
      }
      // A second look for those turned round on the road, now that everyone's drive is known.
      if (cost > 1e4 || underWay.length)
        for (const [n, [r, had]] of holds.entries()) {
          const own = rest.length + n;
          const others = seen.filter((_, i) => i !== own);
          let least = { bad: clash(seen[own]!, others, Infinity), hold: had };
          if (least.bad === 0) continue;
          cost -= least.bad * 100;
          for (let hold = 0; hold < 3.6 && least.bad > 0; hold += 0.06) {
            const way = foresee({ path: r.path, s: r.s, v: r.v, pace: r.pace, hold });
            const bad = clash(way, others, least.bad);
            if (bad < least.bad) {
              least = { bad, hold };
              seen[own] = way;
            }
          }
          cost += least.bad * 100;
          holds[n] = [r, least.hold];
        }
      if (cost < best.cost) best = { cost, holds };
    }
    for (const [r, hold] of best.holds) r.hold = hold;
  };

  let state = first;
  let settled = false;
  /** Gives every truck a bay. One that stays keeps its own. */
  const assign = (plan: Plan, jump: boolean) => {
    const taken = Object.fromEntries(plots.map((p) => [p.name, new Set<number>()]));
    const go: Rig[] = [];
    for (const r of rigs) {
      if (plan[r.id] === r.mill) taken[r.mill]!.add(r.bay);
      else go.push(r);
    }
    // Those nearest a gate leave first and take the far bays, so nobody waits behind a truck that is turning in.
    if (!jump) go.sort((a, b) => a.bay - b.bay || a.id.localeCompare(b.id));
    const free = Object.fromEntries(
      plots.map((p) => {
        const bays: number[] = [];
        const want = go.filter((r) => plan[r.id] === p.name).length;
        for (let bay = 0; bays.length < want; bay++) if (!taken[p.name]!.has(bay)) bays.push(bay);
        return [p.name, jump ? bays.reverse() : bays];
      }),
    );
    for (const r of go) {
      const mill = plan[r.id]!;
      const bay = free[mill]!.pop()!;
      if (jump || !r.mill) {
        r.mill = mill;
        r.bay = bay;
        r.path = parked(mill, bay);
        r.s = r.path.length;
        r.moving = false;
        place(r);
        continue;
      }
      goTo(r, mill, bay);
    }
    if (!go.length) return;
    renderer.shadowMap.needsUpdate = true;
    if (jump || !go.some((r) => r.moving)) return;
    // The world is small and the wait short: a drive takes between two and three seconds, and all keep one pace.
    const pace = Math.max(...go.map((r) => lasts(r.path, r.s) / clamp(1.8 + r.path.length / 460, 1.9, 2.7)));
    for (const r of go) {
      r.v *= r.pace / pace;
      r.pace = pace;
    }
    schedule(go);
  };

  const [qa, qb, qc] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)];
  const drive = (dt: number) => {
    let moving = false;
    for (const r of rigs) {
      if (!r.moving) continue;
      moving = true;
      advance(r, dt);
      // Dust off the dirt roads.
      r.roll += dt * r.v * 0.11;
      if (r.roll > 1 && !small) {
        r.roll = 0;
        along(r.path, r.s - 11 * TS, qc);
        if (Math.abs(qc.x) < 160 && use.at(0, qc.x, qc.z) > 0.2) puff(qc.x + (Math.random() - 0.5) * 2, qc.y + 0.7, qc.z + (Math.random() - 0.5) * 2, 1.5, -0.8);
      }
      if (r.s >= r.path.length - 0.02) {
        r.path = parked(r.mill, r.bay);
        r.s = r.path.length;
        r.v = 0;
        r.moving = false;
      }
      place(r);
    }
    if (moving) renderer.shadowMap.needsUpdate = true;
    return moving;
  };

  /* ---------- What the state looks like ---------- */
  const power = [1, 1, 1];
  const showRoute = () => {
    const r = rigOf[state.held];
    const key = r && state.aim && state.open.includes(state.aim) && !r.moving ? `${r.id}${r.mill}${state.aim}` : "";
    route.want = key ? 1 : 0;
    if (!key || key === route.key) return;
    route.key = key;
    const a = plotOf[r!.mill]!;
    const b = plotOf[state.aim]!;
    const t = track([exitFrom(a, r!.bay), leg(a, b), enter(b, freeBay(state.aim))]);
    const n = Math.min(MAX, Math.floor(t.length / 1) + 1);
    const pos = route.mesh.geometry.getAttribute("position") as BufferAttribute;
    const uv = route.mesh.geometry.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < n; i++) {
      along(t, i, qa);
      along(t, i + 0.5, qb);
      const d = Math.hypot(qb.x - qa.x, qb.z - qa.z) || 1;
      const nx = (-(qb.z - qa.z) / d) * 1.15;
      const nz = ((qb.x - qa.x) / d) * 1.15;
      pos.setXYZ(i * 2, qa.x - nx, qa.y + 0.2, qa.z - nz);
      pos.setXYZ(i * 2 + 1, qa.x + nx, qa.y + 0.2, qa.z + nz);
      uv.setXY(i * 2, -1, i);
      uv.setXY(i * 2 + 1, 1, i);
    }
    pos.needsUpdate = uv.needsUpdate = true;
    route.mesh.geometry.setDrawRange(0, (n - 1) * 6);
    route.uniforms.len.value = n;
  };
  const freeBay = (mill: string) => {
    const taken = new Set(rigs.filter((r) => r.mill === mill).map((r) => r.bay));
    let bay = 0;
    while (taken.has(bay)) bay++;
    return bay;
  };
  const ease = (dt: number) => {
    const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
    plots.forEach((p, i) => {
      const shut = state.shut === p.name;
      power[i] = mix(power[i]!, shut ? 0 : 1, reduced ? 1 : 1 - Math.exp(-dt * 4));
      const g = booms[i]!;
      const was = g.angle;
      // A closed gate still lifts for the trucks on their way out.
      const passing = rigs.some((r) => r.moving && r.legs.some((l, n) => l.mill === p.name && l.kind !== "leg" && r.s - TAIL - 6 < r.path.ends[n]!));
      g.want = shut && !passing ? 0 : 1.35;
      g.angle = mix(g.angle, g.want, reduced ? 1 : 1 - Math.exp(-dt * (g.want ? 9 : 5)));
      if (Math.abs(was - g.angle) > 0.0005) renderer.shadowMap.needsUpdate = true;
      g.boom.rotation.z = -g.angle;
      const h = halos[i]!;
      h.want = state.open.includes(p.name) ? (state.aim === p.name ? 1.25 : 0.62) : 0;
      h.uniforms.on.value = mix(h.uniforms.on.value, h.want, k);
      h.mesh.visible = h.uniforms.on.value > 0.01;
      if (h.want) h.uniforms.bay.value = p.bay(freeBay(p.name));
    });
    shared.uPower.value.set(1, power[0]!, power[1]!, power[2]!);
    const r = rigOf[state.over];
    ring.want = r ? (state.held === r.id ? 1 : 0.55) : 0;
    ring.uniforms.on.value = mix(ring.uniforms.on.value, ring.want, reduced ? 1 : 1 - Math.exp(-dt * 11));
    ring.mesh.visible = ring.uniforms.on.value > 0.01;
    if (r) {
      ring.uniforms.hue.value.set(PAINT[r.kind]);
      along(r.path, r.s + NOSE, qa);
      along(r.path, r.s - TAIL, qb);
      ring.mesh.position.copy(qa).lerp(qb, 0.5).setY(Math.max(qa.y, qb.y) + 0.22);
      ring.mesh.rotation.y = Math.atan2(-(qa.z - qb.z), qa.x - qb.x);
    }
    route.uniforms.on.value = mix(route.uniforms.on.value, route.want, k);
    route.mesh.visible = route.uniforms.on.value > 0.01;
  };

  /* ---------- Camera ---------- */
  let width = 1;
  let height = 1;
  const HOME = { yaw: 9, pitch: 37 };
  const eye = { yaw: HOME.yaw, pitch: HOME.pitch, wantYaw: HOME.yaw, wantPitch: HOME.pitch, dist: 300, touched: false };
  const aimAt = V(5, 0, -18);
  const placeCamera = (dt: number, t: number) => {
    const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
    eye.yaw = mix(eye.yaw, eye.wantYaw, k);
    eye.pitch = mix(eye.pitch, eye.wantPitch, k);
    const idle = reduced || eye.touched ? 0 : 1.1 * Math.sin(t * 0.13);
    const a = ((eye.yaw + idle) * Math.PI) / 180;
    const b = (eye.pitch * Math.PI) / 180;
    camera.position.set(aimAt.x + eye.dist * Math.cos(b) * Math.sin(a), aimAt.y + eye.dist * Math.sin(b), aimAt.z + eye.dist * Math.cos(b) * Math.cos(a));
    camera.lookAt(aimAt);
    camera.updateMatrixWorld();
  };

  /* ---------- Labels ---------- */
  const tagOf = (className: string) => {
    const el = document.createElement("div");
    el.className = `label3d wb-tag ${className}`;
    tagLayer.append(el);
    return { el, html: "", w: 0, h: 0 };
  };
  type Tag = ReturnType<typeof tagOf>;
  const millTags = plots.map((p) => {
    const t = tagOf("of-mill");
    t.el.addEventListener("click", () => hooks.send(p.name));
    t.el.addEventListener("pointerenter", () => hooks.look("", p.name));
    t.el.addEventListener("pointerleave", () => hooks.look("", ""));
    return t;
  });
  const truckTag = tagOf("of-truck off");
  const write = (t: Tag, html: string) => {
    if (t.html === html) return;
    t.html = html;
    t.el.innerHTML = html;
    t.w = 0;
  };
  /** The panels laid over the scene, as boxes in its pixels. */
  let panels: DOMRect[] = [];
  const anchors = [V(2, 13, -15), V(2, 11, -13), V(14, 11, -13)].map((v, i) => {
    const p = plots[i]!;
    const q = p.at(-v.x, p.deep - v.z);
    return V(q.x, p.level + v.y, q.z);
  });
  const flat = V(0, 0, 0);
  const screen = (p: Vector3) => {
    flat.copy(p).project(camera);
    return { x: (flat.x * 0.5 + 0.5) * width, y: (0.5 - flat.y * 0.5) * height };
  };
  /** Stands a label over its point, inside the view and clear of the panels: under one if there is room, else beside it. */
  const pin = (t: Tag, at: Vector3, lift: number) => {
    if (!t.w) {
      t.w = t.el.offsetWidth;
      t.h = t.el.offsetHeight;
    }
    const s = screen(at);
    let x = clamp(s.x - t.w / 2, 8, width - t.w - 8);
    let y = Math.max(8, s.y - lift - t.h);
    for (const b of panels) {
      if (x > b.right + 8 || x + t.w < b.left - 8 || y > b.bottom + 8 || y + t.h < b.top - 8) continue;
      if (b.bottom + 8 + t.h < s.y + 14) y = b.bottom + 8;
      else x = (b.left + b.right) / 2 < width / 2 ? b.right + 8 : b.left - 8 - t.w;
    }
    t.el.style.transform = `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0)`;
    t.el.style.setProperty("--stem", `${Math.max(0, s.y - y - t.h).toFixed(0)}px`);
    t.el.style.setProperty("--at", `${clamp(s.x - x, 12, t.w - 12).toFixed(0)}px`);
  };
  const placeTags = () => {
    plots.forEach((_, i) => pin(millTags[i]!, anchors[i]!, small ? 8 : 20));
    const r = rigOf[state.over];
    truckTag.el.classList.toggle("off", !r);
    if (!r) return;
    // Beside the cab, on its left as seen here, so that it covers no other truck.
    if (!truckTag.w) {
      truckTag.w = truckTag.el.offsetWidth;
      truckTag.h = truckTag.el.offsetHeight;
    }
    along(r.path, r.s + NOSE, qa).y += 2;
    const p = screen(qa);
    const x = p.x - truckTag.w - 14 > 6 ? p.x - truckTag.w - 14 : p.x + 14;
    truckTag.el.style.transform = `translate3d(${x.toFixed(1)}px, ${(p.y - truckTag.h / 2).toFixed(1)}px, 0)`;
  };

  /* ---------- Pointing ---------- */
  const ray = new Ray();
  const hit = V(0, 0, 0);
  /** The truck nearest a point on screen, within `reach` pixels, or else the mill under it. */
  const find = (x: number, y: number, reach: number): [truck: string, mill: string] => {
    let best = reach;
    let truck = "";
    for (const r of rigs) {
      along(r.path, r.s + NOSE, qa).y += 1.8;
      along(r.path, r.s - TAIL, qb).y += 1.8;
      const a = screen(qa);
      const b = screen(qb);
      const len = (b.x - a.x) ** 2 + (b.y - a.y) ** 2 || 1;
      const t = clamp(((x - a.x) * (b.x - a.x) + (y - a.y) * (b.y - a.y)) / len, 0, 1);
      const d = Math.hypot(a.x + (b.x - a.x) * t - x, a.y + (b.y - a.y) * t - y);
      if (d < best) [best, truck] = [d, r.id];
    }
    ray.origin.copy(camera.position);
    ray.direction.set((x / width) * 2 - 1, 1 - (y / height) * 2, 0.5).unproject(camera).sub(camera.position).normalize();
    let mill = "";
    for (const p of plots) {
      // Where the ray meets the yard, and where it meets the height of the roofs behind it.
      for (const h of [0, 9]) {
        const k = (p.level + h - ray.origin.y) / ray.direction.y;
        ray.at(k, hit);
        const { u, v } = p.back(hit.x, hit.z);
        if (Math.abs(u) < (h ? 27 : 24) && v > (h ? p.deep : -4) && v < p.deep + (h ? 24 : 4)) mill = p.name;
      }
    }
    return [truck, mill];
  };
  const at = { x: 0, y: 0, on: false, moved: false };
  const touch = { down: false, drag: false, x: 0, y: 0 };
  const local = (e: PointerEvent) => {
    const b = canvas.getBoundingClientRect();
    return [e.clientX - b.left, e.clientY - b.top] as const;
  };
  canvas.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" && e.button) return;
    Object.assign(touch, { down: true, drag: false, x: e.clientX, y: e.clientY });
  });
  canvas.addEventListener("pointermove", (e) => {
    [at.x, at.y] = local(e);
    at.on = e.pointerType === "mouse" && !touch.down;
    at.moved = true;
    if (!touch.down) return ticker.poke();
    const dx = e.clientX - touch.x;
    const dy = e.clientY - touch.y;
    if (!touch.drag && Math.hypot(dx, dy) < 6) return;
    if (!touch.drag) canvas.setPointerCapture(e.pointerId);
    touch.drag = eye.touched = true;
    touch.x = e.clientX;
    touch.y = e.clientY;
    eye.wantYaw = clamp(eye.wantYaw - dx * 0.16, -42, 42);
    eye.wantPitch = clamp(eye.wantPitch + dy * 0.12, 27, 64);
    ticker.poke();
  });
  const lift = (e: PointerEvent) => {
    const tap = touch.down && !touch.drag && e.type === "pointerup";
    touch.down = false;
    if (!tap) return;
    const [x, y] = local(e);
    const [truck, mill] = find(x, y, e.pointerType === "mouse" ? 13 : 24);
    // With a truck in hand a tap in a yard that has room sends it there, even when another truck stands under the finger.
    if (state.held && mill && state.open.includes(mill) && truck !== state.held) hooks.send(mill);
    else if (truck) hooks.pick(truck);
    else if (state.held && !mill) hooks.pick(state.held);
  };
  canvas.addEventListener("pointerup", lift);
  canvas.addEventListener("pointercancel", lift);
  canvas.addEventListener("pointerleave", () => {
    at.on = false;
    at.moved = false;
    hooks.look("", "");
  });
  const point = () => {
    if (!at.moved) return;
    at.moved = false;
    if (!at.on) return;
    const [truck, mill] = find(at.x, at.y, 13);
    const sends = !!state.held && state.open.includes(mill) && truck !== state.held;
    canvas.style.cursor = truck || sends ? "pointer" : "";
    hooks.look(sends ? "" : truck, state.held ? mill : "");
  };

  /* ---------- Frames ---------- */
  let clock = 0;
  const draw = (dt: number) => {
    clock += dt;
    shared.uTime.value = clock;
    if (settled) drive(dt);
    settle(dt);
    beams(dt);
    drift(clock + 40);
    lieLow(clock);
    swing.rotation.y = 2.1 + 0.55 * Math.sin(clock * 0.32) + 0.2 * Math.sin(clock * 0.81);
    ease(dt || 1 / 60);
    placeCamera(dt || 1 / 60, clock);
    point();
    renderer.render(scene, camera);
    placeTags();
  };
  const ticker = loop(view, draw, false);
  const measure = () => {
    const v = view.getBoundingClientRect();
    panels = [...(view.parentElement?.querySelectorAll(".hud-card") ?? [])]
      .map((el) => el.getBoundingClientRect())
      .filter((b) => b.bottom > v.top && b.top < v.bottom - 4)
      .map((b) => new DOMRect(b.x - v.x, b.y - v.y, b.width, b.height));
  };
  for (const el of view.parentElement?.querySelectorAll(".hud-card") ?? []) new ResizeObserver(measure).observe(el);

  assign(first.plan, true);
  state = first;
  plots.forEach((p, i) => {
    if (first.shut === p.name) power[i] = 0;
    write(millTags[i]!, first.tags[p.name]!);
  });
  void document.fonts?.ready.then(() => [...millTags, truckTag].forEach((t) => (t.w = 0)));
  placeCamera(1, 0);
  renderer.shadowMap.needsUpdate = true;
  await Promise.race([renderer.compileAsync(scene, camera), new Promise((res) => setTimeout(res, 4000))]);
  fit(
    canvas,
    (w, h, ratio) => {
      width = w;
      height = h;
      renderer.setPixelRatio(ratio);
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      // Far enough back to hold all three mills, however narrow the frame.
      const half = Math.tan((camera.fov * Math.PI) / 360);
      const tall = w / h < 1.25;
      eye.dist = Math.max((tall ? 104 : 121) / (half * camera.aspect), 68 / half);
      if (!eye.touched) {
        eye.pitch = eye.wantPitch = tall ? 45 : HOME.pitch;
        eye.yaw = eye.wantYaw = tall ? 24 : HOME.yaw;
      }
      camera.updateProjectionMatrix();
      for (const t of [...millTags, truckTag]) t.w = 0;
      measure();
      draw(0);
      ticker.poke();
    },
    small ? 2 : 1.5,
  );
  settled = true;
  ticker.running = !reduced;

  return {
    show(next) {
      const moved = rigs.some((r) => next.plan[r.id] !== r.mill);
      state = next;
      if (moved) assign(next.plan, reduced);
      plots.forEach((p, i) => {
        const t = millTags[i]!;
        write(t, next.tags[p.name]!);
        t.el.classList.toggle("open", next.open.includes(p.name));
        t.el.classList.toggle("aim", next.aim === p.name);
        t.el.classList.toggle("shut", next.shut === p.name);
      });
      if (next.tag) write(truckTag, next.tag);
      showRoute();
      ticker.poke();
    },
  };
}
