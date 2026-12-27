/**
 * A forest seen from the air. Each kind of tree is built in full, shoot by shoot, then photographed from every side the
 * camera can see it from. A photograph keeps what light needs: the colour of the leaves, how much sun and sky reaches
 * them, how much light comes through them, and how far each point stands from the middle of the tree. The forest is drawn
 * from those, so a tree half a kilometre away has the outline, the gaps and the shadows of the real model.
 */
import {
  BufferAttribute, BufferGeometry, Color, DepthTexture, DoubleSide, FloatType, GLSL3, InstancedBufferAttribute, InstancedBufferGeometry, LinearFilter, LinearMipmapLinearFilter, Matrix4, Mesh, NearestFilter,
  NoBlending, OrthographicCamera, PlaneGeometry, RawShaderMaterial, Scene, ShaderMaterial, Uint32BufferAttribute, UniformsLib, UniformsUtils, UnsignedByteType, Vector2, Vector3, Vector4, WebGLRenderTarget,
  type WebGLRenderer,
} from "three";
import { breathe, pace, rng } from "../figures/lib";
import { frame, grow, LEAVES, leafPicture, myrtle, oak, sweetgum, type Habit } from "./gum";
import { prepare } from "./light";
import { bakingNeedles } from "./needles";
import { growPine } from "./pine";

const TAU = Math.PI * 2;
const DEG = Math.PI / 180;

/* ---------- The models ---------- */
interface Model {
  tall: number;
  /** Half the width of everything on the tree. */
  wide: number;
  wood: BufferGeometry;
  leaf: BufferGeometry;
  needles: boolean;
}
class Mill {
  p: number[] = [];
  n: number[] = [];
  /** Colour, and light reaching the point. */
  c: number[] = [];
  uv: number[] = [];
  i: number[] = [];
  corner(p: Vector3, n: Vector3, tint: readonly number[], light: number, u = 0, v = 0) {
    this.p.push(p.x, p.y, p.z);
    this.n.push(n.x, n.y, n.z);
    this.c.push(tint[0]!, tint[1]!, tint[2]!, light);
    this.uv.push(u, v);
    return this.p.length / 3 - 1;
  }
  done() {
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(this.p), 3));
    g.setAttribute("normal", new BufferAttribute(new Float32Array(this.n), 3));
    g.setAttribute("tint", new BufferAttribute(new Float32Array(this.c), 4));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(this.uv), 2));
    g.setIndex(new Uint32BufferAttribute(this.i, 1));
    return g;
  }
}
/** Max and Burkhart's loblolly taper, the one the sway model uses. */
const taper = (z: number) => {
  const [a, b] = [Math.max(0.7431 - z, 0), Math.max(0.1125 - z, 0)];
  return Math.sqrt(Math.max(-3.0257 * (z - 1) + 1.4586 * (z * z - 1) - 1.4464 * a * a + 39.1081 * b * b, 0));
};
/** A loblolly of this height, trunk width, share of live crown and crown radius. */
async function loblolly(seed: number, tall: number, dbh: number, live: number, radius: number): Promise<Model> {
  // One tree, made at once, took 100 to 131 ms at phone size with the processor slowed four times.
  const shape = await pace(growPine(seed, 2));
  const base = tall * (1 - live);
  const u = rng(seed + 900);
  const [c0, c1] = [u() * 6, u() * 6];
  const crook = (s: number) => [(Math.sin(c0 + s * 5) - Math.sin(c0)) * 0.012 * tall * s, (Math.cos(c1 + s * 4.2) - Math.cos(c1)) * 0.012 * tall * s] as const;
  const girth = (s: number) => (0.5 * dbh * taper(Math.min(1, Math.max(0, s)))) / taper(Math.min(1.37 / tall, 0.5));
  let wide = 0;
  const crown = (from: BufferGeometry, wood: boolean) => {
    const m = new Mill();
    const read = (name: string) => from.getAttribute(name)!.array;
    const [off, at, about, nor, uv] = [read("position"), read("place"), read("about"), read("normal"), read("uv")];
    const [p, n] = [new Vector3(), new Vector3()];
    const count = off.length / 3;
    for (let i = 0; i < count; i++) {
      const high = base + about[i * 4]! * tall * live;
      const dead = about[i * 4 + 2]! < 0;
      const [x, y, z] = [at[i * 3]!, at[i * 3 + 1]!, at[i * 3 + 2]!];
      const far = Math.hypot(x, z);
      const out = far > 1e-4 ? (girth(high / tall) / far) * (1 - Math.min(1, far)) : 0;
      const c = crook(high / tall);
      p.set(x * (radius + out) + off[i * 3]! + c[0], high + y * radius + off[i * 3 + 1]!, z * (radius + out) + off[i * 3 + 2]! + c[1]);
      // Dead branches lower than a person have long since gone.
      if (dead && high < 1.7) p.set(0, 0, 0);
      wide = Math.max(wide, Math.hypot(p.x, p.z));
      n.set(nor[i * 3]!, nor[i * 3 + 1]!, nor[i * 3 + 2]!);
      const tint = wood ? (dead ? [0.205, 0.18, 0.155] : [0.15, 0.095, 0.062]) : [1, 1, 1];
      m.corner(p, n, tint, about[i * 4 + 3]!, uv[i * 2]!, uv[i * 2 + 1]!);
    }
    m.i = Array.from(from.index!.array);
    return m;
  };
  const wood = crown(shape.wood, true);
  const [rings, sides] = [22, 10];
  const [p, n] = [new Vector3(), new Vector3()];
  for (let i = 0; i <= rings; i++) {
    const s = (i / rings) ** 1.4;
    const c = crook(s);
    // Grey plates below, thin orange bark in the crown.
    const high = Math.min(1, Math.max(0, (s - 0.35) / 0.4));
    for (let k = 0; k <= sides; k++) {
      const a = (k / sides) * TAU;
      const r = Math.max(0.012, girth(s) * (1 + 0.32 * Math.exp(-s * tall * 3.2)));
      n.set(Math.cos(a), 0, Math.sin(a));
      p.set(c[0], s * tall * 0.985, c[1]).addScaledVector(n, r);
      const v = 0.75 + 0.5 * u();
      wood.corner(p, n, [(0.165 + 0.1 * high) * v, (0.12 + 0.035 * high) * v, 0.092 * v], 0.55 + 0.3 * s);
      if (!i || !k) continue;
      const e = wood.p.length / 3 - 1;
      wood.i.push(e - sides - 2, e - 1, e - sides - 1, e - sides - 1, e - 1, e);
    }
  }
  await breathe();
  const leaf = crown(shape.leaf, false);
  shape.wood.dispose();
  shape.leaf.dispose();
  return { tall: tall * 1.02, wide, wood: wood.done(), leaf: leaf.done(), needles: true };
}
async function broadleaf(habit: Habit, seed: number): Promise<Model> {
  // One broadleaf, made at once, took 110 to 120 ms at phone size with the processor slowed four times.
  const { wood, twigs } = await pace(grow(habit, seed));
  const u = rng(seed + 77);
  const [w, l] = [new Mill(), new Mill()];
  let [wide, tall] = [0, habit.tall];
  const p = new Vector3();
  for (const s of wood) {
    const f = frame(s.b.clone().sub(s.a));
    const sides = s.ra > 0.05 ? 8 : s.ra > 0.015 ? 4 : 3;
    const v = 0.8 + 0.4 * u();
    const tint = habit.bark.map((c) => c * v);
    for (let i = 0; i < 2; i++)
      for (let k = 0; k <= sides; k++) {
        const a = (k / sides) * TAU;
        const n = f.x.clone().multiplyScalar(Math.cos(a)).addScaledVector(f.z, Math.sin(a));
        w.corner(p.copy(i ? s.b : s.a).addScaledVector(n, i ? s.rb : s.ra), n, tint, s.light);
        if (!i || !k) continue;
        const e = w.p.length / 3 - 1;
        w.i.push(e - sides - 2, e - 1, e - sides - 1, e - sides - 1, e - 1, e);
      }
  }
  await breathe();
  const cell = LEAVES.indexOf(habit.leaf);
  for (const t of twigs) {
    const f = frame(t.dir);
    const turn = u() * TAU;
    const x = f.x.clone().multiplyScalar(Math.cos(turn)).addScaledVector(f.z, Math.sin(turn));
    const v = 0.75 + 0.5 * u();
    const tint = t.tint.map((c) => c * v);
    // Light falls on a twig as part of the crown.
    const face = new Vector3(t.at.x, (t.at.y - habit.tall * 0.55) * 0.8, t.at.z).normalize().addScaledVector(f.y, 0.4).add(new Vector3(0, 0.45, 0)).normalize();
    for (const side of [x, new Vector3().crossVectors(x, f.y)]) {
      const first = l.p.length / 3;
      for (const [cx, cy] of [[-0.5, 0], [0.5, 0], [0.5, 1], [-0.5, 1]] as const) {
        p.copy(t.at).addScaledVector(side, cx * t.size).addScaledVector(f.y, (cy - 0.1) * t.size);
        wide = Math.max(wide, Math.hypot(p.x, p.z));
        tall = Math.max(tall, p.y);
        l.corner(p, face, tint, t.light, (cell + 0.5 + cx * 0.98) / LEAVES.length, cy);
      }
      l.i.push(first, first + 1, first + 2, first, first + 2, first + 3);
    }
  }
  return { tall, wide, wood: w.done(), leaf: l.done(), needles: false };
}

/* ---------- Taking the pictures ---------- */
const SNAP_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
in vec3 position, normal; in vec4 tint; in vec2 uv;
out vec3 vw, vn; out vec4 vt; out vec2 vb; flat out float vs;
void main() { vw = position; vn = normal; vt = tint; vb = uv; vs = fract(floor(float(gl_VertexID) / 4.0) * 0.7549); gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.0); }`;
const SNAP_F = (kind: "wood" | "needle" | "leaf") => `precision highp float;
in vec3 vw, vn; in vec4 vt; in vec2 vb; flat in float vs;
layout(location = 0) out vec4 colour; layout(location = 1) out vec4 light;
uniform sampler2D leaves, facing; uniform highp sampler2D shade; uniform mat4 shadeFrom; uniform vec3 sun, look, middle; uniform float deep, texel;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
/* The share of the sun a point gets past the rest of its own tree. */
float lit(vec3 w) {
  vec3 q = (shadeFrom * vec4(w + sun * 0.12, 1.0)).xyz * 0.5 + 0.5; float sum = 0.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) sum += step(q.z, texture(shade, q.xy + vec2(x, y) * texel).r);
  return sum / 9.0;
}
void main() {
  vec3 base = vt.rgb, n = normalize(vn); float through = 0.0, open = vt.a;
${
  kind === "wood"
    ? "  if (!gl_FrontFacing) n = -n;"
    : kind === "needle"
      ? `  vec4 c = texture(leaves, vb); if (c.a < 0.12 + 0.55 * hash(gl_FragCoord.xy + vs * 91.0)) discard;
  base = c.rgb / max(c.a, 0.02); base *= base * (0.74 + 0.5 * vs);
  vec4 f = texture(facing, vb) / max(c.a, 0.02);
  vec3 px = dFdx(vw), py = dFdy(vw); vec2 ux = dFdx(vb), uy = dFdy(vb);
  vec3 face = normalize(cross(px, py)); if (dot(face, look) < 0.0) face = -face;
  vec3 t = normalize(px * uy.y - py * ux.y) * sign(ux.x * uy.y - ux.y * uy.x);
  vec3 m = clamp(f.xyz, 0.0, 1.0) * 2.0 - 1.0;
  n = normalize(t * m.x + cross(face, t) * m.y + face * m.z + n * 0.75);
  open *= 0.35 + 0.65 * clamp(f.a, 0.0, 1.0);`
      : `  vec4 c = texture(leaves, vb); if (c.a < 0.45) discard;
  base *= c.rgb * c.rgb * 1.5;
  vec3 face = normalize(cross(dFdx(vw), dFdy(vw))); if (dot(face, look) < 0.0) face = -face;
  n = normalize(face * 0.6 + n);`
}
  float on = lit(vw);
  ${kind === "wood" ? "" : "through = on * (pow(max(dot(-look, sun), 0.0), 3.0) * 0.75 + 0.3 * max(dot(-n, sun), 0.0) + 0.06);"}
  colour = vec4(sqrt(base), 1.0);
  light = vec4(on * max(dot(n, sun), 0.0), through, open * (0.55 + 0.45 * n.y), dot(vw - middle, look) / deep * 0.5 + 0.5);
}`;
const CUTOUT = (leaf: boolean) => `precision highp float; in vec2 vb; flat in float vs; in vec4 vt; uniform sampler2D leaves; layout(location = 0) out vec4 colour;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
void main() { ${leaf ? "if (texture(leaves, vb).a < 0.12 + 0.55 * hash(gl_FragCoord.xy + vs * 91.0)) discard;" : ""} colour = vec4(1.0); }`;
const COPY_V = `precision highp float; in vec3 position; out vec2 at; void main() { at = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }`;
/* Nine looks at the model for each point of the picture. */
const COPY_F = `precision highp float; in vec2 at; uniform sampler2D from0, from1; uniform vec2 gap; layout(location = 0) out vec4 colour; layout(location = 1) out vec4 light;
void main() { colour = light = vec4(0.0); for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 p = at + vec2(x, y) * gap; colour += texture(from0, p); light += texture(from1, p); } colour /= 9.0; light /= 9.0; }`;

/** The sides a tree is seen from: compass directions around the camera's own, and how steeply down. */
const PITCH = [20, 42, 64] as const;
const YAW = 66;
export interface Detail {
  /** The size of one picture, how many directions there are, and whether every kind of tree gets all its shapes. */
  w: number;
  h: number;
  yaws: number;
  all: boolean;
}
/** Kinds of trees a caller can ask for. */
export const KIND = { mature: 0, pole: 1, young: 2, creek: 3, brush: 4 } as const;
export interface Standing {
  x: number;
  y: number;
  z: number;
  h: number;
  kind: number;
  tint: number;
}

export async function stand(renderer: WebGLRenderer, sun: Vector3, d: Detail, shared: Record<string, { value: unknown }>, light: { sun: Color; sky: Color; earth: Color }) {
  const plans: [kind: number, make: () => Promise<Model>][] = [
    [KIND.mature, () => loblolly(11, 17.5, 0.3, 0.44, 2.9)],
    [KIND.mature, () => loblolly(12, 16.5, 0.27, 0.4, 2.5)],
    [KIND.mature, () => loblolly(13, 18, 0.34, 0.5, 3.3)],
    [KIND.mature, () => loblolly(14, 17, 0.28, 0.46, 2.7)],
    [KIND.pole, () => loblolly(21, 11, 0.17, 0.62, 1.9)],
    [KIND.pole, () => loblolly(22, 11.5, 0.18, 0.55, 2.1)],
    [KIND.pole, () => loblolly(23, 10.5, 0.16, 0.68, 1.8)],
    [KIND.young, () => loblolly(31, 6, 0.1, 0.93, 1.55)],
    [KIND.young, () => loblolly(32, 5.6, 0.09, 0.95, 1.4)],
    [KIND.creek, () => broadleaf(sweetgum(false), 41)],
    [KIND.creek, () => broadleaf(sweetgum(true), 42)],
    [KIND.creek, () => broadleaf(oak, 43)],
    [KIND.brush, () => broadleaf(myrtle, 51)],
  ];
  const use = d.all ? plans : plans.filter((_, i) => ![3, 6, 8].includes(i));
  const views = d.yaws * PITCH.length + 1;
  const atlas = new WebGLRenderTarget(views * d.w, use.length * d.h, { count: 2, type: UnsignedByteType, minFilter: LinearMipmapLinearFilter, magFilter: LinearFilter, generateMipmaps: true, depthBuffer: false });
  const big = new WebGLRenderTarget(d.w * 3, d.h * 3, { count: 2, type: UnsignedByteType, minFilter: NearestFilter, magFilter: NearestFilter });
  const S = 1024;
  const dark = new WebGLRenderTarget(S, S, { minFilter: NearestFilter, magFilter: NearestFilter });
  dark.depthTexture = new DepthTexture(S, S, FloatType);
  // A column of needles a step: the whole bake at once took up to 59 ms at phone size with the processor slowed four
  // times.
  const needles = await pace(bakingNeedles(renderer, d.all ? 256 : 128), 12);
  const picture = leafPicture();
  await breathe();

  const uniforms = {
    leaves: { value: needles.colour as unknown }, facing: { value: needles.facing }, shade: { value: dark.depthTexture }, shadeFrom: { value: new Matrix4() },
    sun: { value: sun }, look: { value: new Vector3() }, middle: { value: new Vector3() }, deep: { value: 1 }, texel: { value: 1.5 / S },
  };
  const own = { ...uniforms, leaves: { value: picture as unknown } };
  const make = (fragmentShader: string, u: typeof uniforms, leaf: boolean) => new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: SNAP_V, fragmentShader, uniforms: u, side: leaf ? DoubleSide : 0, blending: NoBlending });
  const looks = { wood: make(SNAP_F("wood"), uniforms, false), needle: make(SNAP_F("needle"), uniforms, true), leaf: make(SNAP_F("leaf"), own, true) };
  const cuts = { wood: make(CUTOUT(false), uniforms, false), needle: make(CUTOUT(true), uniforms, true), leaf: make(CUTOUT(true), own, true) };
  const copy = new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: COPY_V, fragmentShader: COPY_F, blending: NoBlending, depthTest: false, depthWrite: false, uniforms: { from0: { value: big.textures[0] }, from1: { value: big.textures[1] }, gap: { value: new Vector2(1 / (d.w * 3), 1 / (d.h * 3)) } } });
  const pane = new Scene();
  const quad = new Mesh(new PlaneGeometry(2, 2), copy);
  quad.frustumCulled = false;
  pane.add(quad);
  const camera = new OrthographicCamera();
  const before = { auto: renderer.autoClear, shadow: renderer.shadowMap.enabled, clear: renderer.getClearColor(new Color()), alpha: renderer.getClearAlpha(), tone: renderer.toneMapping };
  renderer.shadowMap.enabled = false;
  await prepare(renderer, camera, [...Object.values(looks), ...Object.values(cuts), copy]);

  /** Each shape's half width and height, for the drawing. */
  const sizes: Vector4[] = [];
  for (const [row, [kind, build]] of use.entries()) {
    const m = await build();
    await breathe();
    const scene = new Scene();
    const parts = [new Mesh(m.wood, looks.wood), new Mesh(m.leaf, m.needles ? looks.needle : looks.leaf)];
    for (const p of parts) p.frustumCulled = false;
    scene.add(...parts);
    const middle = new Vector3(0, m.tall / 2, 0);
    const reach = Math.hypot(m.tall / 2, m.wide) * 1.02;
    const wide = m.wide * 1.04;
    sizes.push(new Vector4(wide, m.tall / 2, kind, 0));
    const from = (dir: Vector3, w: number, h: number) => {
      Object.assign(camera, { left: -w, right: w, top: h, bottom: -h, near: 0, far: reach * 2.2 });
      camera.position.copy(middle).addScaledVector(dir, reach * 1.1);
      camera.lookAt(middle);
      camera.updateProjectionMatrix();
      camera.updateMatrixWorld();
    };
    // What the sun sees of the tree.
    from(sun, reach, reach);
    uniforms.shadeFrom.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    [parts[0]!.material, parts[1]!.material] = [cuts.wood, m.needles ? cuts.needle : cuts.leaf];
    renderer.setRenderTarget(dark);
    renderer.setClearColor(0x000000, 0);
    renderer.autoClear = true;
    renderer.render(scene, camera);
    [parts[0]!.material, parts[1]!.material] = [looks.wood, m.needles ? looks.needle : looks.leaf];
    uniforms.middle.value.copy(middle);
    // The sun's picture, which first sends the tree's shape to the graphics card, and each row of pictures take a turn
    // of their own: all of a tree's at once took up to 116 ms at phone size with the processor slowed four times.
    await breathe();
    for (let view = 0; view < views; view++) {
      const last = view === views - 1;
      const pitch = last ? Math.asin(sun.y) : PITCH[Math.floor(view / d.yaws)]! * DEG;
      const yaw = ((view % d.yaws) / (d.yaws - 1) - 0.5) * 2 * YAW * DEG;
      const look = last ? sun : new Vector3(Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch));
      const [s, c] = [Math.sin(pitch), Math.cos(pitch)];
      from(look, wide, (m.tall / 2) * c + wide * s);
      uniforms.look.value.copy(look);
      uniforms.deep.value = (m.tall / 2) * s + wide * c;
      renderer.setRenderTarget(big);
      renderer.render(scene, camera);
      atlas.viewport.set(view * d.w, row * d.h, d.w, d.h);
      atlas.scissor.set(view * d.w, row * d.h, d.w, d.h);
      atlas.scissorTest = true;
      // The smaller copies are made once, after the last picture.
      for (const t of atlas.textures) t.generateMipmaps = row === use.length - 1 && last;
      renderer.setRenderTarget(atlas);
      renderer.autoClear = false;
      renderer.render(pane, camera);
      renderer.autoClear = true;
      if (!last && view % d.yaws === d.yaws - 1) await breathe();
    }
    m.wood.dispose();
    m.leaf.dispose();
    await breathe();
  }
  renderer.setRenderTarget(null);
  renderer.autoClear = before.auto;
  renderer.shadowMap.enabled = before.shadow;
  renderer.setClearColor(before.clear, before.alpha);
  for (const x of [big, dark, needles, picture, copy, quad.geometry, ...Object.values(looks), ...Object.values(cuts)]) x.dispose();

  /* ---------- The forest ---------- */
  const COMMON = `
attribute vec4 at; attribute vec4 who; uniform vec4 sizes[${use.length}];
const float PI2 = 6.2831853;
/* Which way is right and up in a picture taken from this side. */
void sides(vec3 look, out vec3 right, out vec3 up) { right = normalize(vec3(look.z, 0.0, -look.x)); up = cross(look, right); }`;
  const drawn = new ShaderMaterial({
    lights: true,
    fog: true,
    alphaToCoverage: true,
    uniforms: UniformsUtils.merge([UniformsLib.lights, UniformsLib.fog, { atlas0: { value: null }, atlas1: { value: null }, sizes: { value: sizes }, sunlight: { value: light.sun }, skylight: { value: light.sky }, earthlight: { value: light.earth }, sunAt: { value: sun } }]),
    vertexShader: `${COMMON}
uniform float uTime; varying vec2 vOff; varying float vCloud; flat varying vec4 vWho; flat varying vec3 vLook, vMid; flat varying vec2 vTurn; flat varying vec2 vScale;
#include <fog_pars_vertex>
#include <shadowmap_pars_vertex>
float hash21(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y); }
void main() {
  vec4 size = sizes[int(who.x)];
  float tall = at.w, wide = at.w * who.z;
  vec3 mid = at.xyz + vec3(0.0, size.y * tall, 0.0);
  vec3 look = normalize(cameraPosition - mid), right, up; sides(look, right, up);
  float c = length(look.xz), s = look.y;
  vec2 half_ = vec2(size.x * wide, size.y * tall * c + size.x * wide * s);
  vOff = position.xy * 2.0; vec2 off = vOff * half_;
  vec3 p = mid + right * off.x + up * off.y;
  // The wind leans the whole tree a little, most at the top.
  float gust = at.x * 0.21 + at.z * 0.13, blow = sin(uTime * 0.9 + gust) + 0.5 * sin(uTime * 2.1 + gust * 3.1);
  float high = max(0.0, p.y - at.y);
  p.xz += vec2(blow, blow * 0.5) * 0.0007 * high * high;
  vWho = who; vLook = look; vMid = mid; vScale = vec2(wide, tall);
  vTurn = vec2(clamp((atan(look.x, look.z) / ${(YAW * DEG).toFixed(5)} * 0.5 + 0.5) * ${(d.yaws - 1).toFixed(1)}, 0.0, ${(d.yaws - 1).toFixed(1)}), asin(s));
  vec2 cAt = at.xz * 0.0085 + vec2(uTime * 0.012, -uTime * 0.004);
  vCloud = mix(0.42, 1.0, smoothstep(0.26, 0.5, vnoise(cAt) * 0.7 + vnoise(cAt * 2.7 + 9.0) * 0.3));
  vec4 mvPosition = viewMatrix * vec4(p, 1.0);
  gl_Position = projectionMatrix * mvPosition;
  #if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
  vDirectionalShadowCoord[0] = vec4(0.0);
  #endif
  #include <fog_vertex>
}`,
    fragmentShader: `
#include <common>
#include <packing>
#include <fog_pars_fragment>
#include <shadowmap_pars_fragment>
uniform sampler2D atlas0, atlas1; uniform vec4 sizes[${use.length}]; uniform vec3 sunlight, skylight, earthlight, sunAt; uniform mat4 projectionMatrix;
#if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
uniform mat4 directionalShadowMatrix[ NUM_DIR_LIGHT_SHADOWS ];
#endif
varying vec2 vOff; varying float vCloud; flat varying vec4 vWho; flat varying vec3 vLook, vMid; flat varying vec2 vTurn; flat varying vec2 vScale;
const vec3 DOWN = vec3(${PITCH.map((p) => (p * DEG).toFixed(5)).join(", ")});
/* One picture: the point of it that shows this point of the tree. */
void look(float yaw, int row, vec2 off, float c, float level, float share, inout vec4 colour, inout vec4 light) {
  vec4 size = sizes[int(vWho.x)];
  float cj = cos(DOWN[row]), sj = sin(DOWN[row]);
  vec2 q = vec2(off.x / size.x, off.y * cj / max(c, 0.2) / (size.y * cj + size.x * sj)) * 0.5 + 0.5;
  if (q.x < 0.015 || q.x > 0.985 || q.y < 0.01 || q.y > 0.99) return;
  vec2 uv = (vec2(yaw + float(row) * ${d.yaws.toFixed(1)}, vWho.x) + q) / vec2(${views.toFixed(1)}, ${use.length.toFixed(1)});
  colour += textureLod(atlas0, uv, level) * share; light += textureLod(atlas1, uv, level) * share;
}
void main() {
  vec4 size = sizes[int(vWho.x)];
  float c = cos(vTurn.y), s = sin(vTurn.y);
  // In the metres of the model.
  vec2 half_ = vec2(size.x, size.y * c + size.x * s * vScale.x / vScale.y), off = vOff * half_;
  vec2 step_ = fwidth(vOff) * 0.5 * vec2(${d.w.toFixed(1)}, ${d.h.toFixed(1)});
  float level = clamp(log2(max(step_.x, step_.y)), 0.0, 2.0);
  float y0 = floor(vTurn.x), yf = smoothstep(0.3, 0.7, vTurn.x - y0), y1 = min(y0 + 1.0, ${(d.yaws - 1).toFixed(1)});
  int r0 = vTurn.y < DOWN[1] ? 0 : 1; float rf = smoothstep(0.3, 0.7, clamp((vTurn.y - DOWN[r0]) / (DOWN[r0 + 1] - DOWN[r0]), 0.0, 1.0));
  vec4 a = vec4(0.0), b = vec4(0.0);
  if (yf < 0.999) { if (rf < 0.999) look(y0, r0, off, c, level, (1.0 - yf) * (1.0 - rf), a, b); if (rf > 0.001) look(y0, r0 + 1, off, c, level, (1.0 - yf) * rf, a, b); }
  if (yf > 0.001) { if (rf < 0.999) look(y1, r0, off, c, level, yf * (1.0 - rf), a, b); if (rf > 0.001) look(y1, r0 + 1, off, c, level, yf * rf, a, b); }
  if (a.a < 0.1) discard;
  b /= a.a; vec3 base = a.rgb / a.a; base *= base;
  base *= mix(vec3(1.2, 1.26, 1.3), vec3(1.85, 1.72, 1.4), vWho.y);
  float deep = (b.a * 2.0 - 1.0) * (size.y * vScale.y * s + size.x * vScale.x * c);
  vec3 right = normalize(vec3(vLook.z, 0.0, -vLook.x)), up = cross(vLook, right);
  vec3 p = vMid + right * off.x * vScale.x + up * off.y * vScale.y + vLook * deep;
  float on = 1.0;
  #if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
  {
    // The tree's own shade is in the picture already, so step past it toward the sun and ask about its neighbours.
    vec3 q = p + sunAt * max(0.0, 0.8 - dot(p - vMid, sunAt));
    DirectionalLightShadow k = directionalLightShadows[0];
    on = getShadow(directionalShadowMap[0], k.shadowMapSize, k.shadowIntensity, k.shadowBias, k.shadowRadius * 1.6, directionalShadowMatrix[0] * vec4(q, 1.0));
  }
  #endif
  on *= vCloud;
  // Close to the ground the neighbours hide the sky.
  float open = b.z * mix(0.35, 1.0, smoothstep(-size.y * vScale.y, size.y * vScale.y * 0.4, p.y - vMid.y));
  vec3 col = base * (sunlight * b.x * on + mix(earthlight, skylight, 0.72) * open) * 0.3183 + base * vec3(1.35, 1.12, 0.45) * sunlight * b.y * on * 0.30;
  gl_FragColor = vec4(col, clamp((a.a - 0.12) * 1.55, 0.0, 1.0));
  vec4 clip = projectionMatrix * viewMatrix * vec4(p, 1.0);
  gl_FragDepth = clamp(clip.z / clip.w * 0.5 + 0.5, 0.0, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
  #include <fog_fragment>
}`,
  });
  Object.assign(drawn.uniforms, shared);
  drawn.uniforms.atlas0!.value = atlas.textures[0];
  drawn.uniforms.atlas1!.value = atlas.textures[1];
  /* What stands between the sun and the ground: the tree as the sun sees it. */
  const cast = new ShaderMaterial({
    uniforms: { atlas0: { value: atlas.textures[0] }, sizes: { value: sizes }, sunAt: { value: sun } },
    side: DoubleSide,
    vertexShader: `${COMMON}
uniform vec3 sunAt; varying vec2 vUv;
void main() {
  vec4 size = sizes[int(who.x)]; vec3 right, up; sides(sunAt, right, up);
  float tall = at.w, wide = at.w * who.z; vec3 mid = at.xyz + vec3(0.0, size.y * tall, 0.0);
  vec2 half_ = vec2(size.x * wide, size.y * tall * length(sunAt.xz) + size.x * tall * sunAt.y);
  vUv = (vec2(${(views - 1).toFixed(1)}, who.x) + position.xy + 0.5) / vec2(${views.toFixed(1)}, ${use.length.toFixed(1)});
  gl_Position = projectionMatrix * viewMatrix * vec4(mid + right * position.x * 2.0 * half_.x + up * position.y * 2.0 * half_.y, 1.0);
}`,
    fragmentShader: `
#include <common>
#include <packing>
uniform sampler2D atlas0; varying vec2 vUv;
void main() { float grain = fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584)))); if (textureLod(atlas0, vUv, 0.0).a < 0.2 + 0.5 * grain) discard; gl_FragColor = packDepthToRGBA(gl_FragCoord.z); }`,
  });
  return {
    atlas,
    shapes: use.length,
    /** All the trees as one mesh. */
    plant(trees: Standing[], seed: number) {
      const u = rng(seed);
      const g = new InstancedBufferGeometry();
      const flat = new PlaneGeometry(1, 1);
      g.index = flat.index;
      g.setAttribute("position", flat.getAttribute("position"));
      const [at, who] = [new Float32Array(trees.length * 4), new Float32Array(trees.length * 4)];
      const of = (kind: number) => sizes.map((s, i) => [s.z, i] as const).filter(([k]) => k === kind).map(([, i]) => i);
      const shapes = [0, 1, 2, 3, 4].map(of);
      trees.forEach((t, i) => {
        const own_ = shapes[t.kind]!;
        const shape = own_[Math.floor(u() * own_.length)]!;
        const scale = t.h / (sizes[shape]!.y * 2);
        at.set([t.x, t.y, t.z, scale], i * 4);
        who.set([shape, t.tint, 0.88 + 0.3 * u(), u()], i * 4);
      });
      g.setAttribute("at", new InstancedBufferAttribute(at, 4));
      g.setAttribute("who", new InstancedBufferAttribute(who, 4));
      g.instanceCount = trees.length;
      const mesh = new Mesh(g, drawn);
      mesh.customDepthMaterial = cast;
      mesh.castShadow = mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      return mesh;
    },
  };
}
