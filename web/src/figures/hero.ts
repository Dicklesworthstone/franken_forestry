/**
 * A real acre at dawn. The 56 pines on Forest Service plot 55 in Sabine County are grown by the engine in a worker, and
 * every tree drawn here is a copy of one of them: its height, its trunk, the year it dies and the year a crew takes it
 * are the engine's. Where it stands and how it sways is only drawn, since the Forest Service keeps the map to itself.
 * All trees live in one pool of instances whose state sits in a small float texture, so moving through the years
 * rewrites a few thousand numbers and no geometry.
 */
import {
  BufferAttribute,
  CanvasTexture,
  Color,
  CylinderGeometry,
  DataTexture,
  DoubleSide,
  FloatType,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  PerspectiveCamera,
  PlaneGeometry,
  RGBAFormat,
  Scene,
  ShaderMaterial,
  Vector2,
  Vector3,
  type BufferGeometry,
} from "three";
import { latest, onWork, run, work } from "../engine/client";
import type { Growth } from "../engine/jobs";
import { ask, END, now as yearOf, read, START, tally, THIN, type Choice, type Role } from "../model/acre";
import { $, breathe, clamp, fit, fmt, loop, mix, range, reduced, rng, seg, smooth, spent } from "./lib";
import { patch } from "./patch";
import { rendererFor } from "./renderer";

const FT = 0.3048;
const HALF = 44;
const NEAR = 21;
const FAR = -67;
const POOL = 1300;
const EDGE = 170;
const ALL = POOL + EDGE;
const SUN = new Vector3(0.16, 0.13, -1).normalize();

/* ---------- The stand ---------- */
interface Tree {
  x: number;
  z: number;
  /** Which of the plot's trees this one copies, and its place among the copies: the first to go has the highest. */
  row: number;
  share: number;
  /** When in the year a crew reaches it, from the front of the stand to the back. */
  turn: number;
  seed: number;
}
/** Planted rows with a clear lane down the middle, where the light comes through. */
function plant(g: Growth): Tree[] {
  const u = rng(11);
  const opening = g.years[0]!.trees;
  const row = 3.7;
  const step = 4046.856 / opening / row;
  const spots: Omit<Tree, "row" | "share">[] = [];
  for (let x = -HALF + row / 2; x < HALF; x += row)
    for (let z = FAR + step / 2; z < NEAR; z += step)
      spots.push({
        x: x + (u() - 0.5) * row * 0.22,
        z: z + (u() - 0.5) * step * 0.5,
        turn: clamp(((NEAR - z) / (NEAR - FAR)) * 0.75 + u() * 0.25, 0, 1),
        seed: u(),
      });
  const used = spots.slice(0, POOL);
  // Each measured tree stands for a number of trees an acre, and gets that share of the spots.
  const rows: { row: number; share: number }[] = [];
  let owed = 0;
  for (let r = 0; r < g.count; r++) {
    const want = (g.each[r * 4 + 2]! / opening) * used.length + owed;
    const n = Math.round(want);
    owed = want - n;
    for (let k = 0; k < n; k++) rows.push({ row: r, share: (k + 0.5) / n });
  }
  for (let i = rows.length - 1; i > 0; i--) {
    const j = Math.floor(u() * (i + 1));
    [rows[i], rows[j]] = [rows[j]!, rows[i]!];
  }
  return used.map((t, i) => ({ ...t, ...(rows[i] ?? rows[0]!) }));
}
const ground = (x: number, z: number) => 0.32 * Math.sin(x * 0.07 + 1.1) + 0.28 * Math.sin(z * 0.09 + x * 0.03);
/** One of the plot's trees at one January, from the engine's answer. */
const cellOf = (g: Growth, year: number, row: number, k: number) => g.each[(clamp(year, 0, g.years.length - 1) * g.count + row) * 4 + k]!;

/* ---------- Shaders ---------- */
const COMMON = `
precision highp float;
uniform highp sampler2D state;
uniform float time;
uniform vec3 sun;
uniform vec3 eye;
float ground(vec2 p) { return 0.32 * sin(p.x * 0.07 + 1.1) + 0.28 * sin(p.y * 0.09 + p.x * 0.03); }
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
/* The air: cool overhead, warm toward the sun. */
vec3 air(vec3 dir) {
  float toward = max(dot(dir, sun), 0.0);
  float low = exp(-max(dir.y, 0.0) * 4.2);
  vec3 c = mix(vec3(0.030, 0.052, 0.048), vec3(0.150, 0.185, 0.150), low);
  c += vec3(0.62, 0.36, 0.14) * pow(toward, 5.0) * (0.25 + 0.75 * low);
  c += vec3(1.00, 0.70, 0.34) * pow(toward, 38.0) * 0.55;
  c += vec3(1.00, 0.90, 0.68) * pow(toward, 900.0) * 0.9;
  return c;
}
vec3 haze(vec3 col, vec3 world) {
  vec3 ray = world - eye;
  float d = length(ray);
  float mist = 0.0052 + 0.0125 * exp(-max(world.y, 0.0) * 0.26);
  mist *= 0.75 + 0.5 * noise(world.xz * 0.045 + vec2(time * 0.05, time * 0.02));
  float a = 1.0 - exp(-max(d - 6.0, 0.0) * mist);
  return mix(col, air(ray / d), a);
}`;
const TREE = `
${COMMON}
attribute float tree;
vec4 row(int r) { return texelFetch(state, ivec2(int(tree), r), 0); }
/* Leans a point of the tree, given relative to its base, over in the direction it falls. */
vec3 topple(vec3 p, float angle, float dir) {
  float c = cos(angle), s = sin(angle);
  vec2 d = vec2(cos(dir), sin(dir));
  float along = dot(p.xz, d);
  vec2 side = p.xz - d * along;
  return vec3(side.x, 0.0, side.y) + vec3(d.x, 0.0, d.y) * (along * c + p.y * s) + vec3(0.0, p.y * c - along * s, 0.0);
}
vec3 lean(float h, float seed) {
  float s = sin(time * 0.55 + seed * 40.0) + 0.5 * sin(time * 1.17 + seed * 90.0);
  return vec3(s * 0.010, 0.0, s * 0.006) * h * h * 0.06;
}`;
const TRUNK_V = `${TREE}
varying vec3 vw; varying vec3 vn; varying vec2 vb;
void main() {
  vec4 a = row(0), b = row(1), c = row(2);
  vec3 p = vec3(position.x * b.x, position.y * a.w * 0.97, position.z * b.x);
  p.xz += vec2(sin(c.z * 60.0), cos(c.z * 47.0)) * 0.018 * a.w * sin(position.y * 2.6);
  p += lean(p.y, c.z);
  p = topple(p, b.z, b.w);
  vw = vec3(a.x, a.y, a.z) + p;
  vn = normalize(topple(vec3(normal.x, 0.05, normal.z), b.z, b.w));
  vw.y -= c.x * (0.4 + b.x * 2.4);
  vb = vec2(atan(position.x, position.z), position.y * a.w);
  gl_Position = a.w < 0.02 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const TRUNK_F = `${COMMON}
varying vec3 vw; varying vec3 vn; varying vec2 vb;
void main() {
  float plate = noise(vec2(vb.x * 5.0, vb.y * 2.4)) * 0.6 + noise(vec2(vb.x * 13.0, vb.y * 7.0)) * 0.4;
  vec3 bark = mix(vec3(0.045, 0.034, 0.026), vec3(0.200, 0.118, 0.072), plate);
  bark = mix(bark, vec3(0.24, 0.125, 0.06) * (0.6 + 0.6 * plate), smoothstep(6.0, 14.0, vb.y) * 0.6);
  vec3 v = normalize(eye - vw);
  float back = pow(1.0 - max(dot(vn, v), 0.0), 3.0) * (0.35 + 0.65 * max(dot(-v, sun), 0.0));
  vec3 col = bark * (0.42 + 0.35 * max(dot(vn, sun), 0.0)) + vec3(1.0, 0.62, 0.27) * back * 0.75;
  gl_FragColor = vec4(haze(col, vw), 1.0);
}`;
const LEAF_V = `${TREE}
attribute vec4 slot;
varying vec3 vw; varying vec2 vuv2; varying float vlift; varying float vseed;
void main() {
  vec4 a = row(0), b = row(1), c = row(2);
  float crown = c.w;
  float t = slot.y;
  float base = a.w * (1.0 - crown);
  float reach = (0.35 + a.w * 0.112) * (0.30 + 0.95 * pow(sin(3.14159 * (0.14 + 0.80 * t)), 0.9)) * (1.0 - 0.42 * t);
  float ang = slot.x + c.z * 6.283;
  vec3 at = vec3(cos(ang) * reach * slot.z, base + a.w * crown * t - reach * slot.z * 0.16, sin(ang) * reach * slot.z);
  at += lean(at.y, c.z);
  at.x += sin(time * 1.3 + ang * 3.0 + a.x) * 0.025;
  at = topple(at, b.z, b.w);
  vec3 world = vec3(a.x, a.y, a.z) + at;
  float s = (0.22 + a.w * 0.066) * (0.75 + 0.5 * slot.w) * (1.0 - 0.30 * t) * b.y * (1.0 - c.x);
  float roll = slot.w * 6.283 + sin(time * 0.9 + ang * 2.0) * 0.03;
  vec2 q = mat2(cos(roll), sin(roll), -sin(roll), cos(roll)) * position.xy * s;
  vec3 right = vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]);
  vec3 up = vec3(viewMatrix[0][1], viewMatrix[1][1], viewMatrix[2][1]);
  vw = world + right * q.x + up * q.y;
  vuv2 = uv;
  vlift = t * 0.6 + slot.z * 0.4;
  vseed = fract(slot.w * 7.0 + c.z * 13.0);
  gl_Position = a.w * b.y * (1.0 - c.x) < 0.02 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const LEAF_F = `${COMMON}
uniform sampler2D needles;
varying vec3 vw; varying vec2 vuv2; varying float vlift; varying float vseed;
void main() {
  vec4 n = texture2D(needles, vuv2);
  // The space between needles is stored as black, so the edge is brought back to the needles' own shade.
  n.r = min(1.0, n.r / max(n.a, 0.06));
  float lod = max(0.0, log2(max(length(dFdx(vuv2)), length(dFdy(vuv2))) * 256.0));
  float alpha = n.a * (1.0 + lod * 0.42);
  if (alpha < 0.32) discard;
  vec3 ray = normalize(vw - eye);
  float toward = max(dot(ray, sun), 0.0);
  vec3 deep = mix(vec3(0.026, 0.048, 0.025), vec3(0.082, 0.135, 0.054), vlift);
  vec3 col = deep * (0.55 + 0.9 * n.r) * (0.8 + 0.4 * vseed);
  col += vec3(0.10, 0.135, 0.095) * n.r * vlift * 0.55;
  col += vec3(0.86, 0.74, 0.25) * n.r * (0.10 + 1.05 * pow(toward, 5.0)) * (0.25 + 0.75 * vlift) * 0.62;
  gl_FragColor = vec4(haze(col, vw), clamp((alpha - 0.32) / 0.25 + 0.4, 0.0, 1.0));
}`;
const STUMP_V = `${TREE}
varying vec3 vw; varying float vtop; varying vec2 vp;
void main() {
  vec4 a = row(0), c = row(2);
  float r = c.y;
  vec3 p = vec3(position.x * r * 1.15, (position.y + 0.5) * 0.34, position.z * r * 1.15);
  vw = vec3(a.x, a.y, a.z) + p; vtop = normal.y; vp = position.xz;
  gl_Position = r < 0.01 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const STUMP_F = `${COMMON}
varying vec3 vw; varying float vtop; varying vec2 vp;
void main() {
  float rings = 0.8 + 0.2 * sin(length(vp) * 38.0);
  vec3 col = vtop > 0.5 ? vec3(0.78, 0.52, 0.28) * rings : vec3(0.10, 0.066, 0.045);
  gl_FragColor = vec4(haze(col, vw), 1.0);
}`;
/* The sun is low and ahead, so every trunk throws a long shadow toward the reader. */
const SHADE_V = `${TREE}
varying float vk; varying float vs;
void main() {
  vec4 a = row(0), b = row(1), c = row(2);
  float len = min(a.w * 2.4, 34.0) * cos(min(b.z, 1.5));
  float w = b.x * (1.2 + 2.2 * position.y) + position.y * position.y * a.w * 0.07;
  vec2 away = normalize(-sun.xz);
  vec2 side = vec2(-away.y, away.x);
  vec2 g = vec2(a.x, a.z) + away * len * position.y + side * position.x * w;
  vk = (1.0 - position.y) * (1.0 - c.x) * b.y; vs = position.x;
  gl_Position = a.w < 0.3 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(g.x, ground(g) + 0.03, g.y, 1.0);
}`;
const SHADE_F = `precision mediump float; varying float vk; varying float vs;
void main() { gl_FragColor = vec4(0.012, 0.016, 0.012, vk * 0.62 * smoothstep(1.0, 0.35, abs(vs))); }`;
const FLOOR_V = `${COMMON}
varying vec3 vw;
void main() { vw = vec3(position.x, 0.0, position.y); vw.y = ground(vw.xz); gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0); }`;
const FLOOR_F = `${COMMON}
uniform float green;
varying vec3 vw;
void main() {
  float a = noise(vw.xz * 0.35), b = noise(vw.xz * 2.6), c = noise(vw.xz * vec2(19.0, 7.0));
  vec3 straw = mix(vec3(0.085, 0.052, 0.030), vec3(0.235, 0.135, 0.070), b * 0.6 + c * 0.4);
  vec3 weeds = mix(vec3(0.040, 0.062, 0.026), vec3(0.120, 0.150, 0.050), b * 0.5 + c * 0.5);
  vec3 col = mix(straw, weeds, smoothstep(0.62 - green * 0.5, 0.95 - green * 0.5, a * 0.7 + b * 0.3));
  vec3 ray = normalize(vw - eye);
  col += vec3(0.95, 0.58, 0.24) * pow(max(dot(normalize(vec3(ray.x, 0.0, ray.z)), normalize(vec3(sun.x, 0.0, sun.z))), 0.0), 7.0) * (0.05 + 0.22 * c * b);
  gl_FragColor = vec4(haze(col, vw), 1.0);
}`;
const GRASS_V = `${COMMON}
attribute vec4 tuft;
uniform float green;
varying vec3 vw; varying vec2 vuv2; varying float vs;
void main() {
  float s = tuft.z * (0.55 + 0.9 * green);
  vec3 right = normalize(vec3(viewMatrix[0][0], 0.0, viewMatrix[2][0]));
  vw = vec3(tuft.x, ground(tuft.xy), tuft.y) + right * position.x * s * 1.5 + vec3(0.0, (position.y + 0.5) * s, 0.0);
  vw.x += sin(time * 1.1 + tuft.x) * 0.04 * (position.y + 0.5);
  vuv2 = uv; vs = tuft.w;
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const GRASS_F = `${COMMON}
uniform sampler2D blades;
uniform float green;
varying vec3 vw; varying vec2 vuv2; varying float vs;
void main() {
  vec4 n = texture2D(blades, vuv2);
  if (n.a < 0.35) discard;
  n.r = min(1.0, n.r / n.a);
  vec3 ray = normalize(vw - eye);
  vec3 dry = vec3(0.26, 0.17, 0.085), fresh = vec3(0.11, 0.16, 0.05);
  vec3 col = mix(dry, fresh, clamp(green * 0.8 + vs * 0.5, 0.0, 1.0)) * (0.35 + 0.75 * n.r * vuv2.y);
  col += vec3(1.0, 0.72, 0.28) * pow(max(dot(ray, sun), 0.0), 6.0) * n.r * vuv2.y * 0.55;
  gl_FragColor = vec4(haze(col, vw), 1.0);
}`;
const SKY_V = `varying vec3 vd; uniform mat4 unview;
void main() { vec4 p = unview * vec4(position.xy, 1.0, 1.0); vd = p.xyz / p.w; gl_Position = vec4(position.xy, 0.9999, 1.0); }`;
const SKY_F = `${COMMON}
varying vec3 vd;
void main() { vec3 d = normalize(vd - eye); vec3 c = air(d); c += (hash(gl_FragCoord.xy) - 0.5) / 160.0; gl_FragColor = vec4(c, 1.0); }`;
const BEAM_V = `${COMMON}
attribute vec4 beam;
varying vec2 vq; varying float vd;
void main() {
  vec3 right = vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]);
  vec3 down = normalize(vec3(-0.30, -1.0, 0.55));
  vec3 p = vec3(beam.x, 21.0, beam.y) + down * (position.y + 0.5) * 25.0 + right * position.x * beam.z * (0.6 + 0.8 * (position.y + 0.5));
  vq = vec2(position.x * 2.0, position.y + 0.5); vd = beam.w;
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.0);
}`;
const BEAM_F = `${COMMON}
uniform float cover;
varying vec2 vq; varying float vd;
void main() {
  float a = pow(1.0 - abs(vq.x), 1.6) * smoothstep(0.0, 0.25, vq.y) * smoothstep(1.0, 0.45, vq.y);
  a *= 0.55 + 0.45 * sin(time * 0.17 + vd * 30.0);
  gl_FragColor = vec4(vec3(1.0, 0.76, 0.42) * a * 0.075 * cover, 0.0);
}`;

/* ---------- Drawn textures ---------- */
function draw(size: number, paint: (g: CanvasRenderingContext2D, u: () => number) => void) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const g = canvas.getContext("2d")!;
  g.lineCap = "round";
  paint(g, rng(5));
  const texture = new CanvasTexture(canvas);
  texture.minFilter = LinearMipmapLinearFilter;
  texture.magFilter = LinearFilter;
  texture.generateMipmaps = true;
  texture.premultiplyAlpha = false;
  texture.anisotropy = 4;
  return texture;
}
/** Loblolly needles grow in long bundles that spray out from the shoot. */
const needleTexture = () =>
  draw(256, (g, u) => {
    for (let k = 0; k < 9; k++) {
      const a = u() * Math.PI * 2;
      const r = Math.sqrt(u()) * 62;
      const cx = 128 + Math.cos(a) * r;
      const cy = 128 + Math.sin(a) * r;
      const out = Math.atan2(cy - 128, cx - 128);
      for (let i = 0; i < 62; i++) {
        const way = out + (u() - 0.5) * 4.4;
        const len = 30 + u() * 32;
        const v = Math.round(70 + u() * 185);
        g.strokeStyle = `rgb(${v} ${v} ${v})`;
        g.lineWidth = 1.5 + u() * 1.3;
        g.beginPath();
        g.moveTo(cx, cy);
        g.quadraticCurveTo(cx + Math.cos(way) * len * 0.6, cy + Math.sin(way) * len * 0.6, cx + Math.cos(way + 0.12) * len, cy + Math.sin(way + 0.12) * len + 4);
        g.stroke();
      }
    }
  });
const grassTexture = () =>
  draw(128, (g, u) => {
    for (let i = 0; i < 46; i++) {
      const x = 14 + u() * 100;
      const v = Math.round(90 + u() * 165);
      g.strokeStyle = `rgb(${v} ${v} ${v})`;
      g.lineWidth = 1.6 + u() * 1.6;
      g.beginPath();
      g.moveTo(x, 128);
      g.quadraticCurveTo(x + (u() - 0.5) * 16, 80, x + (u() - 0.5) * 54, 14 + u() * 66);
      g.stroke();
    }
  });

/** One mesh drawn once for every tree, `per` copies to a tree. */
function pooled(source: BufferGeometry, per: number, extra?: (k: number, u: () => number) => number[]) {
  const g = new InstancedBufferGeometry();
  g.index = source.index;
  for (const name of ["position", "normal", "uv"]) if (source.attributes[name]) g.setAttribute(name, source.attributes[name]!);
  const id = new Float32Array(ALL * per);
  for (let i = 0; i < id.length; i++) id[i] = Math.floor(i / per);
  g.setAttribute("tree", new InstancedBufferAttribute(id, 1));
  if (extra) {
    const u = rng(21);
    const data = new Float32Array(ALL * per * 4);
    for (let i = 0; i < ALL * per; i++) data.set(extra(i % per, u), i * 4);
    g.setAttribute("slot", new InstancedBufferAttribute(data, 4));
  }
  g.instanceCount = id.length;
  return g;
}

interface Stand extends Choice {
  /** Years, with the fraction: 2026.5 is midsummer. */
  clock: number;
  still: boolean;
}

async function drawStand(root: HTMLElement, s: Stand, first: Growth) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const small = innerWidth < 1000;
  const renderer = rendererFor(canvas);
  if (!renderer) {
    canvas.hidden = true;
    return;
  }
  renderer.setClearColor(new Color("#060907"));
  const scene = new Scene();
  const camera = new PerspectiveCamera(42, 1, 0.3, 260);

  /* The state of every tree: three rows of four floats each. */
  const cells = new Float32Array(ALL * 3 * 4);
  const state = new DataTexture(cells, ALL, 3, RGBAFormat, FloatType);
  const uniforms = {
    state: { value: state },
    time: { value: 0 },
    sun: { value: SUN },
    eye: { value: camera.position },
    needles: { value: needleTexture() },
    blades: { value: grassTexture() },
    green: { value: 0 },
    cover: { value: 1 },
    unview: { value: camera.matrixWorld },
  };
  await breathe();
  const add = (geometry: BufferGeometry, vertexShader: string, fragmentShader: string, more: Partial<ShaderMaterial> = {}) => {
    const material = new ShaderMaterial({ uniforms, vertexShader, fragmentShader });
    Object.assign(material, more);
    const mesh = new Mesh(geometry, material);
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  };

  const screen = new PlaneGeometry(2, 2);
  add(screen, SKY_V, SKY_F, { depthWrite: false, depthTest: false }).renderOrder = -10;
  const floor = new PlaneGeometry(260, 190, 90, 90);
  floor.translate(0, -58, 0);
  add(floor, FLOOR_V, FLOOR_F, { side: DoubleSide });

  const strip = new PlaneGeometry(2, 1, 1, 6);
  strip.translate(0, 0.5, 0);
  const shade = add(pooled(strip, 1), SHADE_V, SHADE_F, { transparent: true, depthWrite: false, side: DoubleSide });
  shade.renderOrder = 1;

  const trunk = new CylinderGeometry(0.3, 1, 1, small ? 6 : 9, 6, true);
  trunk.translate(0, 0.5, 0);
  add(pooled(trunk, 1), TRUNK_V, TRUNK_F).renderOrder = 2;
  add(pooled(new CylinderGeometry(1, 1.12, 1, 10, 1), 1), STUMP_V, STUMP_F).renderOrder = 2;
  await breathe();

  const per = small ? 15 : 26;
  const leaves = pooled(new PlaneGeometry(2, 2), per, (k, u) => {
    const t = (k + u() * 0.8) / per;
    return [k * 2.39996 + u() * 0.7, t, 0.35 + 0.65 * Math.sqrt(u()), u()];
  });
  add(leaves, LEAF_V, LEAF_F, { side: DoubleSide, alphaToCoverage: true }).renderOrder = 3;

  const tufts = small ? 1300 : 3000;
  const grass = new InstancedBufferGeometry();
  const card = new PlaneGeometry(1, 1);
  grass.index = card.index;
  grass.setAttribute("position", card.attributes.position!);
  grass.setAttribute("uv", card.attributes.uv!);
  const u = rng(31);
  const spots = new Float32Array(tufts * 4);
  for (let i = 0; i < tufts; i++) spots.set([(u() - 0.5) * 70, 31 - 62 * u() ** 1.7, 0.22 + 0.42 * u() ** 2, u()], i * 4);
  grass.setAttribute("tuft", new InstancedBufferAttribute(spots, 4));
  grass.instanceCount = tufts;
  add(grass, GRASS_V, GRASS_F, { side: DoubleSide }).renderOrder = 4;

  const beams = new InstancedBufferGeometry();
  beams.index = card.index;
  beams.setAttribute("position", card.attributes.position as BufferAttribute);
  const rays = new Float32Array(16 * 4);
  for (let i = 0; i < 16; i++) rays.set([-26 + 56 * u(), -34 + 44 * u(), 1.6 + 3.6 * u(), u()], i * 4);
  beams.setAttribute("beam", new InstancedBufferAttribute(rays, 4));
  beams.instanceCount = 16;
  // Additive: the shader gives an alpha of zero, so nothing behind is darkened.
  const glow = add(beams, BEAM_V, BEAM_F, { transparent: true, depthWrite: false, side: DoubleSide, premultipliedAlpha: true });
  glow.renderOrder = 5;

  /* A belt of uncut pines behind and beside the stand. It stays when the stand is cut. */
  const edge = rng(41);
  const belt = Array.from({ length: EDGE }, (_, i) => {
    const back = i < EDGE * 0.62;
    const x = back ? -78 + 156 * edge() : (edge() < 0.5 ? -1 : 1) * (HALF + 3 + 20 * edge());
    const z = back ? FAR - 4 - 26 * edge() : NEAR - 6 - 80 * edge();
    return { x, z, h: 19 + 7 * edge(), seed: edge() };
  });
  const put = (i: number, r: number, a: number, b: number, c: number, d: number) => {
    const o = (r * ALL + i) * 4;
    cells[o] = a;
    cells[o + 1] = b;
    cells[o + 2] = c;
    cells[o + 3] = d;
  };
  belt.forEach((t, k) => {
    const i = POOL + k;
    put(i, 0, t.x, ground(t.x, t.z), t.z, t.h);
    put(i, 1, 0.2 + t.h * 0.004, 1, 0, 0);
    put(i, 2, 0, 0, t.seed, 0.44);
  });

  const trees = plant(first);
  /** When each drawn tree goes, in years, and whether a crew took it. */
  let ends: { at: number; cut: boolean }[] = [];
  let g = first;
  /** Reads a new answer from the engine: which copies die, which are cut, and when. */
  const take = (next: Growth) => {
    g = next;
    ends = trees.map((t) => {
      const floor = t.share * cellOf(g, 0, t.row, 2);
      for (let y = 0; y < g.years.length - 1; y++) {
        const cut = cellOf(g, y, t.row, 3);
        if (cut && floor > cellOf(g, y, t.row, 2) - cut) return { at: START + y + 0.2 + t.turn * 0.45, cut: true };
        if (floor > cellOf(g, y + 1, t.row, 2)) return { at: START + y + 0.1 + t.seed * 0.7, cut: false };
      }
      return { at: END + 0.1 + t.turn * 0.6, cut: true };
    });
  };
  take(first);

  /** Places every tree for one moment of the timeline. */
  const pose = () => {
    const t = s.clock;
    const y = Math.floor(t) - START;
    const part = t - Math.floor(t);
    const stand = g.years[clamp(y, 0, g.years.length - 1)]!;
    const crown = clamp(0.66 - (t - START) * 0.011, 0.36, 0.66);
    for (let i = 0; i < POOL; i++) {
      const tree = trees[i];
      if (!tree) {
        put(i, 0, 0, 0, 0, 0);
        put(i, 1, 0, 0, 0, 0);
        put(i, 2, 0, 0, 0, 0);
        continue;
      }
      const h = mix(cellOf(g, y, tree.row, 1), cellOf(g, y + 1, tree.row, 1), part) * FT;
      const radius = mix(cellOf(g, y, tree.row, 0), cellOf(g, y + 1, tree.row, 0), part) * 0.0127 * 1.25;
      const { at, cut } = ends[i]!;
      const down = clamp((t - at) / 0.13, 0, 1);
      const gone = clamp((t - at - 0.16) / 0.14, 0, 1);
      put(i, 0, tree.x, ground(tree.x, tree.z), tree.z, gone >= 1 ? 0 : h);
      // Trees fall away from the reader, give or take.
      put(i, 1, radius, 1 - 0.3 * down, 1.5 * down * down, -Math.PI / 2 + (tree.seed - 0.5) * 2);
      put(i, 2, gone, cut && t > at ? radius * smooth((t - at) * 20) * (1 - smooth((t - at - 9) / 8)) : 0, tree.seed, crown);
    }
    const bare = smooth((t - END) / 0.8);
    uniforms.green.value = Math.max(0.12, smooth((110 - stand.basal) / 110) * 0.7, bare);
    uniforms.cover.value = clamp(stand.basal / 120, 0.2, 1) * (1 - bare);
    state.needsUpdate = true;
  };

  /* Labels pinned to a tree each: one's top, another's trunk, and the ground beside a third. */
  const pins = Object.fromEntries(
    ["top", "trunk", "floor"].map((n) => {
      const el = $(root, `[data-pin="${n}"]`);
      return [n, { el, value: $(el, "b"), text: $(el, ".t"), at: new Vector3(), said: "" }];
    }),
  );
  /* Where there is room for each label, as shares of the picture: clear of the headline, the role card and each other. */
  const ROOM: Record<string, [number, number]> = small ? { top: [0.2, 0.42], trunk: [0.56, 0.72], floor: [0.12, 0.83] } : { top: [0.55, 0.2], trunk: [0.79, 0.6], floor: [0.56, 0.72] };
  let chosen: Record<string, number> = {};
  const settle = () => {
    const at = new Vector3();
    camera.updateMatrixWorld();
    const pick = (n: string, up: (row: number) => number) => {
      const [x, y] = ROOM[n]!;
      let best = 0;
      let least = Infinity;
      trees.forEach((t, i) => {
        // The first copy of one of the bigger trees is the last to go.
        if (t.share > 0.3 || cellOf(first, 0, t.row, 0) < 7.4) return;
        at.set(t.x, ground(t.x, t.z) + up(t.row), t.z).project(camera);
        if (at.z > 1) return;
        const off = (at.x * 0.5 + 0.5 - x) ** 2 * 2 + (0.5 - at.y * 0.5 - y) ** 2;
        if (off < least) [least, best] = [off, i];
      });
      return best;
    };
    chosen = {
      top: pick("top", (row) => cellOf(first, 8, row, 1) * FT * 0.93),
      trunk: pick("trunk", () => 1.5),
      floor: pick("floor", () => 0.1),
    };
  };
  const spotted = new Vector3();
  const pinned = () => {
    const y = yearOf(g, s.clock);
    const at = clamp(Math.floor(s.clock) - START, 0, g.years.length - 1);
    const say = (n: string, up: (row: number) => number, text: string, value: (row: number) => string, on = true) => {
      const p = pins[n]!;
      const i = chosen[n]!;
      const t = trees[i]!;
      const shown = value(t.row);
      p.at.set(t.x, ground(t.x, t.z) + up(t.row), t.z);
      if (p.said !== text + shown) {
        p.said = text + shown;
        p.text.textContent = text;
        p.value.textContent = shown;
      }
      p.el.classList.toggle("off", !(on && (n === "floor" || ends[i]!.at > s.clock)));
    };
    say("top", (row) => cellOf(g, at, row, 1) * FT * 0.93, "This pine", (row) => `${cellOf(g, at, row, 1).toFixed(0)} ft`);
    say("trunk", () => 1.5, "This trunk", (row) => `${cellOf(g, at, row, 0).toFixed(1)} in`);
    say("floor", () => 0.1, y.over ? "Harvested" : "Trees an acre", () => (y.over ? String(END) : fmt(y.trees)));
  };
  const place = () => {
    const w = canvas.clientWidth;
    const tall = canvas.clientHeight;
    for (const p of Object.values(pins)) {
      spotted.copy(p.at).project(camera);
      const x = (spotted.x * 0.5 + 0.5) * w;
      const y = (0.5 - spotted.y * 0.5) * tall;
      p.el.style.transform = `translate(${(x - 11).toFixed(1)}px, ${(y - 54).toFixed(1)}px)`;
    }
  };

  let width = 1;
  let aim = 0;
  let nod = 0;
  const pointer = new Vector2();
  const render = () => {
    const wide = width >= 1000;
    const drift = s.still ? 0 : uniforms.time.value;
    const x = 0.9 * Math.sin(drift * 0.07) + aim * 1.5;
    camera.position.set(x, 2.15 + 0.14 * Math.sin(drift * 0.11) + nod * 0.4, 30.5);
    camera.lookAt(x * 0.35 + 1.5, wide ? 7.4 : 8.4, -20);
    camera.updateMatrixWorld();
    uniforms.unview.value = camera.matrixWorld.clone().multiply(camera.projectionMatrixInverse);
    renderer.render(scene, camera);
    place();
  };
  /* A phone or an old laptop that cannot keep up gets fewer pixels, never fewer trees. */
  let full = 1;
  let share = 1;
  let frames = 0;
  let spent = 0;
  const keepUp = (dt: number) => {
    frames++;
    // The first frames compile shaders and say nothing about the rest.
    if (frames > 20) spent += dt;
    if (frames < 65) return;
    if (spent / 45 > 0.026 && share > 0.5) {
      share *= 0.78;
      renderer.setPixelRatio(full * share);
    }
    frames = 20;
    spent = 0;
  };
  const frame = (dt: number) => {
    keepUp(dt);
    uniforms.time.value += dt;
    aim += (pointer.x - aim) * Math.min(1, dt * 2);
    nod += (pointer.y - nod) * Math.min(1, dt * 2);
    render();
  };
  if (matchMedia("(hover: hover)").matches && !reduced)
    root.addEventListener("pointermove", (event) => pointer.set(event.clientX / innerWidth - 0.5, 0.5 - event.clientY / innerHeight), { passive: true });

  pose();
  fit(
    canvas,
    (w, h, r) => {
      width = innerWidth;
      full = r;
      renderer.setPixelRatio(r * share);
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      // On a wide screen the copy takes the left, so the lane between the rows runs right of the middle.
      if (width >= 1000) camera.setViewOffset(w, h, -w * 0.17, h * 0.05, w, h);
      else camera.clearViewOffset();
      camera.fov = width >= 1000 ? 40 : 50;
      camera.updateProjectionMatrix();
      settle();
      pinned();
      render();
    },
    small ? 1.6 : 1.5,
  );
  root.dataset.live = "";
  return { pose, pinned, frame, take };
}


export default async function (root: HTMLElement) {
  const s: Stand = { clock: START, thin: true, leave: 80, still: reduced };
  let playing = !reduced;
  const first = await run(ask(s));
  let g = first.value;
  const stand = await drawStand(root, s, g);
  if (!stand) root.dataset.flat = "";

  /* ---------- The console ---------- */
  const out = $(root, "[data-tally]");
  const label = (v: number) => {
    s.clock = v;
    const y = yearOf(g, v);
    return `${y.year}${y.event ? `, ${y.event}` : ""}`;
  };
  /* What the acre looks like to the person reading it. */
  const readout = $(root, "[data-read]");
  let role: Role = "owner";
  let shown = "";
  const tell = (force = false) => {
    const y = yearOf(g, s.clock);
    const key = `${y.year}${y.event}${y.trees}`;
    if (key === shown && !force) return;
    shown = key;
    patch(
      readout,
      read(role, y, g)
        .map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`)
        .join(""),
    );
    patch(out, tally(y, g));
    root.dataset.year = String(y.year);
    stand?.pinned();
  };
  seg(root, "role", (v) => {
    role = v as Role;
    tell(true);
  });
  const speed = $(root, "[data-speed]");
  onWork(() => (speed.textContent = `${fmt(work.treeYears)} tree-years grown in ${spent(work.ms)}`));

  const ticker = loop(root, (dt) => {
    if (playing) {
      const whole = Math.floor(s.clock);
      const busy = (s.thin && whole === THIN) || whole >= END;
      s.clock += dt * (busy ? 0.3 : 1.15);
      if (s.clock >= END + 1.3) s.clock = START;
      clock.set(s.clock);
      stand?.pose();
      tell();
    }
    stand?.frame(dt);
  });
  const pause = $<HTMLButtonElement>(root, "[data-pause]");
  const hold = (paused: boolean) => {
    playing = !paused;
    if (!stand) ticker.running = playing;
    pause.setAttribute("aria-pressed", String(paused));
    pause.setAttribute("aria-label", paused ? "Play" : "Pause");
  };
  const move = (v: number) => {
    s.clock = v;
    hold(true);
    stand?.pose();
    tell();
    ticker.poke();
  };
  const clock = range(root, "clock", label, move);
  // The slider moves in whole years for the keyboard, and freely while it plays.
  $<HTMLInputElement>(root, '[data-range="clock"] input').addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    // Late in the year, when that year's cut is done.
    move(clamp(Math.floor(s.clock) + step, START, END) + 0.8);
    clock.set(s.clock);
  });

  /* A new choice goes back through the engine, and the trees it takes or spares change on the spot. */
  const grown = latest(
    (c: Choice) => run(ask(c)),
    ({ value }) => {
      g = value;
      stand?.take(g);
      stand?.pose();
      clock.set(s.clock);
      tell(true);
      ticker.poke();
    },
  );
  const leave = $<HTMLInputElement>(root, '[data-range="leave"] input');
  /** Far enough on for the thinning to show. */
  const after = () => {
    if (s.clock < THIN + 0.95 || s.clock > END) {
      s.clock = THIN + 0.95;
      hold(true);
    }
  };
  seg(root, "thin", (v) => {
    s.thin = v === "yes";
    leave.disabled = !s.thin;
    after();
    grown({ thin: s.thin, leave: s.leave });
  });
  range(root, "leave", (v) => `${v} ft²`, (v) => {
    s.leave = v;
    after();
    grown({ thin: s.thin, leave: v });
  });
  pause.addEventListener("click", () => {
    const paused = pause.getAttribute("aria-pressed") !== "true";
    hold(paused);
    // Pause stops the wind as well as the years.
    s.still = paused;
    ticker.running = !paused;
    ticker.poke();
  });
  if (reduced) hold(true);

  tell();
  clock.set(s.clock);
}
