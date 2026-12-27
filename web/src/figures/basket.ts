/**
 * The wood basket: a tract being logged, its roads, twelve loaded log trucks and three mills, early in the morning.
 *
 * It shows what haul.ts tells it and reports what was clicked; it knows no prices. The land, the mills and the trucks
 * are built here from boxes, tubes and noise, merged into a few dozen draws. Trucks follow real paths: out of the bay,
 * round the yard, down the road in the right-hand lane and into the next bay, tractor and trailer each on the path.
 */
import {
  ACESFilmicToneMapping, AdditiveBlending, BackSide, BufferAttribute, BufferGeometry, CatmullRomCurve3, Color,
  CylinderGeometry, DataTexture, DirectionalLight, DoubleSide, DynamicDrawUsage, Fog, Group, HemisphereLight,
  LineBasicMaterial, LineSegments, InstancedBufferAttribute, InstancedBufferGeometry, InstancedMesh, LinearFilter, Matrix4, Mesh,
  MeshLambertMaterial, MeshStandardMaterial, Object3D, PCFSoftShadowMap, PerspectiveCamera, PlaneGeometry, Ray,
  RGBAFormat, Scene, ShaderChunk, ShaderMaterial, SphereGeometry, Vector2, Vector3, Vector4,
  type Material,
} from "three";
import type { Plan } from "../model/dispatch";
import { BAY, DEEP, landing, LANE, mainRoad, tractRoad, trucks, yards, type Kind, type Yard } from "./haul";
import { compileEach, compileShadows, reflections } from "../nature/light";
import { cutter, machines } from "../nature/machines";
import { Kit, UP, V } from "./kit";
import { logLoader, OUT, skidder, trail } from "./crew";
import { booth, MILLS, scaleHouse, STACK, type Works } from "./mills";
import { pickup } from "../machines/skidder";
import { $, breathe, clamp, fit, loop, mix, pace, reduced, rng, smooth } from "./lib";
import { FRONT, HITCH, load as loadOf, REAR, STEER_X, TIRE, tractoring, trailing, wheel, WHEELS } from "../machines/fleet";
import { Piece } from "../machines/parts";
import { KIND, stand as standOf } from "../nature/stand";
import { rendererFor } from "./renderer";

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
  /** Stands the camera somewhere else, for stills. `near` is a share of the usual distance. */
  stand(yaw: number, pitch: number, x: number, z: number, near: number): void;
  /** Works the landing on by so many seconds, for stills and checks. Says what its truck is doing. */
  skip(seconds: number): string;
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

const NOSE = FRONT;
const TAIL = REAR;
/** Where a parked truck's drive axles stand along its bay. */
const PARK = 2.7;
/** The drives are a time-lapse: at full pace a second on screen is this many seconds on the road. */
const LAPSE = 8;
const HALF_ROAD = 5;
const LANE_OFF = 2.65;
const PAINT: Record<Kind, string> = { saw: "#e8843a", chip: "#e3bf3f", pulp: "#45b482" };
/** The same colours as a coat of truck enamel. */
const ENAMEL: Record<Kind, string> = { saw: "#d9601a", chip: "#d9a915", pulp: "#178a58" };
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
/** Beyond the landing the road swings round, so that trucks come back to the loader facing the way out. */
const swingRound = (() => {
  const [q, p] = [tractRoad[tractRoad.length - 1]!, tractRoad[tractRoad.length - 2]!];
  const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
  const [u, v] = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
  return spline(([[0, 0], [9, -3.4], [19, -9], [30, -9.5], [37, -1], [34, 9], [24, 11.5], [12, 5.4], [0, 0]] as const).map(([a, b]) => [q[0] + a * u - b * v, q[1] + a * v + b * u]), 1);
})();
/** Where the load stands while it is built up, and the loader beside it. The road runs straight here. */
const loading = (() => {
  const [a, b] = [tractRoad[3]!, tractRoad[5]!];
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const out = { x: -(b[0] - a[0]) / l, z: -(b[1] - a[1]) / l };
  const load = { x: tractRoad[4]![0], z: tractRoad[4]![1] };
  // The boom points at the trailer when it is at rest, and the truck faces the loader's right hand.
  const toward = { x: out.z, z: -out.x };
  return { load, truck: { x: load.x + 5.1 * out.x, z: load.z + 5.1 * out.z }, loader: { x: load.x - OUT * toward.x, z: load.z - OUT * toward.z }, heading: Math.atan2(-toward.z, toward.x) };
})();
const skid = (() => {
  const c = new CatmullRomCurve3(trail.map(([x, z]) => new Vector3(x, 0, z)), true, "centripetal");
  return c.getSpacedPoints(360).map((v) => ({ x: v.x, z: v.z }));
})();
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
/** The landing is graded flat for the loader. */
const landingLevel = roll(4, 45);
/** The surface people drive on: rolling ground, level at each mill. */
function deck(x: number, z: number) {
  let y = roll(x, z);
  for (const p of plots) {
    const d = outside(p, x, z);
    if (d < 26) y = mix(p.level, y, smooth(d / 26));
  }
  const pad = Math.hypot(x - 4, z - 45);
  if (pad < 32) y = mix(landingLevel, y, smooth((pad - 16) / 16));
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
type Pen = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;
type Paint = (g: Pen) => void;
/**
 * A canvas the processor draws on, off the page where the browser has one: the first drawing on a canvas element of
 * this kind took 60 to 75 ms more than the same drawing on an OffscreenCanvas, which comes to the same pixels.
 */
function pen(width: number, height: number): Pen {
  const off = typeof OffscreenCanvas === "function" ? new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true }) : null;
  if (off) return off;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  return canvas.getContext("2d", { willReadFrequently: true })!;
}
/** Paints with metres for units and reads the picture back. */
function plan(paint: Paint) {
  const g = pen(MAP.w * MAP.k, MAP.d * MAP.k);
  const { canvas } = g;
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
const trace = (g: Pen, l: P[], width: number, colour: string) => {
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
const block = (g: Pen, p: Plot, u: number, v0: number, v1: number, colour: string, mid = 0) => {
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
  trace(g, swingRound, 7, "#a00");
  trace(g, skid, 4.4, "#900");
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
  // Nothing grows in front of the Ridge mill's log deck.
  g.beginPath();
  g.ellipse(-56, -52, 17, 14, 0, 0, 7);
  g.fill();
};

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

export async function basket(view: HTMLElement, first: Shown, hooks: Hooks): Promise<Basket | null> {
  const canvas = $<HTMLCanvasElement>(view, "canvas");
  const tagLayer = $(view, ".scene-labels");
  const small = innerWidth < 800;
  // Opening the graphics context takes the browser a while, so it gets a turn of its own.
  await breathe();
  const renderer = await rendererFor(canvas);
  if (!renderer) return null;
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
  const haze = new Fog(FOG, 250, 820);
  scene.fog = haze;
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
    scene.environment = await reflections(renderer, room, 0.02);
    scene.environmentIntensity = 0.4;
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
  lay(strip(swingRound, road(2.6), deck), dirt(2.6), 1);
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
  const sunColour = new Color("#ffcf9c").multiplyScalar(5.2);
  const wood = await standOf(renderer, SUN, small ? { w: 64, h: 112, yaws: 7, all: false } : { w: 96, h: 168, yaws: 9, all: true }, shared, {
    sun: sunColour, sky: new Color("#a3bcc4").multiplyScalar(1.9), earth: new Color("#4a4128").multiplyScalar(1.55),
  });
  scene.add(
    wood.plant(
      trees.map((t) => ({
        x: t.x, y: ground(t.x, t.z) - 0.12, z: t.z, h: t.h, tint: t.tint,
        kind: t.kind === 3 ? KIND.brush : t.kind === 2 ? KIND.creek : t.h < 8 ? KIND.young : t.h < 13.4 ? KIND.pole : KIND.mature,
      })),
      5,
    ),
  );
  const spot = new Object3D();
  await breathe();

  /* ---------- Everything built ---------- */
  const solid = dress(new MeshStandardMaterial({ vertexColors: true, roughness: 1, metalness: 0 }), {
    vhead: "attribute vec4 look; attribute vec3 livery; varying vec4 vLook; varying vec2 vFace; varying vec3 vLivery;",
    head: "varying vec4 vLook; varying vec2 vFace; varying vec3 vLivery;",
    vertex: "vLook = look; vFace = uv; vLivery = livery;",
    colour: `
float zPower = vLook.w < 0.5 ? 1.0 : vLook.w < 1.5 ? uPower.y : vLook.w < 2.5 ? uPower.z : uPower.w;
float lit = vLook.x;
vec3 shine;
{
  float pat = floor(vLook.z + 0.5);
  float dust = vnoise(wPos.xz * 0.6 + wPos.y * 0.9);
  vec3 col = diffuseColor.rgb * (0.86 + 0.26 * dust);
  if (pat == 1.0) col *= 1.0 - 0.4 * rule(vFace.x, 0.3, 0.03) - 0.1 * rule(vFace.x, 0.9, 0.02) - 0.16 * smoothstep(0.6, 0.95, vnoise(vec2(vFace.x * 1.6, vFace.y * 0.16 + 3.0)));
  else if (pat == 2.0) {
    // By day most panes mirror the sky, and a few have a lamp behind them.
    vec2 cell = floor(vFace / vec2(1.05, 1.0));
    float bar = max(rule(vFace.x, 1.05, 0.07), rule(vFace.y, 1.0, 0.07));
    float some = step(0.6, hash21(cell + 3.7));
    col = mix(mix(vec3(0.035, 0.05, 0.06), ${lin("#ffb95c")} * (0.5 + 0.5 * hash21(cell)), some), ${lin("#2a2b2a")}, bar);
    lit *= (1.0 - bar) * some;
  } else if (pat == 3.0) col *= 1.0 - 0.45 * rule(vFace.y, 0.42, 0.05) - 0.2 * rule(vFace.x, 1.3, 0.05);
  else if (pat == 4.0) col *= 1.0 - 0.3 * max(rule(vFace.y, 3.1, 0.06), rule(vFace.x, 3.4, 0.05));
  else if (pat == 7.0) {
    // Plates of bark with dark furrows between them, and patches knocked off by the machines.
    float near = smoothstep(0.35, 0.12, fwidth(vFace.y));
    float plate = vnoise(vFace * vec2(5.0, 9.0)) * 0.6 + vnoise(vFace * vec2(13.0, 21.0)) * 0.4;
    col *= mix(1.0, 0.45 + 1.1 * plate, near);
    col = mix(col, vec3(0.30, 0.165, 0.08), smoothstep(0.7, 0.78, vnoise(vFace * vec2(2.1, 0.8) + 7.0)) * 0.8);
  } else if (pat == 8.0) {
    float r = vFace.x, w = fwidth(r) * 9.0;
    float ring = smoothstep(0.4, 0.9, fract(pow(r, 1.4) * 9.0));
    col *= mix(1.0, 0.72, ring * (1.0 - smoothstep(0.3, 1.0, w)));
    col = mix(col * vec3(0.72, 0.6, 0.5), col, smoothstep(0.18, 0.3, r));
    col = mix(col, vec3(0.13, 0.085, 0.06), smoothstep(0.92, 0.97, r));
  } else if (pat == 9.0) col = vLivery;
  else if (pat == 10.0) {
    // Lamps in the roof light the floor inside; the far wall and the machines are dim shapes.
    float h = vFace.y, shape = smoothstep(0.35, 0.6, vnoise(vec2(vFace.x * 1.1, 3.0))) * step(h, 1.2 + 1.6 * vnoise(vec2(floor(vFace.x * 1.4), 8.0)));
    col = mix(vec3(0.75, 0.43, 0.19), vec3(0.10, 0.07, 0.05), smoothstep(0.1, 3.8, h));
    col = mix(col, vec3(0.035, 0.03, 0.028), shape * 0.75);
  } else if (pat == 11.0) col *= 1.0 - 0.55 * rule(vFace.y, 0.17, 0.045);
  else if (pat == 13.0) col *= 1.0 - 0.3 * rule(vFace.y, 0.2, 0.02);
  else if (pat == 12.0) col *= 1.0 - 0.22 * rule(vFace.y, 2.4, 0.03) - 0.12 * smoothstep(0.55, 0.9, vnoise(vec2(vFace.x * 1.3, vFace.y * 0.12)));
  else if (pat == 5.0) col = mix(col, ${lin("#b8412f")}, step(0.5, fract(vFace.y / 4.5)));
  col *= mix(0.3, 1.0, zPower);
  shine = col * lit * zPower;
  diffuseColor.rgb = col * (1.0 - 0.7 * lit * zPower);
}`,
    rough: "roughnessFactor = vLook.y;",
    metal: "metalnessFactor = vLook.z > 5.5 && vLook.z < 6.5 ? 0.92 : vLook.z < 0.5 && vLook.y < 0.22 && vLook.y > 0.15 ? 0.85 : 0.0;",
    emit: "totalEmissiveRadiance += shine * (vLook.w < 0.5 ? 3.0 : 1.35);",
  });
  const stand = (g: BufferGeometry, receive = true) => {
    const mesh = new Mesh(g, solid);
    mesh.castShadow = true;
    mesh.receiveShadow = receive;
    return mesh;
  };
  const rust = await machines().catch(() => null);
  const cut = rust && cutter(rust, small);
  /** What moves at each mill, and how long that mill has run. */
  const running: { works: Works; base: Matrix4; meshes: InstancedMesh[]; clock: number }[] = [];
  const cars: { m: Matrix4; paint: string }[] = [];
  /** Lamps that shine over the yards: x, y, z and the mill they belong to. */
  const lamps: number[][] = [];
  for (const [i, p] of plots.entries()) {
    const k = new Kit();
    k.zone = i + 1;
    k.base.makeRotationY(p.angle).setPosition(p.gate[0], p.level, p.gate[1]);
    const works = await MILLS[i]!(k, p.deep, cut, breathe);
    // A mill, its moving parts and its yard together held a phone's page for about 180 ms.
    await breathe();
    const base = k.base.clone();
    // One moving part at a time: a debarking drum alone is 112 slots and a gear.
    const meshes: InstancedMesh[] = [];
    for (const w of works.movers) {
      const own = new Kit();
      own.zone = i + 1;
      w.build(own);
      const mesh = new InstancedMesh(own.build(), solid, w.count);
      mesh.instanceMatrix.setUsage(DynamicDrawUsage);
      mesh.castShadow = w.count < 12;
      mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      scene.add(mesh);
      meshes.push(mesh);
      await breathe();
    }
    running.push({ works, base, meshes, clock: 40 });
    await breathe();
    // Posts beyond the far lane and at the gate, each with a lamp, all clear of a turning trailer.
    const post = (x: number, z: number, h: number) => {
      k.tube(V(x, 0, z), V(x, h, z), 0.11, "#4b4f4d", { seg: 5 });
      k.box(x, h, z, 0.9, 0.16, 0.5, "#ffd9a0", { glow: 1 });
      const q = V(x, h, z).applyMatrix4(k.base);
      lamps.push([q.x, q.y, q.z, i + 1]);
    };
    for (let b = 0; b <= p.bays; b += 2) post(-21.4, -(DEEP + b * BAY), 6.4);
    post(8.6, 9.2, 5.4);
    booth(k, -8.8, 9);
    k.box(6.8, 0, 9.5, 0.5, 1.25, 0.5, "#e8b13b");
    scaleHouse(k, -4.4, -12.6);
    const u = rng(80 + i);
    for (let c = 0; c < 3; c++) {
      const m = new Matrix4().makeRotationY(Math.PI / 2 + (u() - 0.5) * 0.06 + (u() < 0.4 ? Math.PI : 0)).setPosition(2.6 + c * 2.7, 0, -12.4 + (u() - 0.5) * 0.6);
      cars.push({ m: m.premultiply(base), paint: ["#7c1a14", "#d5d8d6", "#27435a", "#3d4239", "#b9b2a0", "#17191b"][Math.floor(u() * 6)]! });
    }
    scene.add(stand(k.build()));
    await breathe();
  }
  {
    // The landing: decks sorted by product, power poles along the road, rails on the bridge.
    const k = new Kit();
    const [lx, lz] = landing;
    const at = (x: number, z: number) => deck(x, z) - 0.1;
    // Each half of a deck of logs is a turn of its own: the three together took about 190 ms at phone size with the
    // processor slowed four times, and a deck alone 63 to 66.
    for (const _ of k.piling(lx - 20, at(lx - 20, lz + 7), lz + 7, 13, 9, 4.6, "saw", 11, { turn: 0.45 })) await breathe();
    await breathe();
    for (const _ of k.piling(lx + 1, at(lx + 1, lz + 19), lz + 19, 12, 8, 3.8, "chip", 12, { turn: 0.3 })) await breathe();
    await breathe();
    for (const _ of k.piling(lx + 27, at(lx + 27, lz + 1), lz + 1, 11, 7.5, 3, "pulp", 13, { turn: -0.3 })) await breathe();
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

  {
    const k = new Kit();
    k.take(pickup());
    const g = k.build();
    g.setAttribute("livery", new InstancedBufferAttribute(Float32Array.from(cars.flatMap((c) => new Color(c.paint).toArray())), 3));
    const mesh = new InstancedMesh(g, solid, cars.length);
    cars.forEach((c, i) => mesh.setMatrixAt(i, c.m));
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    scene.add(mesh);
  }
  await breathe();
  /* Stumps, and the slash left between them. */
  {
    const u = rng(17);
    // A stump is cut close to the ground and flares into its roots.
    const stump = new CylinderGeometry(0.17, 0.2, 0.28, 10, 2);
    stump.translate(0, 0.14, 0);
    const rim = stump.getAttribute("position");
    for (let i = 0; i < rim.count; i++) {
      if (rim.getY(i) > 0.05) continue;
      const root = 1 + 0.5 * Math.max(0, Math.cos(Math.atan2(rim.getZ(i), rim.getX(i)) * 4 + 0.6));
      rim.setXYZ(i, rim.getX(i) * root, rim.getY(i) - 0.04, rim.getZ(i) * root);
    }
    stump.computeVertexNormals();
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
    many(k.build(), stumps.slice(0, small ? 320 : 800), (o) => {
      o.rotation.set(0, u() * 6, 0);
      o.scale.setScalar(0.8 + 0.7 * u());
    });
    // The top of a pine, cut off where the stem gets too thin to sell, lying on its broken limbs. The needles have browned.
    const NEEDLES = ["#6d5a2c", "#7a5a2a", "#4d5528", "#5d4a26"];
    const limb = (from: Vector3, to: Vector3, tufts: number) => {
      k.tube(from, to, 0.022, "#5a4431", { seg: 3 });
      for (let q = 0; q < tufts; q++) {
        const base = from.clone().lerp(to, 0.5 + (0.5 * q) / tufts);
        k.tube(base, base.clone().add(V((u() - 0.3) * 0.5, 0.06 + 0.16 * u(), (u() - 0.5) * 0.6)), 0.05, NEEDLES[Math.floor(u() * 4)]!, { seg: 3, rough: 1 });
      }
    };
    k.tube(V(-1.9, 0.14, 0), V(-0.2, 0.2, 0.03), 0.07, "#6b4d37", { seg: 5, cap: "#d6a56c" });
    k.tube(V(-0.2, 0.2, 0.03), V(2, 0.3, 0.12), 0.04, "#6b4d37", { seg: 4 });
    for (let j = 0; j < 9; j++) {
      const t = j / 8;
      const side = j % 2 ? 1 : -1;
      const reach = (1.25 - 0.75 * t) * (0.6 + 0.6 * u());
      const from = V(-0.9 + 2.7 * t, 0.17 + 0.12 * t, 0.1 * t);
      limb(from, from.clone().add(V(0.5 * reach, j % 3 ? 0.02 - 0.08 * t : 0.45 * reach, side * reach)), 3);
    }
    many(k.build(), sticks.slice(0, small ? 140 : 380), (o) => {
      o.rotation.set((u() - 0.5) * 0.2, u() * 6.28, (u() - 0.5) * 0.08);
      o.scale.setScalar(0.6 + 0.6 * u());
    });
    // Loose limbs the skidder shook off.
    for (let j = 0; j < 3; j++) {
      const a = u() * 6.28;
      const from = V((u() - 0.5) * 1.4, 0.05, (u() - 0.5) * 1.4);
      limb(from, from.clone().add(V(1.1 * Math.cos(a), 0.1, 1.1 * Math.sin(a))), 2);
    }
    many(k.build(), sticks.slice(small ? 140 : 380, small ? 280 : 800), (o) => {
      o.rotation.set(0, u() * 6.28, 0);
      o.scale.setScalar(0.6 + 0.7 * u());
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
    n: number;
    kind: Kind;
    /** Where the tractor and the trailer stand. */
    cab: Matrix4;
    trailer: Matrix4;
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
    /** How far the body leans out of a turn and dips under the brakes, and how fast, in radians and road seconds. */
    lean: number;
    leaning: number;
    dip: number;
    dipping: number;
  }
  const parked = (mill: string, bay: number) => {
    const p = plotOf[mill]!;
    return track([[p.at(PARK - 26, p.bay(bay)), p.at(PARK, p.bay(bay))]]);
  };
  const rigs: Rig[] = trucks.map(([id, kind], n) => ({
    id, n, kind, cab: new Matrix4(), trailer: new Matrix4(), mill: "", bay: 0, path: undefined as unknown as Track, legs: [], s: 0, v: 0, hold: 0, pace: 1, moving: false, roll: Math.random(), lean: 0, leaning: 0, dip: 0, dipping: 0,
  }));
  /** The truck at the landing. It takes no part in the plan. */
  const guest: Rig = {
    id: "", n: rigs.length, kind: "saw", cab: new Matrix4(), trailer: new Matrix4(), mill: "", bay: 0, path: undefined as unknown as Track, legs: [], s: 0, v: 0, hold: 0, pace: 0.24, moving: false, roll: 0, lean: 0, leaning: 0, dip: 0, dipping: 0,
  };
  const fleet = [...rigs, guest];
  /** One shape drawn once for every truck, or every wheel. */
  const many = (g: BufferGeometry, n: number, livery?: string[]) => {
    if (livery) g.setAttribute("livery", new InstancedBufferAttribute(Float32Array.from(livery.flatMap((c) => new Color(c).toArray())), 3));
    const mesh = new InstancedMesh(g, solid, n);
    mesh.instanceMatrix.setUsage(DynamicDrawUsage);
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  };
  const shapeOf = (fill: (k: Kit) => void) => {
    const k = new Kit();
    fill(k);
    return k.build();
  };
  // The tractor, the largest of these, took up to 250 ms in one go at phone size with the processor slowed four times.
  const tractorKit = new Kit();
  const tractorParts = new Piece();
  for (const _ of tractoring(tractorParts)) await breathe();
  await breathe();
  tractorKit.take(tractorParts);
  await breathe();
  const tractors = many(tractorKit.build(), fleet.length, fleet.map((r) => (r === guest ? "#ddd6c4" : ENAMEL[r.kind])));
  await breathe();
  const trailerParts = new Piece();
  for (const _ of trailing(trailerParts)) await breathe();
  const trailers = many(shapeOf((k) => k.take(trailerParts)), fleet.length);
  await breathe();
  const loadsOf = {} as Record<Kind, { mesh: InstancedMesh; of: Rig[] }>;
  for (const [i, kind] of (["saw", "chip", "pulp"] as const).entries()) {
    const of = rigs.filter((r) => r.kind === kind);
    const shape = await loadOf(kind, rng(60 + i));
    loadsOf[kind] = { mesh: many(shapeOf((k) => k.logs(shape)), of.length), of };
    await breathe();
  }
  const round = small ? 18 : 26;
  const singles = many(shapeOf((k) => k.take(wheel(false, round))), fleet.length * WHEELS.filter((w) => !w.dual).length);
  const duals = many(shapeOf((k) => k.take(wheel(true, round))), fleet.length * WHEELS.filter((w) => w.dual).length);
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
        m.copy(r.cab);
        m.elements[12] += m.elements[0]! * NOSE;
        m.elements[13] += m.elements[1]! * NOSE + 0.1;
        m.elements[14] += m.elements[2]! * NOSE;
        mesh.setMatrixAt(i, m);
      });
      mesh.visible = any;
      if (any) mesh.instanceMatrix.needsUpdate = mesh.instanceColor!.needsUpdate = true;
    };
  })();
  const [pa, pb, ax, ay, az] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)];
  /** Stands a part of a truck between two points of its way, its own origin `lead` metres ahead of the first. */
  const seat = (m: Matrix4, rear: Vector3, front: Vector3, lead: number) => {
    ax.copy(front).sub(rear).normalize();
    az.copy(ax).cross(UP).normalize();
    ay.copy(az).cross(ax);
    m.makeBasis(ax, ay, az).setPosition(rear.x + ax.x * lead, rear.y + ax.y * lead, rear.z + ax.z * lead);
  };
  const [body, part, bed] = [new Matrix4(), new Matrix4(), new Matrix4()];
  /** The body rides on its springs: it turns about a point under the frame, and the wheels stay on the road. */
  const ride = (m: Matrix4, lean: number, dip: number) => body.copy(m).multiply(part.makeRotationZ(dip).setPosition(0, 0.7, 0)).multiply(part.makeRotationX(lean).setPosition(0, 0, 0)).multiply(part.makeTranslation(0, -0.7, 0));
  const AFT = HITCH + (WHEELS[6]!.x + WHEELS[8]!.x) / 2;
  const place = (r: Rig) => {
    seat(r.cab, along(r.path, r.s, pa), along(r.path, r.s + STEER_X, pb), 0);
    // The kingpin is fixed to the tractor. The trailer's axles follow the same way behind it.
    const e = r.cab.elements;
    pb.set(e[12]! + e[0]! * HITCH, e[13]! + e[1]! * HITCH, e[14]! + e[2]! * HITCH);
    seat(r.trailer, along(r.path, r.s + AFT, pa), pb, pa.distanceTo(pb));
    tractors.setMatrixAt(r.n, ride(r.cab, r.lean, r.dip));
    trailers.setMatrixAt(r.n, ride(r.trailer, r.lean * 1.3, r.dip * 0.4));
    const { mesh, of } = loadsOf[r.kind];
    if (r === guest) bed.copy(body);
    else mesh.setMatrixAt(of.indexOf(r), body);
    // The front wheels point along the road under them, the inner one more sharply, and every wheel turns as it rolls.
    along(r.path, r.s + STEER_X - 0.4, pa);
    along(r.path, r.s + STEER_X + 0.4, pb);
    const [dx, dz] = [pb.x - pa.x, pb.z - pa.z];
    const steer = Math.atan2(dx * e[2]! - dz * e[0]!, dx * e[0]! + dz * e[2]!);
    const spin = (r.s / TIRE) % (Math.PI * 2);
    let [one, two] = [r.n * 2, r.n * 8];
    for (const w of WHEELS) {
      let turn = -w.s * (Math.PI / 2);
      if (w.steers && Math.abs(steer) > 1e-4) turn += Math.atan(STEER_X / (STEER_X / Math.tan(steer) + w.z));
      body.copy(w.towed ? r.trailer : r.cab).multiply(part.makeRotationY(turn).setPosition(w.x, TIRE, w.z)).multiply(part.makeRotationX(-w.s * spin).setPosition(0, 0, 0));
      if (w.dual) duals.setMatrixAt(two++, body);
      else singles.setMatrixAt(one++, body);
    }
    for (const mesh of [tractors, trailers, loadsOf[r.kind].mesh, singles, duals]) mesh.instanceMatrix.needsUpdate = true;
  };
  /** The load leans out of a bend and the nose dips under the brakes, each on its springs. */
  const sway = (r: Rig, was: number, dt: number) => {
    const road = dt * LAPSE * r.pace;
    if (road <= 0) return;
    const speed = r.v / LAPSE;
    along(r.path, r.s - 2, pa);
    along(r.path, r.s, pb);
    along(r.path, r.s + 2, qa);
    const bend = Math.atan2((pb.x - pa.x) * (qa.z - pb.z) - (pb.z - pa.z) * (qa.x - pb.x), (pb.x - pa.x) * (qa.x - pb.x) + (pb.z - pa.z) * (qa.z - pb.z)) / 2;
    const [side, push] = [speed * speed * bend, (r.v - was) / LAPSE / road];
    // A loaded log truck leans about eight degrees for each g, at half a cycle a second.
    const n = Math.max(1, Math.ceil(road / 0.02));
    for (let i = 0, h = road / n; i < n; i++) {
      r.leaning += (-10 * (r.lean + side * 0.0142) - 2.4 * r.leaning) * h;
      r.lean += r.leaning * h;
      r.dipping += (-40 * (r.dip - push * 0.004) - 5 * r.dipping) * h;
      r.dip += r.dipping * h;
    }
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
      const h = Math.min(left, 0.012);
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
  const TICK = 0.06;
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
    const rest = fleet.filter((r) => !go.includes(r)).map(foresee);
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
        for (let hold = 0; hold < 7; hold += 0.12) {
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
          for (let hold = 0; hold < 7 && least.bad > 0; hold += 0.12) {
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
    // A drive takes four to six seconds on screen, and all keep one pace.
    const pace = Math.max(...go.map((r) => lasts(r.path, r.s) / clamp(3.4 + r.path.length / 210, 4, 6)));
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
      const was = r.v;
      advance(r, dt);
      sway(r, was, dt);
      // Dust off the dirt roads.
      r.roll += dt * r.v * 0.11;
      if (r.roll > 1 && !small) {
        r.roll = 0;
        along(r.path, r.s + AFT, qc);
        if (Math.abs(qc.x) < 160 && use.at(0, qc.x, qc.z) > 0.2) puff(qc.x + (Math.random() - 0.5) * 2, qc.y + 0.7, qc.z + (Math.random() - 0.5) * 2, 1.5, -0.8);
      }
      if (r.s >= r.path.length - 0.02) {
        r.path = parked(r.mill, r.bay);
        r.s = r.path.length;
        r.v = r.lean = r.leaning = r.dip = r.dipping = 0;
        r.moving = false;
      }
      place(r);
    }
    if (moving) renderer.shadowMap.needsUpdate = true;
    return moving;
  };

  /* ---------- The crew at the landing ---------- */
  const site = { scene, solid, small, deck, rest: breathe };
  const level = deck(loading.load.x, loading.load.z) + 0.16;
  const loads = await logLoader(site, cut ?? (() => []), rust, V(loading.loader.x, level, loading.loader.z), loading.heading);
  const drag = await skidder(site, skid, (x, y, z) => puff(x + (Math.random() - 0.5), y, z + (Math.random() - 0.5), 0.6, -0.4));
  const ways = (() => {
    const j = nearest(main, tractWay[0]!);
    const back = [...tractWay].reverse();
    const stop = nearest(back, loading.truck);
    const clear = (q: P) => Math.hypot(q.x - loading.truck.x, q.z - loading.truck.z) > 1.2;
    return {
      in: track([[...turnInto(beside(main.slice(0, j + 1), LANE_OFF), tractWay, 9), ...swingRound, ...back.slice(0, stop + 1).filter(clear), loading.truck]]),
      out: track([turnInto([loading.truck, ...back.slice(stop).filter(clear)], beside(main.slice(j), LANE_OFF), 9)]),
    };
  })();
  guest.path = ways.in;
  guest.s = guest.path.length;
  place(guest);
  let bound: "" | "out" | "in" = "";
  let stay = 0;
  /** Loads the truck, sends it off when it is full and the road is clear, and brings in an empty one. */
  const landingWork = (dt: number) => {
    drag(dt);
    if (!loads.works || dt <= 0) return;
    if (!bound) {
      loads.step(Math.min(dt, 0.05));
      if (!loads.done || (stay += dt) < 4 || rigs.some((r) => r.moving)) return;
      loads.chain(bed);
      [bound, stay] = ["out", 0];
      Object.assign(guest, { path: ways.out, s: 0, v: 0, moving: true });
      return;
    }
    const was = guest.v;
    advance(guest, dt);
    sway(guest, was, dt);
    place(guest);
    if (bound === "out") loads.carry();
    if (guest.s < guest.path.length - 0.02) return;
    if (bound === "out") {
      loads.carry(true);
      // Out of sight now. It turns back in once the others are parked.
      if (rigs.some((r) => r.moving)) return;
      bound = "in";
      Object.assign(guest, { path: ways.in, s: AFT, v: 0 });
    } else {
      bound = "";
      Object.assign(guest, { v: 0, moving: false, lean: 0, leaning: 0, dip: 0, dipping: 0 });
      place(guest);
      loads.begin(0);
    }
  };

  /** Runs each mill's machines on that mill's own clock, which slows to a stop when it shuts. */
  const place_ = new Matrix4();
  const work = (dt: number) => {
    running.forEach((r, i) => {
      const own = dt * power[i]!;
      if (own <= 0 && dt > 0) return;
      r.clock += own;
      r.works.tick?.(own);
      r.works.movers.forEach((w, n) => {
        const mesh = r.meshes[n]!;
        for (let c = 0; c < w.count; c++) {
          w.pose(c, r.clock, place_);
          mesh.setMatrixAt(c, place_.premultiply(r.base));
        }
        mesh.instanceMatrix.needsUpdate = true;
      });
    });
    // Their shadows move with them, a few times a second.
    if (++beat % (small ? 12 : 4) === 0 && dt > 0) renderer.shadowMap.needsUpdate = true;
  };
  let beat = 0;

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
  let near = 1;
  const placeCamera = (dt: number, t: number) => {
    const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
    eye.yaw = mix(eye.yaw, eye.wantYaw, k);
    eye.pitch = mix(eye.pitch, eye.wantPitch, k);
    const idle = reduced || eye.touched ? 0 : 1.1 * Math.sin(t * 0.13);
    const a = ((eye.yaw + idle) * Math.PI) / 180;
    const b = (eye.pitch * Math.PI) / 180;
    const far = eye.dist * near;
    camera.position.set(aimAt.x + far * Math.cos(b) * Math.sin(a), aimAt.y + far * Math.sin(b), aimAt.z + far * Math.cos(b) * Math.cos(a));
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
    // With reduced motion the scene is a still. A redraw (a hover, a new plan, the camera) changes what it shows, not
    // when: before, each moved the trees, the smoke and the crew on by the time since the last, a twitch per hover.
    if (reduced) dt = 0;
    clock += dt;
    shared.uTime.value = clock;
    if (settled) {
      drive(dt);
      landingWork(dt);
    }
    work(dt);
    settle(dt);
    beams(dt);
    drift(clock + 40);
    lieLow(clock);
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
  const built = compileEach(renderer, scene, camera).then(() => compileShadows(renderer, scene, camera));
  await Promise.race([built, new Promise((res) => setTimeout(res, 4000))]);
  fit(
    canvas,
    (w, h, ratio) => {
      width = w;
      height = h;
      // Size and pixel ratio in one step: setting the ratio first made a buffer at the old size, thrown away at once.
      renderer.setDrawingBufferSize(w, h, ratio);
      camera.aspect = w / h;
      // Far enough back to hold all three mills, however narrow the frame.
      const half = Math.tan((camera.fov * Math.PI) / 360);
      const tall = w / h < 1.25;
      eye.dist = Math.max((tall ? 104 : 121) / (half * camera.aspect), 68 / half);
      // The haze begins behind the mills, however far back that is.
      haze.near = eye.dist * 0.83;
      haze.far = haze.near + 570;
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
    true,
  );
  settled = true;
  ticker.running = !reduced;

  return {
    skip(seconds) {
      for (let t = 0; t < seconds; t += 0.05) landingWork(0.05);
      ticker.poke();
      return bound || (loads.done ? "full" : "loading");
    },
    stand(yaw, pitch, x, z, share) {
      Object.assign(eye, { yaw, pitch, wantYaw: yaw, wantPitch: pitch, touched: true });
      aimAt.set(x, deck(x, z), z);
      near = share;
      camera.near = 30 * share;
      camera.updateProjectionMatrix();
      ticker.poke();
    },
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
