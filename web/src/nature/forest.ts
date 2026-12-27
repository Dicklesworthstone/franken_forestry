/**
 * Draws a stand of pines. Each tree's size, place, sway and fall sit in a small texture, so a year of growth rewrites a
 * few thousand numbers and no geometry. Trees near the eye carry every shoot, those behind them share shoots, and the
 * sun's shadow map is drawn from the same trees.
 */
import {
  CylinderGeometry,
  DataTexture,
  DoubleSide,
  FloatType,
  FrontSide,
  GLSL3,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  Mesh,
  NearestFilter,
  NoBlending,
  RawShaderMaterial,
  RGBAFormat,
  Scene,
  type BufferGeometry,
  type WebGLRenderer,
} from "three";
import { BARK, bakingBark, type bakeBark } from "./bark";
import { LIGHT, type Studio } from "./light";
import { bakingNeedles, type bakeNeedles } from "./needles";
import { pine, sapling, trunk, type Grade, type Shape } from "./pine";

/**
 * Rows of the state texture.
 * place: x, ground, z, height. size: trunk width, share of the height with live branches, crown radius, seed.
 * state: lean, the way it leans, needles (1 green, 0.5 brown, 0 bare), and how much of the tree has been taken away.
 */
export const ROW = { place: 0, size: 1, state: 2, bend1: 3, bend2: 4 } as const;
const ROWS = 5;

/* Where a point of a tree is, once the trunk has bent in the wind and the tree has leaned. */
const TREE = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
uniform highp sampler2D state, sway, twig;
in float tree;
vec4 row(int r) { return texelFetch(state, ivec2(int(tree), r), 0); }
/* Max and Burkhart's loblolly taper, the one the sway model uses. */
float taper(float z) {
  float a = max(0.7431 - z, 0.0), b = max(0.1125 - z, 0.0);
  return sqrt(max(-3.0257 * (z - 1.0) + 1.4586 * (z * z - 1.0) - 1.4464 * a * a + 39.1081 * b * b, 0.0));
}
float curve(vec4 c, float s) { return s * s * (c.x + s * (c.y + s * (c.z + s * c.w))); }
/* Sideways shift of the trunk at a share of its height: what the wind does, and the crook it grew with. */
vec2 shift(float s, float tall, float seed) {
  vec4 q = texelFetch(sway, ivec2(int(tree), 0), 0);
  s = max(s, 0.0);
  vec2 wind = q.xy * curve(row(3), s) + q.zw * curve(row(4), s);
  vec2 crook = vec2(sin(seed * 60.0 + s * 5.0) - sin(seed * 60.0), cos(seed * 47.0 + s * 4.2) - cos(seed * 47.0)) * 0.010 * tall * s;
  return wind + crook;
}
vec3 spin(vec3 p, float a) { float c = cos(a), s = sin(a); return vec3(c * p.x - s * p.z, p.y, s * p.x + c * p.z); }
vec3 topple(vec3 p, float angle, float dir) {
  if (angle == 0.0) return p;
  float c = cos(angle), s = sin(angle); vec2 d = vec2(cos(dir), sin(dir));
  float along = dot(p.xz, d); vec2 side = p.xz - d * along;
  return vec3(side.x, 0.0, side.y) + vec3(d.x, 0.0, d.y) * (along * c + p.y * s) + vec3(0.0, p.y * c - along * s, 0.0);
}
const vec4 AWAY = vec4(2.0, 2.0, 2.0, 1.0);
`;
const TRUNK_V = `${TREE}
in vec3 position;
out vec3 vw, vn, vt; out vec2 vb; out float vs, vgone;
void main() {
  vec4 a = row(0), b = row(1), c = row(2); vgone = c.w;
  float tall = a.w, s = position.y, seed = b.w;
  float r = 0.5 * b.x * taper(s) / taper(min(1.37 / max(tall, 1.5), 0.5));
  // The foot spreads into the roots, more in some directions than others.
  float foot = exp(-s * tall * 3.2);
  r *= 1.0 + foot * (0.30 + 0.20 * sin(position.x * 5.0 + seed * 40.0)) + 0.025 * sin(position.x * 3.0 + s * tall * 1.7 + seed * 20.0);
  r = max(r, 0.004);
  vec3 n = vec3(cos(position.x), 0.0, sin(position.x));
  vec3 p = vec3(0.0, s * tall * 0.985, 0.0) + n * r;
  p.xz += shift(s, tall, seed);
  vw = a.xyz + topple(p, c.x, c.y); vn = topple(n, c.x, c.y); vt = topple(vec3(-n.z, 0.0, n.x), c.x, c.y);
  // Whole tiles around the trunk, at close to their true size.
  // Plates are smaller on a young trunk.
  float plate = mix(0.55, 1.0, smoothstep(0.18, 0.5, b.x));
  float wraps = max(1.0, floor(3.14159 * b.x / (${BARK.around.toFixed(2)} * plate) + 0.5));
  vb = vec2(position.x / 6.28318 * wraps + seed * 7.0, s * tall / (${BARK.up.toFixed(2)} * plate) + seed * 3.0); vs = s;
  gl_Position = tall < 0.3 || c.w >= 1.0 ? AWAY : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const TRUNK_F = `precision highp float;
in vec3 vw, vn, vt; in vec2 vb; in float vs, vgone;
layout(location = 0) out vec4 colour;
uniform sampler2D barkColour, barkFacing;
${LIGHT}
void main() {
  if (vgone > hash(gl_FragCoord.xy)) discard;
  vec3 n = normalize(vn), t = normalize(vt), up = cross(t, n);
  vec3 v = normalize(eye - vw);
  // Look into the furrows: step along the view until it meets the bark.
  vec2 uv = vb, slope = vec2(dot(v, t) / ${BARK.around.toFixed(2)}, dot(v, up) / ${BARK.up.toFixed(2)}) * ${BARK.deep.toFixed(3)} / max(dot(v, n), 0.25);
  float near = 1.0 - smoothstep(9.0, 22.0, distance(eye, vw));
  vec2 dx = dFdx(vb), dy = dFdy(vb);
  if (near > 0.0) {
    float high = 1.0; vec2 back = slope * near / 10.0; float h = textureGrad(barkColour, uv, dx, dy).a;
    for (int i = 0; i < 10 && h < high; i++) { high -= 0.1; uv -= back; h = textureGrad(barkColour, uv, dx, dy).a; }
  }
  vec4 c = textureGrad(barkColour, uv, dx, dy), f = textureGrad(barkFacing, uv, dx, dy);
  vec3 m = f.xyz * 2.0 - 1.0;
  // Bark is thinner and flakier toward the top.
  float high = smoothstep(0.35, 0.75, vs);
  m.xy *= 1.0 - 0.55 * high;
  vec3 w = normalize(t * m.x + up * m.y + n * m.z);
  vec3 base = mix(vec3(0.135, 0.092, 0.066), c.rgb * c.rgb, 0.8);
  base = mix(base, vec3(0.27, 0.150, 0.088) * (0.45 + 0.75 * c.a), high * 0.6);
  float on = lit(vw, 2.4);
  float open = f.a * (0.55 + 0.45 * smoothstep(0.0, 1.2, vw.y));
  vec3 light = sunlight * on * max(dot(w, sun), 0.0) * 0.318 + ambient(w, open);
  float graze = pow(1.0 - max(dot(w, v), 0.0), 5.0) * 0.04;
  colour = vec4(tame(base * light + graze * (sunlight * on * max(dot(-v, sun), 0.0) + skylight)), 1.0);
}`;

const CROWN = `${TREE}
in vec3 position, place, normal; in vec4 about; in vec2 uv;
/* A point of the crown, before the tree leans. */
vec3 crown(out vec3 n, out float keep) {
  vec4 a = row(0), b = row(1), c = row(2);
  float tall = a.w, live = tall * b.y, base = tall - live, seed = b.w;
  float high = base + about.x * live;
  // Dead branches lower than a person have long since gone.
  keep = about.z < 0.0 && high < 1.7 ? 0.0 : 1.0;
  float s = high / tall;
  float r = 0.5 * b.x * taper(clamp(s, 0.0, 1.0));
  vec3 out3 = place; float len = length(place.xz);
  if (len > 1e-4) out3.xz += place.xz / len * r / b.z * (1.0 - min(len, 1.0));
  vec3 p = vec3(0.0, high, 0.0) + out3 * b.z + position;
  p = spin(p, seed * 6.28318); n = spin(normal, seed * 6.28318);
  // A branch moves on its own spring, on top of the trunk.
  vec4 t = texelFetch(twig, ivec2(int(mod(abs(about.z) * 7.0 + tree * 13.0, 64.0)), 0), 0);
  p += t.xyz * about.y * b.z;
  p.xz += shift(p.y / tall, tall, seed);
  return p;
}`;
const WOOD_V = `${CROWN}
out vec3 vw, vn; out float vo, vdead, vgone; out vec2 vb;
void main() {
  vec4 a = row(0), c = row(2); vgone = c.w; vec3 n; float keep;
  vec3 p = crown(n, keep);
  vw = a.xyz + topple(p, c.x, c.y); vn = topple(n, c.x, c.y); vo = about.w; vdead = step(about.z, 0.0); vb = uv;
  gl_Position = a.w < 0.3 || c.w >= 1.0 || keep == 0.0 ? AWAY : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const WOOD_F = `precision highp float;
in vec3 vw, vn; in float vo, vdead, vgone; in vec2 vb;
layout(location = 0) out vec4 colour;
${LIGHT}
void main() {
  if (vgone > hash(gl_FragCoord.xy)) discard;
  vec3 n = normalize(vn);
  float grain = hash(floor(vec2(vb.x * 9.0, vw.y * 60.0 + vw.x * 40.0)));
  vec3 base = mix(vec3(0.150, 0.095, 0.062), vec3(0.205, 0.180, 0.155), vdead) * (0.65 + 0.6 * grain);
  float on = lit(vw, 1.6);
  colour = vec4(tame(base * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, vo))), 1.0);
}`;
const LEAF_V = `${CROWN}
out vec3 vw, vn; out float vo, vseed, vlive; out vec2 vb;
void main() {
  vec4 a = row(0), c = row(2); vlive = c.z * (1.0 - c.w); vec3 n; float keep;
  vec3 p = crown(n, keep);
  vw = a.xyz + topple(p, c.x, c.y); vn = topple(n, c.x, c.y); vo = about.w; vb = uv;
  vseed = fract(about.z * 0.618 + tree * 0.37 + floor(float(gl_VertexID) / 4.0) * 0.7549);
  gl_Position = a.w < 0.3 || c.w >= 1.0 || c.z <= 0.0 ? AWAY : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
/* A pixel far away holds a dozen needles and the sky between them. The texture knows what share of it is needle, and
   that share of the pixel's samples is what gets drawn, so a crown thins out honestly instead of filling in. */
const COVER = `
float sieve(vec2 p, float card) { return fract(52.9829 * fract(dot(p + card * vec2(47.0, 17.0), vec2(0.06711, 0.00584)))); }`;
const LEAF_F = `precision highp float;
in vec3 vw, vn; in float vo, vseed, vlive; in vec2 vb;
layout(location = 0) out vec4 colour;
uniform sampler2D needles, needleFacing;
${LIGHT}${COVER}
void main() {
  vec4 c = texture(needles, vb);
  float a = c.a;
  // A dying pine turns red brown, then drops its needles a shoot at a time.
  if (a < 0.03 || vseed > vlive * 2.0 + 0.01) discard;
  // Colour was stored under its coverage as a square root.
  vec3 base = c.rgb / max(c.a, 0.02); base *= base;
  vec4 f = texture(needleFacing, vb) / max(c.a, 0.02);
  vec3 px = dFdx(vw), py = dFdy(vw); vec2 ux = dFdx(vb), uy = dFdy(vb);
  vec3 face = normalize(cross(px, py)); if (dot(face, eye - vw) < 0.0) face = -face;
  float way = sign(ux.x * uy.y - ux.y * uy.x);
  vec3 t = normalize(px * uy.y - py * ux.y) * way;
  vec3 m = clamp(f.xyz, 0.0, 1.0) * 2.0 - 1.0;
  vec3 b = cross(face, t);
  vec3 n = normalize(t * m.x + b * m.y + face * m.z + normalize(vn) * 0.75);
  vec3 v = normalize(eye - vw);
  base *= 0.74 + 0.5 * vseed;
  float brown = smoothstep(1.0, 0.62, vlive + 0.12 * vseed);
  base = mix(base, vec3(0.150, 0.080, 0.040) * (0.6 + 0.8 * vseed), brown);
  float on = lit(vw, 1.6);
  float shade = clamp(f.a, 0.0, 1.0);
  float front = max(dot(n, sun), 0.0);
  // Light through the needles: warmer and yellower than light off them, and strongest looking into the sun.
  float through = pow(max(dot(-v, sun), 0.0), 3.0) * 0.75 + 0.25 * max(dot(-n, sun), 0.0);
  vec3 h = normalize(v + sun);
  float shine = pow(max(dot(n, h), 0.0), 18.0) * 0.028;
  vec3 light = base * (sunlight * on * front * 0.318 + ambient(n, vo) * (0.35 + 0.65 * shade));
  light += base * vec3(1.35, 1.12, 0.45) * sunlight * on * through * 0.30 * shade;
  light += shine * sunlight * on;
  // Far off, a card stands for more shoots than it shows, so it covers more.
  float full = mix(1.2, 1.5, smoothstep(14.0, 55.0, distance(eye, vw)));
  colour = vec4(tame(light), a >= 0.985 ? 1.0 : a * full + (sieve(gl_FragCoord.xy, vseed * 64.0) - 0.5) * 0.3);
}`;
/* What the sun's camera draws: only depth, with the gaps between needles left open. */
const CAST_SOLID = `precision highp float; layout(location = 0) out vec4 colour; void main() { colour = vec4(1.0); }`;
const CAST_LEAF = `precision highp float; in vec2 vb; in float vseed, vlive; layout(location = 0) out vec4 colour; uniform sampler2D needles;
${COVER}
/* Three cards cross at every shoot and stand for the same needles, so each blocks a third of what it shows. */
void main() { if (vseed > vlive * 2.0 + 0.01 || texture(needles, vb).a * 0.36 < 0.02 + sieve(gl_FragCoord.xy, vseed * 64.0)) discard; colour = vec4(1.0); }`;

/* What is left of a cut tree. Its rings are as many as its years, wide while it had room and tight later. */
const STUMP_V = `${TREE}
in vec3 position; out vec3 vw; out vec2 vp; out float vtop; flat out vec3 vt;
uniform highp sampler2D stumps;
void main() {
  vec4 a = row(0), b = row(1), q = texelFetch(stumps, ivec2(int(tree), 0), 0);
  float r = q.x * (1.0 + (1.0 - position.y) * 0.22 * (1.0 + 0.5 * sin(atan(position.z, position.x) * 5.0 + b.w * 40.0)));
  vec3 p = vec3(position.x * r, position.y * 0.16 - 0.02, position.z * r);
  vw = a.xyz + p; vp = position.xz; vtop = step(0.999, position.y); vt = vec3(q.x, q.y, b.w);
  gl_Position = q.x <= 0.0 ? AWAY : projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const STUMP_F = `precision highp float;
in vec3 vw; in vec2 vp; in float vtop; flat in vec3 vt; layout(location = 0) out vec4 colour;
${LIGHT}
void main() {
  float r = length(vp), a = atan(vp.y, vp.x), age = vt.y;
  float wobble = 1.0 + 0.03 * sin(a * 3.0 + vt.z * 30.0) + 0.012 * sin(a * 7.0 + vt.z * 70.0);
  float ring = pow(clamp(r * wobble / 0.93, 0.0, 1.0), 1.45) * age, part = fract(ring);
  // Pale wood grown in spring runs into a dark line laid down by the end of summer.
  float line = smoothstep(0.35, 0.95, part) * (1.0 - smoothstep(0.96, 1.0, part));
  float width = fwidth(ring); line = mix(line, 0.33, smoothstep(0.35, 1.0, width));
  vec3 wood = mix(vec3(0.62, 0.44, 0.235), vec3(0.36, 0.185, 0.075), line * 0.75);
  wood = mix(vec3(0.42, 0.235, 0.115), wood, smoothstep(0.16, 0.24, r));
  vec3 bark = vec3(0.105, 0.066, 0.045);
  bool cut = vtop > 0.99 && r * wobble < 0.93;
  vec3 n = vtop > 0.99 ? vec3(0.0, 1.0, 0.0) : normalize(vec3(vp.x, 0.25, vp.y));
  float on = lit(vw, 0.4);
  colour = vec4(tame((cut ? wood : bark) * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, 0.8))), 1.0);
}`;

export interface Level {
  /** How many different shapes, how closely they are drawn, how round the trunk is, and which trees. */
  shapes: number;
  grade: Grade;
  sides: number;
  rings: number;
  trees: number[];
  /** Saplings, which have a shape of their own. */
  young?: boolean;
}

export class Forest {
  readonly cells: Float32Array;
  readonly swayCells: Float32Array;
  readonly twigCells = new Float32Array(64 * 4);
  /** Radius of each tree's stump and the rings in it, or 0 while there is none. */
  readonly stumpCells: Float32Array;
  readonly state: DataTexture;
  readonly sway: DataTexture;
  readonly twig: DataTexture;
  readonly stumps: DataTexture;
  readonly casters = new Scene();
  readonly info = { triangles: 0, shoots: 0, branches: 0 };
  private readonly gone: { dispose(): void }[] = [];

  /** Builds a forest a step at a time, for `pace`: the needles a column at a time, then the bark, then each shape. */
  static *grow(renderer: WebGLRenderer, studio: Studio, scene: Scene, count: number, levels: Level[], detail: { needles: number; bark: number }) {
    const needles = yield* bakingNeedles(renderer, detail.needles);
    const bark = yield* bakingBark(renderer, detail.bark);
    yield;
    let seed = 1;
    const shapes: Shape[][] = [];
    for (const level of levels) {
      const made: Shape[] = [];
      for (let i = 0; i < level.shapes; i++) {
        made.push(level.young ? sapling(seed++, level.grade ? 5 : 3) : pine(seed++, level.grade));
        yield;
      }
      shapes.push(made);
    }
    return new Forest(studio, scene, count, levels, { needles, bark, shapes });
  }

  private constructor(
    studio: Studio,
    scene: Scene,
    readonly count: number,
    levels: Level[],
    { needles, bark, shapes: made }: { needles: ReturnType<typeof bakeNeedles>; bark: ReturnType<typeof bakeBark>; shapes: Shape[][] },
  ) {
    const float = (data: Float32Array, w: number, h: number) => {
      const t = new DataTexture(data, w, h, RGBAFormat, FloatType);
      t.minFilter = t.magFilter = NearestFilter;
      t.needsUpdate = true;
      return t;
    };
    this.cells = new Float32Array(count * ROWS * 4);
    this.swayCells = new Float32Array(count * 4);
    this.state = float(this.cells, count, ROWS);
    this.sway = float(this.swayCells, count, 1);
    this.twig = float(this.twigCells, 64, 1);
    this.stumpCells = new Float32Array(count * 4);
    this.stumps = float(this.stumpCells, count, 1);
    this.gone.push(this.state, this.sway, this.twig, this.stumps, needles, bark);
    const uniforms = {
      ...studio.uniforms,
      state: { value: this.state },
      sway: { value: this.sway },
      twig: { value: this.twig },
      stumps: { value: this.stumps },
      needles: { value: needles.colour },
      needleFacing: { value: needles.facing },
      barkColour: { value: bark.colour },
      barkFacing: { value: bark.facing },
    };
    const material = (vertexShader: string, fragmentShader: string, leaf = false) => {
      const m = new RawShaderMaterial({ glslVersion: GLSL3, uniforms, vertexShader, fragmentShader, side: leaf ? DoubleSide : FrontSide, blending: NoBlending });
      this.gone.push(m);
      return m;
    };
    const kinds = {
      trunk: [material(TRUNK_V, TRUNK_F), material(TRUNK_V, CAST_SOLID)],
      wood: [material(WOOD_V, WOOD_F), material(WOOD_V, CAST_SOLID)],
      leaf: [material(LEAF_V, LEAF_F, true), material(LEAF_V, CAST_LEAF, true)],
    } as const;
    kinds.leaf[0].alphaToCoverage = true;
    const stump = new CylinderGeometry(1, 1, 1, 14, 1).translate(0, 0.5, 0);
    const add = (source: BufferGeometry, trees: number[], [look, cast]: readonly [RawShaderMaterial, RawShaderMaterial], order: number) => {
      if (!trees.length) return;
      const g = new InstancedBufferGeometry();
      g.index = source.index;
      for (const [name, value] of Object.entries(source.attributes)) g.setAttribute(name, value);
      g.setAttribute("tree", new InstancedBufferAttribute(Float32Array.from(trees), 1));
      g.instanceCount = trees.length;
      this.info.triangles += (g.index!.count / 3) * trees.length;
      for (const [to, m] of [[scene, look], [this.casters, cast]] as const) {
        const mesh = new Mesh(g, m);
        mesh.frustumCulled = false;
        mesh.renderOrder = order;
        to.add(mesh);
      }
      this.gone.push(g);
    };
    add(stump, Array.from({ length: count }, (_, i) => i), [material(STUMP_V, STUMP_F), material(STUMP_V, CAST_SOLID)], 2);
    levels.forEach((level, l) => {
      const shapes = made[l]!;
      add(trunk(level.sides, level.rings), level.trees, kinds.trunk, 1);
      shapes.forEach((shape, i) => {
        const trees = level.trees.filter((_, k) => k % shapes.length === i);
        this.info.shoots += shape.shoots * trees.length;
        this.info.branches += shape.branches * trees.length;
        add(shape.wood, trees, kinds.wood, 2);
        add(shape.leaf, trees, kinds.leaf, 3);
      });
    });
  }
  put(tree: number, row: number, a: number, b: number, c: number, d: number) {
    const o = (row * this.count + tree) * 4;
    this.cells[o] = a;
    this.cells[o + 1] = b;
    this.cells[o + 2] = c;
    this.cells[o + 3] = d;
  }
  dispose() {
    for (const x of this.gone) x.dispose();
  }
}
