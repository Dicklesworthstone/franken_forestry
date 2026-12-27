/**
 * The floor of a pine stand. Fallen needles lie in their bundles of three on a tile that repeats without a seam, and
 * grass grows where light gets down. Both are drawn once from single needles and blades, like the shoots overhead.
 */
import {
  DoubleSide,
  Float32BufferAttribute,
  FrontSide,
  GLSL3,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  NoBlending,
  OrthographicCamera,
  PlaneGeometry,
  RawShaderMaterial,
  RepeatWrapping,
  Scene,
  Vector3,
  WebGLRenderTarget,
  type BufferGeometry,
  type WebGLRenderer,
} from "three";
import { finish, rng } from "../figures/lib";
import { LIGHT, type Studio } from "./light";
import { ribbon, shed, stripGeometry, stripMaterial, strips } from "./needles";

/** Metres across the straw tile, and across one grass tuft. */
export const TILE = 1.3;
export const TUFT = 0.9;
const TUFTS = 4;
export const BLADES = TUFTS;

function* straw() {
  const s = strips();
  const u = rng(77);
  const pile = 2300;
  for (let i = 0; i < pile; i++) {
    const [x, y] = [(u() - 0.5) * TILE, (u() - 0.5) * TILE];
    const a = u() * Math.PI * 2;
    const z = (i / pile) * 0.05;
    const long = 0.13 + 0.08 * u();
    const old = u();
    // Fresh straw is orange brown. It greys as it rots into the layer below.
    const age = 0.25 + 0.75 * (i / pile);
    const tint: [number, number, number] = [(0.13 + 0.17 * old) * age, (0.072 + 0.092 * old) * age, (0.040 + 0.045 * old) * age];
    const bend = (u() - 0.5) * 0.7;
    for (let k = 0; k < 3; k++) {
      const way = a + (k - 1) * (0.05 + 0.1 * u());
      const points = Array.from({ length: 5 }, (_, j) => {
        const t = j / 4;
        const b = way + bend * t;
        return new Vector3(x + Math.cos(b) * long * t, y + Math.sin(b) * long * t, z + 0.008 * Math.sin(t * 3));
      });
      // A needle that runs off one side comes back on the other.
      for (const dx of [-1, 0, 1])
        for (const dy of [-1, 0, 1]) {
          if (dx && Math.abs(x + dx * TILE) > TILE * 0.5 + long) continue;
          if (dy && Math.abs(y + dy * TILE) > TILE * 0.5 + long) continue;
          ribbon(s, points.map((p) => new Vector3(p.x + dx * TILE, p.y + dy * TILE, p.z)), (t) => 0.00095 * (1 - 0.5 * t), tint, () => 0.35 + 0.65 * (i / pile));
        }
    }
    if (i % 100 === 99) yield;
  }
  return stripGeometry(s);
}
function tuft(seed: number) {
  const s = strips();
  const u = rng(seed);
  for (let i = 0; i < 85; i++) {
    const a = u() * Math.PI * 2;
    const root = new Vector3(Math.cos(a) * 0.05 * u(), -TUFT / 2, Math.sin(a) * 0.05 * u());
    const tall = 0.28 + 0.52 * u() ** 1.4;
    const arch = 0.1 + 0.5 * u();
    const dead = u() < 0.32;
    const v = 0.7 + 0.5 * u();
    const tint: [number, number, number] = dead ? [0.3 * v, 0.215 * v, 0.115 * v] : [0.095 * v, 0.135 * v, 0.04 * v];
    const points = Array.from({ length: 8 }, (_, j) => {
      const t = j / 7;
      return root.clone().add(new Vector3(Math.cos(a) * arch * tall * t * t, tall * (t - 0.28 * arch * t ** 3), Math.sin(a) * arch * tall * t * t));
    });
    ribbon(s, points, (t) => 0.0024 * (1 - t ** 3), tint, (t) => 0.3 + 0.7 * t);
  }
  return stripGeometry(s);
}

function bake(renderer: WebGLRenderer, size: number, across: number, wide: number, shapes: BufferGeometry[], wrap: boolean) {
  const target = new WebGLRenderTarget(size * across, size, {
    count: 2,
    samples: 4,
    minFilter: LinearMipmapLinearFilter,
    magFilter: LinearFilter,
    generateMipmaps: true,
    ...(wrap ? { wrapS: RepeatWrapping, wrapT: RepeatWrapping } : {}),
  });
  target.textures.forEach((t) => (t.anisotropy = 8));
  const h = wide / 2;
  const camera = new OrthographicCamera(-h, h, h, -h, -2, 2);
  const material = stripMaterial();
  const before = { target: renderer.getRenderTarget(), auto: renderer.autoClear };
  renderer.setRenderTarget(target);
  renderer.setClearColor(0x000000, 0);
  renderer.clear();
  renderer.autoClear = false;
  shapes.forEach((shape, i) => {
    const scene = new Scene().add(new Mesh(shape, material));
    target.viewport.set(i * size, 0, size, size);
    renderer.setRenderTarget(target);
    renderer.render(scene, camera);
    shape.dispose();
  });
  material.dispose();
  renderer.setRenderTarget(before.target);
  renderer.autoClear = before.auto;
  return shed(renderer, target);
}

/** The straw tile, and a strip of grass tufts to stand on cards. Three scenes bake them, each in its own context, from
 *  the same seeded needles and blades, so those are made once and kept: a bake frees only its context's copy. Making
 *  the straw again cost each later scene 24 ms of building as it scrolled in, and a phone four times that. */
let strawShape: BufferGeometry | undefined;
let tuftShapes: BufferGeometry[] | undefined;
export const straws = (renderer: WebGLRenderer, size: number) => bake(renderer, size, 1, TILE, [(strawShape ??= finish(straw()))], true);
/** Makes the straw a hundred bundles a step, for `pace`, if no scene has yet. */
export function* strawReady() {
  if (strawShape) return;
  const made = yield* straw();
  strawShape ??= made;
}
export const blades = (renderer: WebGLRenderer, size: number) =>
  bake(renderer, size, TUFTS, TUFT, (tuftShapes ??= Array.from({ length: TUFTS }, (_, i) => tuft(300 + i))), false);

/** The same rolling floor as `ground` in light.ts, for placing things on it. */
export const rise = (x: number, z: number) => 0.32 * Math.sin(x * 0.07 + 1.1) + 0.28 * Math.sin(z * 0.09 + x * 0.03);

const FLOOR_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; in vec3 position; out vec3 vw;
${LIGHT}
void main() { vw = vec3(position.x, ground(position.xz), position.z); gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0); }`;
const FLOOR_F = `precision highp float;
in vec3 vw; layout(location = 0) out vec4 colour;
uniform sampler2D straw, strawFacing; uniform float green;
${LIGHT}
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
void main() {
  vec2 p = vw.xz;
  // The same tile laid twice at different angles, so the eye finds no pattern.
  vec2 a = p / ${TILE.toFixed(2)}, b = mat2(0.809, 0.588, -0.588, 0.809) * p / ${(TILE * 1.37).toFixed(3)} + 0.37;
  float blend = smoothstep(0.35, 0.65, noise(p * 0.8) * 0.7 + noise(p * 5.0) * 0.3);
  vec4 c = mix(texture(straw, a), texture(straw, b), blend), f = mix(texture(strawFacing, a), texture(strawFacing, b), blend);
  float cover = max(c.a, 0.02);
  vec3 base = c.rgb / cover; base *= base;
  vec3 soil = vec3(0.060, 0.043, 0.031);
  // Straw drifts: thick in places, thin over bare sandy soil in others.
  float thick = smoothstep(0.12, 0.5, noise(p * 0.45 + 7.0) * 0.6 + noise(p * 2.1) * 0.4 + 0.22 - green * 0.12);
  base = mix(soil * (0.7 + 0.6 * noise(p * 30.0)), base, c.a * mix(0.35, 1.0, thick));
  base *= 0.75 + 0.5 * noise(p * 0.22 + 3.0);
  vec3 weeds = mix(vec3(0.050, 0.070, 0.022), vec3(0.120, 0.125, 0.050), noise(p * 9.0));
  base = mix(base, weeds, green * smoothstep(0.35, 0.75, noise(p * 0.6 + 40.0) * 0.6 + noise(p * 3.0) * 0.4) * 0.8);
  vec3 m = f.xyz / cover * 2.0 - 1.0;
  vec3 slope = normalize(vec3(-0.0224 * cos(p.x * 0.07 + 1.1), 1.0, -0.0252 * cos(p.y * 0.09)));
  vec3 n = normalize(slope + vec3(m.x, 0.0, -m.y) * 0.55 * c.a);
  float on = lit(vw, 0.0);
  vec3 v = normalize(eye - vw);
  // Waxy needles glint when the sun is low and ahead.
  float shine = pow(max(dot(n, normalize(v + sun)), 0.0), 24.0) * 0.05 * c.a;
  vec3 light = base * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, 0.72 * mix(0.55, 1.0, f.a / cover)));
  colour = vec4(tame(light + shine * sunlight * on), 1.0);
}`;
const GRASS_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; uniform float green;
in vec3 position; in vec2 uv; in vec4 spot; in vec2 kind;
uniform highp sampler2D gusts; uniform vec4 gustBox;
out vec3 vw; out vec2 vb; out float vs;
${LIGHT}
void main() {
  float s = ${TUFT.toFixed(2)} * spot.z * (0.55 + 0.75 * green);
  float a = spot.w + position.z * 1.5708;
  vec3 p = vec3(cos(a) * position.x, position.y + 0.5, sin(a) * position.x) * s;
  // Grass lies over in the wind that is blowing where it stands.
  vec2 gust = texture(gusts, (spot.xy - gustBox.xy) / gustBox.zw).xy * exp(-2.2);
  float up = position.y + 0.5;
  p.xz += gust * 0.09 * up * up * s; p.y -= dot(gust, gust) * 0.006 * up * up * s;
  vw = vec3(spot.x, ground(spot.xy), spot.y) + p;
  vb = vec2((kind.x + position.x + 0.5) / ${TUFTS}.0, position.y + 0.5); vs = kind.y;
  gl_Position = kind.y > 0.25 + 0.75 * green ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const GRASS_F = `precision highp float;
in vec3 vw; in vec2 vb; in float vs; layout(location = 0) out vec4 colour;
uniform sampler2D blades, bladeFacing;
${LIGHT}
void main() {
  vec4 c = texture(blades, vb);
  if (c.a < 0.04) discard;
  vec3 base = c.rgb / c.a; base *= base; vec4 f = texture(bladeFacing, vb) / c.a;
  vec3 v = normalize(eye - vw);
  vec3 n = normalize(vec3(f.x * 2.0 - 1.0, 0.8, 0.0) + v * 0.4);
  float on = lit(vw, 0.6);
  float through = pow(max(dot(-v, sun), 0.0), 3.0);
  vec3 light = base * (sunlight * on * (max(dot(n, sun), 0.0) * 0.318 + 0.32 * through) + ambient(n, clamp(f.a, 0.0, 1.0) * 0.9));
  colour = vec4(tame(light), c.a * 1.3 + (fract(52.9829 * fract(dot(gl_FragCoord.xy + vs * 91.0, vec2(0.06711, 0.00584)))) - 0.5) * 0.5);
}`;

export function lay(renderer: WebGLRenderer, studio: Studio, scene: Scene, detail: number, tufts: [x: number, z: number, size: number][], air: Record<string, { value: unknown }>) {
  const tile = straws(renderer, detail);
  const cards = blades(renderer, detail / 2);
  const uniforms = {
    ...studio.uniforms,
    ...air,
    straw: { value: tile.textures[0] },
    strawFacing: { value: tile.textures[1] },
    blades: { value: cards.textures[0] },
    bladeFacing: { value: cards.textures[1] },
    green: { value: 0 },
  };
  const make = (vertexShader: string, fragmentShader: string, side: typeof FrontSide | typeof DoubleSide) =>
    new RawShaderMaterial({ glslVersion: GLSL3, uniforms, vertexShader, fragmentShader, side, blending: NoBlending });
  const plane = new PlaneGeometry(320, 240, 120, 90).rotateX(-Math.PI / 2).translate(0, 0, -70);
  const floor = new Mesh(plane, make(FLOOR_V, FLOOR_F, FrontSide));
  floor.frustumCulled = false;
  floor.renderOrder = 4;

  // Two crossed cards a tuft.
  const g = new InstancedBufferGeometry();
  const corners = [-0.5, -0.5, 0.5, -0.5, 0.5, 0.5, -0.5, 0.5];
  g.setAttribute("position", new Float32BufferAttribute([0, 1].flatMap((k) => [0, 1, 2, 3].flatMap((i) => [corners[i * 2]!, corners[i * 2 + 1]!, k])), 3));
  g.setIndex([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
  const u = rng(31);
  g.setAttribute("spot", new InstancedBufferAttribute(Float32Array.from(tufts.flatMap(([x, z, size]) => [x, z, size, u() * 6.28])), 4));
  g.setAttribute("kind", new InstancedBufferAttribute(Float32Array.from(tufts.flatMap(() => [Math.floor(u() * TUFTS), u()])), 2));
  g.instanceCount = tufts.length;
  const grass = new Mesh(g, make(GRASS_V, GRASS_F, DoubleSide));
  grass.material.alphaToCoverage = true;
  grass.frustumCulled = false;
  grass.renderOrder = 5;
  scene.add(floor, grass);
  return { uniforms };
}
