/**
 * A two-lane county road through planted pine. The truck stays where it is and the land goes by: every frame Rust gives
 * the line of the road near the truck, and the pavement, the verge, the grass and the pines are all placed along it.
 */
import {
  BufferGeometry, DataTexture, DoubleSide, Float32BufferAttribute, FloatType, FrontSide, GLSL3, InstancedBufferAttribute, InstancedBufferGeometry, Mesh, NearestFilter, NoBlending,
  RawShaderMaterial, RGBAFormat, type Scene, type WebGLRenderer, type WebGLRenderTarget,
} from "three";
import { rng } from "../figures/lib";
import { BLADES, blades, straws, TILE, TUFT } from "./ground";
import { LIGHT, type Studio } from "./light";

/** Metres of road kept behind the drive axles and ahead of them, and between the points along it. */
export const BEHIND = 200;
export const AHEAD = 220;
export const GAP = 2;
const POINTS = Math.round(BEHIND / GAP) + Math.round(AHEAD / GAP) + 1;
/** The truck keeps to the right-hand lane, this far from the middle of the road. */
export const LANE = 1.85;
/** Half the pavement, and how far from the middle the pines start. */
const EDGE = 3.65;
export const CLEARING = 15.5;

/** Height of the verge, some metres from the middle of the road: a shoulder, a ditch, then the forest floor. */
const VERGE = [[0, 0], [EDGE, 0], [EDGE + 0.12, -0.05], [5, -0.12], [7.6, -0.72], [8.6, -0.74], [11.5, 0.05], [14, 0.28], [22, 0.45], [40, 0.6], [100, 0.9]] as const;
export function verge(q: number) {
  const a = Math.abs(q);
  const i = VERGE.findIndex(([far]) => far >= a);
  if (i <= 0) return i ? VERGE[VERGE.length - 1]![1] : 0;
  const [[a0, h0], [a1, h1]] = [VERGE[i - 1]!, VERGE[i]!];
  return h0 + ((h1 - h0) * (a - a0)) / (a1 - a0);
}

/* Where a point beside the road is, from its distance along it, its distance to the left of the middle and its height. */
const WAY = `
uniform highp sampler2D way; uniform float at, grade;
vec4 station(float s) {
  float f = clamp((s + ${BEHIND.toFixed(1)}) / ${GAP.toFixed(1)}, 0.0, ${(POINTS - 1.001).toFixed(3)}); int i = int(f);
  return mix(texelFetch(way, ivec2(i, 0), 0), texelFetch(way, ivec2(i + 1, 0), 0), f - float(i));
}
vec3 beside(float s, float q, float high) {
  vec4 w = station(s); float left = q + ${LANE.toFixed(2)};
  vec3 p = vec3(w.x - sin(w.w) * left, w.z + high, -(w.y + cos(w.w) * left));
  p.y += grade * p.x; return p;
}
float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
/* The sun on the ground. Its map covers what is near the truck, and gives way to the shade such rows of pines throw. */
float shaded(vec3 w, vec2 p, float over) {
  vec4 e = shadeFrom * vec4(w, 1.0); float off = smoothstep(0.70, 0.98, max(abs(e.x), abs(e.y)));
  float on = off < 1.0 ? lit(w, over) : 1.0;
  if (off > 0.0) {
    float fleck = 0.08 + 0.7 * smoothstep(0.5, 0.78, 0.6 * soft(p * 0.5) + 0.4 * soft(p * 1.6));
    float under = max(smoothstep(0.5, 4.5, -p.y * sign(sun.z)), smoothstep(${(CLEARING - 1).toFixed(1)}, ${(CLEARING + 3).toFixed(1)}, abs(p.y)));
    on = mix(on, mix(1.0, fleck, under), off);
  }
  return on;
}`;

const LAND_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; in vec3 position; out vec3 vw; out vec2 vq; out float vdeep;
${LIGHT}${WAY}
void main() {
  // Distances along the road are counted from a fixed post, so the ground's own bumps stay where they are.
  float s = position.x, q = position.y, far = smoothstep(4.0, 16.0, abs(q));
  vq = vec2(at + s, q); vdeep = far;
  vw = beside(s, q, position.z + far * 0.5 * (soft(vq * 0.11) - 0.5));
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const LAND_F = `precision highp float;
in vec3 vw; in vec2 vq; in float vdeep; layout(location = 0) out vec4 colour;
uniform sampler2D straw, strawFacing; uniform highp sampler2D sharp; uniform float smear;
${LIGHT}${WAY}
/* What a camera's shutter leaves of a pattern this fine, once the road has run past it. */
float held(float size) { float k = smear / size; return exp(-k * k * 4.0); }
/* Noise on the ground, drawn out along the road by the same shutter. */
float grit(vec2 p, float size) { float k = held(size); return mix(soft(vec2(p.x / (size + smear * 2.5), p.y / size)), soft(p / size), k); }
void main() {
  vec2 p = vq; float q = p.y, a = abs(q);
  float wide = max(fwidth(q), 1e-4), far = distance(eye, vw), fine = 1.0 / (1.0 + far * 0.06);
  vec3 up = normalize(cross(dFdy(vw), dFdx(vw))); if (up.y < 0.0) up = -up;
  vec3 n = up; float rough = 0.0;
  // Old asphalt: grey stones in worn tar, darker where tires run and oil drips, mended cracks across it.
  float stones = grit(p, 0.012) * 0.6 + grit(p + 3.0, 0.026) * 0.4;
  float lane = abs(a - 1.85), track = exp(-pow((lane - 0.95) / 0.27, 2.0));
  vec3 tar = vec3(0.083, 0.081, 0.078) * (0.62 + 0.76 * mix(0.5, stones, fine)) * (0.84 + 0.32 * grit(p, 1.7));
  tar *= 1.0 - 0.13 * track - 0.12 * exp(-lane * lane * 9.0) * grit(p * vec2(0.3, 1.0), 0.4);
  float line = p.x + 0.35 * soft(vec2(q * 2.3, floor(p.x / 9.0) * 7.0)) + 0.12 * soft(vec2(q * 9.0, 3.0));
  float crack = (1.0 - smoothstep(0.0, 0.05, abs(mod(line, 9.0) - 4.5 - 2.0 * hash(vec2(floor(p.x / 9.0), 1.0))))) * step(0.35, hash(vec2(floor(p.x / 9.0), 5.0))) * held(0.05);
  tar *= 1.0 - 0.62 * crack;
  // Two yellow lines down the middle and a white one along each side, worn by traffic.
  float wear = 0.72 + 0.28 * smoothstep(0.25, 0.6, grit(p, 0.06)) * smoothstep(0.1, 0.5, grit(p + 9.0, 0.5));
  float yellow = 1.0 - smoothstep(0.05 - wide * 0.5, 0.05 + wide * 0.5, abs(a - 0.1));
  float white = 1.0 - smoothstep(0.05 - wide * 0.5, 0.05 + wide * 0.5, abs(a - 3.36));
  vec3 base = mix(tar, vec3(0.50, 0.29, 0.045), yellow * wear); base = mix(base, vec3(0.50, 0.49, 0.46), white * wear);
  float shoulder = smoothstep(${(EDGE - 0.02).toFixed(2)}, ${(EDGE + 0.05).toFixed(2)}, a + 0.12 * (grit(p, 0.25) - 0.5));
  if (shoulder > 0.0) {
    // Red clay and gravel, then mown grass, then straw under the pines.
    vec3 clay = mix(vec3(0.200, 0.105, 0.052), vec3(0.260, 0.185, 0.120), grit(p, 0.03)) * (0.7 + 0.6 * grit(p, 0.6));
    vec3 grass = mix(vec3(0.060, 0.076, 0.021), vec3(0.165, 0.150, 0.062), grit(p, 0.9) * 0.6 + grit(p, 0.05) * 0.4) * (0.7 + 0.6 * grit(p + 5.0, 0.12));
    float sown = smoothstep(0.35, 0.6, grit(p, 0.7) * 0.6 + grit(p, 0.13) * 0.4 + (a - 5.3) * 0.32);
    vec3 side = mix(clay, grass, sown);
    float under = smoothstep(12.5, 16.5, a + 3.0 * (soft(p * 0.4) - 0.5));
    if (under > 0.0) {
      vec4 c = texture(straw, p / ${TILE.toFixed(2)}), f = texture(strawFacing, p / ${TILE.toFixed(2)}); vec3 s = c.rgb / max(c.a, 0.02);
      side = mix(side, mix(vec3(0.05, 0.036, 0.026), s * s, c.a), under * (0.6 + 0.4 * soft(p * 0.7)));
    }
    base = mix(base, side, shoulder);
  }
  float on = shaded(vw, vq, a < 12.0 ? 0.02 : 0.3);
  vec3 v = normalize(eye - vw);
  float graze = pow(1.0 - max(dot(n, v), 0.0), 5.0) * 0.25 * (1.0 - shoulder);
  float shine = pow(max(dot(n, normalize(v + sun)), 0.0), 14.0) * 0.03 * (1.0 - shoulder) * (0.6 + 0.8 * track);
  vec3 c = base * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, mix(0.95, 0.55, smoothstep(14.0, 22.0, a))));
  colour = vec4(tame(c + graze * skylight * 0.8 + shine * sunlight * on), 1.0);
}`;

/** Grass repeats along this much road. */
const RUN = 120;
const GRASS_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; uniform vec2 rush;
in vec3 position; in vec4 spot; in vec2 kind;
out vec3 vw; out vec2 vb, vq; out float vs;
${LIGHT}${WAY}
void main() {
  float s = mod(spot.x - at, ${RUN.toFixed(1)}) - 42.0;
  float size = ${TUFT.toFixed(2)} * spot.z * smoothstep(-42.0, -36.0, s) * (1.0 - smoothstep(${(RUN - 62).toFixed(1)}, ${(RUN - 42).toFixed(1)}, s));
  float a = spot.w + position.z * 1.5708, up = position.y + 0.5;
  vec3 p = vec3(cos(a) * position.x, up, sin(a) * position.x) * size;
  // Air dragged along by the truck lays the grass over as it goes by, and lets it up behind.
  float close = exp(-max(abs(spot.y) - 4.0, 0.0) * 0.45), wake = smoothstep(8.0, 5.0, s) * smoothstep(-34.0, -13.0, s);
  float lean = rush.x * close * wake * (0.8 + 0.35 * sin(s * 1.7 + spot.w * 9.0)) + 0.10 * sin(rush.y * 2.1 + spot.w * 3.0 + spot.x * 0.4);
  p.x += lean * up * up * size; p.y *= 1.0 - 0.35 * min(lean * lean, 1.0);
  vw = beside(s, spot.y, kind.y) + p; vb = vec2((kind.x + position.x + 0.5) / ${BLADES}.0, up); vs = fract(spot.w * 3.7); vq = vec2(at + s, spot.y);
  gl_Position = size < 0.02 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const GRASS_F = `precision highp float;
in vec3 vw; in vec2 vb, vq; in float vs; layout(location = 0) out vec4 colour;
uniform sampler2D blades, bladeFacing;
${LIGHT}${WAY}
void main() {
  vec4 c = texture(blades, vb); if (c.a < 0.04) discard;
  vec3 base = c.rgb / c.a; base *= base; vec4 f = texture(bladeFacing, vb) / c.a;
  vec3 v = normalize(eye - vw), n = normalize(vec3(f.x * 2.0 - 1.0, 0.8, 0.0) + v * 0.4);
  float on = shaded(vw, vq, 0.5), through = pow(max(dot(-v, sun), 0.0), 3.0);
  vec3 light = base * (sunlight * on * (max(dot(n, sun), 0.0) * 0.318 + 0.32 * through) + ambient(n, clamp(f.a, 0.0, 1.0) * 0.9));
  colour = vec4(tame(light), c.a * 1.3 + (fract(52.9829 * fract(dot(gl_FragCoord.xy + vs * 91.0, vec2(0.06711, 0.00584)))) - 0.5) * 0.5);
}`;

export class Road {
  readonly uniforms: Record<string, { value: unknown }>;
  private readonly line = new Float32Array(POINTS * 4);
  private readonly map: DataTexture;
  private readonly gone: { dispose(): void }[] = [];
  private grade = 0;

  /** Bakes the straw and the grass each in a turn of `rest`'s, then lays the road: the three at once held the page for
   *  over 40 ms at phone speed. Nothing is added to the scene until all of it is made. */
  static async make(renderer: WebGLRenderer, studio: Studio, scene: Scene, tufts: number, detail: number, rest: () => Promise<void>) {
    const tile = straws(renderer, detail);
    await rest();
    const blade = blades(renderer, detail / 2);
    await rest();
    return new Road(studio, scene, tufts, tile, blade);
  }

  private constructor(studio: Studio, scene: Scene, tufts: number, tile: WebGLRenderTarget, blade: WebGLRenderTarget) {
    this.map = new DataTexture(this.line, POINTS, 1, RGBAFormat, FloatType);
    this.map.minFilter = this.map.magFilter = NearestFilter;
    this.uniforms = {
      ...studio.uniforms,
      way: { value: this.map },
      at: { value: 0 },
      grade: { value: 0 },
      smear: { value: 0 },
      rush: { value: [0, 0] },
      sharp: { value: studio.depths },
      straw: { value: tile.textures[0] },
      strawFacing: { value: tile.textures[1] },
      blades: { value: blade.textures[0] },
      bladeFacing: { value: blade.textures[1] },
    };
    const make = (vertexShader: string, fragmentShader: string, side: typeof FrontSide | typeof DoubleSide) =>
      new RawShaderMaterial({ glslVersion: GLSL3, uniforms: this.uniforms, vertexShader, fragmentShader, side, blending: NoBlending });

    const across = [...VERGE.slice(1).map(([a]) => a), 1.8, 6.2, 9.6, 12.8, 17, 30, 60].flatMap((a) => [a, -a]).concat(0).sort((a, b) => a - b);
    const along = Array.from({ length: POINTS }, (_, i) => i * GAP - BEHIND);
    const spots = along.flatMap((s) => across.flatMap((q) => [s, q, verge(q)]));
    const index: number[] = [];
    for (let i = 0; i < along.length - 1; i++)
      for (let k = 0; k < across.length - 1; k++) {
        const a = i * across.length + k;
        index.push(a, a + across.length, a + 1, a + 1, a + across.length, a + across.length + 1);
      }
    const g = new BufferGeometry();
    g.setAttribute("position", new Float32BufferAttribute(spots, 3));
    g.setIndex(index);
    const land = new Mesh(g, make(LAND_V, LAND_F, DoubleSide));

    const u = rng(53);
    const [where, kind]: [number[], number[]] = [[], []];
    for (let i = 0; i < tufts; i++) {
      // Short on the mown shoulder, tall in the ditch and along the trees.
      const q = (u() < 0.5 ? -1 : 1) * (4.7 + 12.5 * u() ** 0.8);
      const a = Math.abs(q);
      const tall = a < 6.4 ? 0.2 + 0.22 * u() : a < 9 ? 0.4 + 0.65 * u() : a < 13 ? 0.28 + 0.35 * u() : 0.4 + 0.7 * u();
      where.push(u() * RUN, q, tall, u() * 6.28);
      kind.push(Math.floor(u() * BLADES), verge(q) - 0.04);
    }
    const tuft = new InstancedBufferGeometry();
    const corners = [-0.5, -0.5, 0.5, -0.5, 0.5, 0.5, -0.5, 0.5];
    tuft.setAttribute("position", new Float32BufferAttribute([0, 1].flatMap((k) => [0, 1, 2, 3].flatMap((i) => [corners[i * 2]!, corners[i * 2 + 1]!, k])), 3));
    tuft.setIndex([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    tuft.setAttribute("spot", new InstancedBufferAttribute(Float32Array.from(where), 4));
    tuft.setAttribute("kind", new InstancedBufferAttribute(Float32Array.from(kind), 2));
    tuft.instanceCount = tufts;
    const grass = new Mesh(tuft, make(GRASS_V, GRASS_F, DoubleSide));
    grass.material.alphaToCoverage = true;
    land.frustumCulled = grass.frustumCulled = false;
    land.renderOrder = 6;
    grass.renderOrder = 7;
    scene.add(land, grass);
    this.gone.push(this.map, tile, blade, g, land.material, tuft, grass.material);
  }

  /** `way` holds four numbers a point from Rust: forward, left, up and the heading. `at` is metres driven. */
  follow(way: Float32Array, at: number, grade: number, smear: number, rush: number, time: number) {
    this.line.set(way);
    this.map.needsUpdate = true;
    this.grade = grade;
    // Counting starts again every so often, on a whole number of grass runs, to keep the numbers small.
    this.uniforms.at!.value = at % (RUN * 40);
    this.uniforms.grade!.value = grade;
    this.uniforms.smear!.value = smear;
    this.uniforms.rush!.value = [rush, time % 1000];
  }
  /** The place `s` metres along the road and `q` metres left of its middle, as x, y and z. */
  spot(s: number, q: number, out: [number, number, number]) {
    const f = Math.min(POINTS - 1.001, Math.max(0, (s + BEHIND) / GAP));
    const i = Math.floor(f);
    const [a, b, t] = [i * 4, i * 4 + 4, f - i];
    const l = this.line;
    const get = (k: number) => l[a + k]! + (l[b + k]! - l[a + k]!) * t;
    const [face, left] = [get(3), q + LANE];
    out[0] = get(0) - Math.sin(face) * left;
    out[1] = get(2) + verge(q) + this.grade * out[0];
    out[2] = -(get(1) + Math.cos(face) * left);
    return out;
  }
  dispose() {
    for (const x of this.gone) x.dispose();
  }
}
