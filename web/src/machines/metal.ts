/**
 * How metal, paint, rubber and glass look in the light of a Studio, and the workshop that turns pieces into meshes.
 * Highlights follow Trowbridge and Reitz, and everything shiny mirrors the same sky, trees and ground that light it.
 */
import { DoubleSide, FrontSide, GLSL3, Group, Mesh, NoBlending, NormalBlending, RawShaderMaterial, Scene, Vector2, Vector4, type BufferGeometry, type Object3D } from "three";
import { LIGHT, type Studio } from "../nature/light";
import type { Piece } from "./parts";

const MOVE = `
uniform mat4 modelMatrix, viewMatrix, projectionMatrix;
uniform vec4 bow, press;
/* A leaf spring bends into a shallow bow. A tire goes flat where it meets the road and bulges beside it. */
vec3 shape(vec3 p) { if (bow.y > 0.0) { float s = p.x / bow.y; p.y += bow.x * (1.0 - s * s); } return p; }
vec3 settle(vec3 w) {
  if (press.w > 0.0) {
    float floorAt = press.x + press.y * w.x, deep = press.w;
    // The casing keeps its length, so the flat part ends in a tighter curve and the sidewall is pushed out above it.
    float above = w.y - floorAt, h = max(0.03 - abs(above), 0.0);
    float near = smoothstep(-0.03, 0.08, above) * (1.0 - smoothstep(0.08, 0.27, above));
    w.z += sign(w.z - press.z) * smoothstep(0.05, 0.13, abs(w.z - press.z)) * near * deep * 0.65;
    w.y = max(w.y, floorAt) + h * h * 8.3;
  }
  return w;
}`;
const SOLID_V = `precision highp float;
in vec3 position, normal, tone; in vec4 look;
out vec3 vw, vn, vt, vo; out vec4 vl;
${MOVE}
void main() {
  vec3 w = settle((modelMatrix * vec4(shape(position), 1.0)).xyz);
  vw = w; vo = position; vn = mat3(modelMatrix) * normal; vt = tone * tone; vl = look;
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;

/** For anything that stands in the sun's shadow map and mirrors its surroundings. */
export const SHINE = `
uniform highp sampler2D sharp; uniform vec2 sharpStep; uniform vec4 woods; uniform float past;
float noise3(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  vec4 k = vec4(0.0, 157.0, 113.0, 270.0) + dot(i, vec3(1.0, 157.0, 113.0));
  vec4 a = fract(sin(k) * 43758.5453), b = fract(sin(k + 1.0) * 43758.5453);
  vec4 m = mix(a, b, f.x); vec2 q = mix(m.xz, m.yw, f.y); return mix(q.x, q.y, f.z);
}
/* The share of the sun's disc a point can see, from the depths the sun's own camera saw. sharpStep holds how far apart
   the looks are, across the map and in metres. */
float sunny(vec3 w, vec3 n) {
  vec3 q = (shadeFrom * vec4(w + n * (0.004 + 1.5 * sharpStep.y) + sun * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) return 1.0;
  float turn = hash(gl_FragCoord.xy) * 6.283, sum = 0.0; mat2 r = mat2(cos(turn), sin(turn), -sin(turn), cos(turn));
  const vec2 at[8] = vec2[8](vec2(-0.7, -0.2), vec2(0.6, -0.5), vec2(0.1, 0.8), vec2(-0.3, 0.4), vec2(0.8, 0.4), vec2(-0.2, -0.8), vec2(0.2, 0.1), vec2(-0.9, 0.6));
  for (int i = 0; i < 8; i++) sum += step(q.z - 0.0006, texture(sharp, q.xy + r * at[i] * sharpStep.x).r);
  return sum / 8.0;
}
/* The road and its verges, with whatever shadows lie on them, where a ray from w meets the ground. */
vec3 below(vec3 w, vec3 d, float rough, float foot) {
  float far = min(max(w.y - slope * w.x, 0.02) / max(slope * d.x - d.y, 0.02), 90.0), soft = 0.02 + far * (0.01 + rough * 0.7 + foot);
  vec3 p = w + d * far; float a = abs(p.z + woods.z);
  vec3 tar = vec3(0.080, 0.078, 0.075);
  float yellow = (1.0 - smoothstep(0.05, 0.05 + soft, abs(a - 0.1))) * 0.05 / (0.05 + soft * 0.5);
  float white = (1.0 - smoothstep(0.05, 0.05 + soft, abs(a - 3.36))) * 0.05 / (0.05 + soft * 0.5);
  vec3 c = mix(mix(tar, vec3(0.50, 0.29, 0.045), yellow), vec3(0.50, 0.49, 0.46), white);
  vec3 side = mix(vec3(0.21, 0.13, 0.07), vec3(0.105, 0.11, 0.04), smoothstep(4.0, 5.8 + soft, a));
  c = mix(c, side, smoothstep(3.65 - soft, 3.7 + soft, a));
  float on = lit(vec3(p.x, slope * p.x + 0.02, p.z), 0.02);
  return c * (sunlight * mix(0.55, on, exp(-soft * 2.0)) * sun.y * 0.318 + skylight * 0.75);
}
/* A row of stems wide apart, each a little off its place: the share of a stretch of forest edge that they cover. */
float stems(float s, float wide, float side, float soft) {
  float i = floor(s / wide), off = (hash(vec2(mod(i, 64.0) + 0.5, side)) - 0.5) * 0.4;
  return (1.0 - smoothstep(0.12, 0.16 + soft, abs(s - (i + 0.5 + off) * wide))) * 0.15 / (0.15 + 0.5 * soft);
}
/* The forest's edge beside the road, at a point p of it that is h above the ground: stems with shade between them, foliage
   over them, and sky over that. past is how far the road has gone by. */
vec3 edge(vec3 p, float h, float side, float soft, vec3 high) {
  float s = p.x + past, calm = exp(-soft * 1.2);
  float rag = mix(0.5, noise3(vec3(s * 0.9, h * 0.8, side * 9.0)), calm), slow = mix(0.5, noise3(vec3(s * 0.31, h * 0.2, side * 5.0)), calm);
  vec3 face = vec3(0.0, 0.0, -side);
  vec3 light = sunlight * lit(vec3(p.x, p.y, p.z), 0.3) * max(dot(face, sun), 0.0) * 0.318 + skylight * 0.42;
  vec3 c = mix(vec3(0.030, 0.026, 0.018), vec3(0.085, 0.056, 0.036), 1.0 - smoothstep(0.0, 2.2, h)) * skylight;
  c = mix(c, vec3(0.085, 0.060, 0.045) * light * 0.45, stems(s + 1.1, 1.23, side, soft + 0.05) * 0.8);
  c = mix(c, vec3(0.150, 0.100, 0.070) * light, stems(s, 3.7, side, soft));
  c = mix(c, vec3(0.072, 0.095, 0.034) * light * (0.35 + 1.3 * rag), smoothstep(6.5 - soft, 11.0 + soft, h + 5.0 * (slow - 0.5)));
  return mix(c, high, smoothstep(17.0 - soft, 18.5 + soft, h + 4.0 * (rag - 0.5)));
}
/* What a mirror sees: sky over a line of trees over the road. Rough metal sees it blurred. */
vec3 around(vec3 w, vec3 d, float rough) {
  float soft = 0.02 + rough * 0.9, foot = length(fwidth(d));
  float side = atan(d.z, d.x);
  float tops = woods.x * (0.82 + 0.18 * sin(side * 23.0 + 2.0 * sin(side * 61.0))) * smoothstep(0.02, 0.35, abs(sin(side)));
  vec3 high = air(normalize(vec3(d.x, max(d.y, 0.0) + 0.02, d.z)));
  vec3 wood = mix(vec3(0.03, 0.045, 0.02), vec3(0.09, 0.11, 0.045), 0.5 + 0.5 * dot(normalize(vec3(d.x, 0.2, d.z)), sun)) * (skylight + sunlight * 0.05);
  vec3 low = woods.y > 0.0 && d.y < slope * d.x ? below(w, d, rough, foot) : earthlight * mix(1.5, 0.85, clamp(-d.y * 2.0, 0.0, 1.0));
  if (woods.w > 0.0) {
    // The trees stand woods.w from the middle of the road, so a ray that sinks gently meets their stems before the grass.
    float way = d.z < 0.0 ? -1.0 : 1.0, t = min((woods.w - way * (w.z + woods.z)) / max(abs(d.z), 1e-3), 400.0);
    vec3 p = w + d * t; float h = p.y - slope * p.x, blur = 0.02 + t * (0.01 + rough * 0.7 + foot);
    vec3 trees = mix(edge(p, max(h, 0.0), way, blur, high), high, 1.0 - exp(-t * mist));
    return mix(low, trees, smoothstep(-blur, blur, h));
  }
  vec3 c = mix(wood, high, smoothstep(tops - soft * 0.5, tops + soft * 0.5 + 0.02, d.y));
  return mix(low, c, smoothstep(-soft * 0.5 - 0.004, soft * 0.5 + 0.004, d.y));
}
float gloss(vec3 n, vec3 v, vec3 l, float rough) {
  float a = rough * rough; a *= a;
  vec3 h = normalize(v + l); float nh = max(dot(n, h), 0.0), nv = max(dot(n, v), 0.03), nl = max(dot(n, l), 0.0);
  float d = nh * nh * (a - 1.0) + 1.0, k = (rough + 1.0) * (rough + 1.0) / 8.0;
  return min(a / (3.1416 * d * d) * nl / (4.0 * (nv * (1.0 - k) + k) * (nl * (1.0 - k) + k)), 40.0);
}
vec3 bounce(vec3 f0, float rough, float nv) {
  vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022), c1 = vec4(1.0, 0.0425, 1.04, -0.04);
  vec4 r = rough * c0 + c1; float a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  vec2 ab = vec2(-1.04, 1.04) * a + r.zw; return f0 * ab.x + ab.y;
}
vec3 surface(vec3 w, vec3 n, vec3 base, float rough, float metal, float open, float on) {
  vec3 v = normalize(eye - w); float nv = max(dot(n, v), 0.03);
  vec3 f0 = mix(vec3(0.04), base, metal), flat_ = base * (1.0 - metal);
  vec3 r = reflect(-v, n);
  float fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(v, normalize(v + sun)), 0.0), 5.0);
  vec3 c = flat_ * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, open));
  c += sunlight * on * gloss(n, v, sun, max(rough, 0.05)) * mix(vec3(fresnel), f0, metal);
  c += around(w, r, rough) * bounce(f0, rough, nv) * mix(open, 1.0, 0.25);
  return c;
}`;
const HEAD = `precision highp float;
in vec3 vw, vn, vt, vo; in vec4 vl; layout(location = 0) out vec4 colour;
uniform float open, heat; uniform vec3 lamp; uniform vec4 lampAt; uniform float dusty;
${LIGHT}${SHINE}`;
const SOLID_F = `${HEAD}
#ifdef SWEPT
/* A wheel turns this far, in radians, while the shutter is open. */
uniform float sweep;
/* Ten round holes or nuts stand in a ring that far from the axle, each reaching so wide from its middle, the first at that angle.
   The share of the open shutter for which one of them covers this point. */
float passing(vec2 p, float ring, float wide, float first) {
  float r = length(p), c = (r * r + ring * ring - wide * wide) / (2.0 * r * ring);
  if (c >= 1.0) return 0.0;
  const float each = 0.6283185;
  float covers = 2.0 * acos(max(c, -1.0)), turn = max(sweep, length(fwidth(p)) / r);
  vec2 ends = atan(p.x, p.y) - first + 0.5 * covers + vec2(-0.5, 0.5) * turn;
  vec2 past = floor(ends / each) * covers + min(mod(ends, each), covers);
  return (past.y - past.x) / turn;
}
#endif
void main() {
  vec3 n = normalize(vn); if (!gl_FrontFacing) n = -n;
  float rough = vl.x, metal = vl.y, grain = vl.z;
  vec3 base = vt;
#ifdef SWEPT
  // Of what lies in those rings, the disc alone is smooth.
  float hole = grain < 0.002 ? passing(vo.yz, 0.226, 0.027, 0.0) : 0.0, nut = grain < 0.002 ? passing(vo.yz, 0.1675, 0.021, 0.3141593) : 0.0;
  base = mix(base, vec3(0.42), nut); rough = mix(rough, 0.5, nut);
#endif
  if (grain > 0.0) {
    // Sand leaves a cast surface pebbled.
    vec3 p = vo * 420.0; float fade = clamp(1.6 - length(eye - vw) * 0.45, 0.0, 1.0);
    vec3 bump = vec3(noise3(p), noise3(p + 19.0), noise3(p + 47.0)) - 0.5;
    n = normalize(n + bump * grain * 0.34 * fade); base *= 1.0 + (noise3(vo * 37.0) - 0.5) * grain * 0.35;
  }
  // Road dust settles low on the outside, and thickest on what faces up.
  float patch_ = noise3(vo * vec3(2.0, 5.0, 2.0));
#ifdef SWEPT
  // Patches of dust run together round a fast wheel.
  patch_ = mix(patch_, noise3(vec3(vo.x * 2.0, length(vo.yz) * 9.0, 3.0)), smoothstep(0.03, 0.2, sweep));
#endif
  float dirt = open > 0.99 ? dusty * smoothstep(1.5, 0.2, vw.y) * (0.3 + 0.7 * patch_) : 0.0;
  base = mix(base, vec3(0.26, 0.17, 0.10), dirt * 0.55); rough = mix(rough, 0.95, dirt * 0.8); metal *= 1.0 - dirt * 0.8;
  float on = open > 0.0 ? sunny(vw, n) : 0.0;
  vec3 c = surface(vw, n, base, rough, metal, clamp(abs(open), 0.0, 1.0), on);
  // Work lamp for what lies inside the castings.
  if (lampAt.w > 0.0) {
    vec3 to = lampAt.xyz - vw; float far = dot(to, to); vec3 l = to / sqrt(far), v = normalize(eye - vw);
    float nl = max(dot(n, l), 0.0);
    c += lamp * lampAt.w / (0.6 + far) * (base * (1.0 - metal) * nl * 0.318 + gloss(n, v, l, max(rough, 0.16)) * mix(vec3(0.05), base, metal));
  }
  c += vt * vl.w * 6.0 + vec3(1.0, 0.16, 0.02) * heat;
#ifdef SWEPT
  c *= 1.0 - 0.95 * hole;
#endif
  colour = vec4(tame(c), 1.0);
}`;
/* Bodywork seen through: its edges and its shine stay, its faces go. */
const GHOST_F = `${HEAD}
uniform float ghost;
void main() {
  vec3 n = normalize(vn), v = normalize(eye - vw); if (!gl_FrontFacing) n = -n;
  float rim = pow(1.0 - abs(dot(n, v)), 2.2);
  vec3 c = surface(vw, n, vt, max(vl.x, 0.12), vl.y, 1.0, 1.0);
  float a = mix(1.0, 0.02 + 0.36 * rim, ghost);
  colour = vec4(tame(c + vt * vl.w * 6.0 * (1.0 - ghost)), a);
}`;
const GLASS_F = `${HEAD}
uniform float ghost;
void main() {
  vec3 n = normalize(vn), v = normalize(eye - vw); if (!gl_FrontFacing) n = -n;
  float f = 0.05 + 0.95 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
  vec3 c = around(vw, reflect(-v, n), 0.02) * f + sunlight * gloss(n, v, sun, 0.06) * f * sunny(vw, n);
  float a = clamp(0.5 + f, 0.0, 1.0);
  colour = vec4(tame(c / a + vec3(0.004, 0.007, 0.006)), a * mix(1.0, 0.12, ghost));
}`;
const CAST_V = `precision highp float; in vec3 position; ${MOVE} void main() { gl_Position = projectionMatrix * viewMatrix * vec4(settle((modelMatrix * vec4(shape(position), 1.0)).xyz), 1.0); }`;
const CAST_F = `precision highp float; layout(location = 0) out vec4 colour; void main() { colour = vec4(1.0); }`;

/** `swept` is solid metal that blurs as a wheel does, for shapes that are the same all the way round. */
export type Coat = "solid" | "ghost" | "glass" | "swept";
export interface Made {
  mesh: Mesh<BufferGeometry, RawShaderMaterial>;
  uniforms: { bow: { value: Vector4 }; press: { value: Vector4 }; heat: { value: number }; open: { value: number }; sweep: { value: number } };
}

/** Turns pieces into meshes that share one light, and gives each a twin for the sun to see. */
export class Workshop {
  readonly casters = new Scene();
  readonly shared: Record<string, { value: unknown }>;
  /** How far the bodywork has faded, 0 to 1. */
  readonly ghost = { value: 0 };
  readonly info = { triangles: 0, meshes: 0 };
  private readonly gone = new Set<{ dispose(): void }>();
  private readonly twins: { from: Mesh; to: Mesh; body: boolean }[] = [];
  private readonly shadow = new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: CAST_V, fragmentShader: CAST_F, blending: NoBlending });

  /** `woods` is how high the trees stand in a mirror, as a slope. `road` is how far to the left the middle of the road lies, and
   *  `clear` how far from there the forest begins. */
  constructor(studio: Studio, woods: number, road?: number, clear = 0) {
    this.shared = {
      ...studio.uniforms,
      sharp: { value: studio.depths },
      sharpStep: { value: new Vector2(1, 1) },
      woods: { value: new Vector4(woods, road === undefined ? 0 : 1, road ?? 0, clear) },
      past: { value: 0 },
      ghost: this.ghost,
      dusty: { value: 0 },
      lamp: { value: [9, 8.4, 7.4] },
      lampAt: { value: new Vector4(0, 0, 0, 0) },
    };
    this.gone.add(this.shadow);
  }
  /** `open` is how much of the sky the piece sees; below zero, the sun cannot reach it. */
  add(parent: Object3D, from: Piece | BufferGeometry, o: { coat?: Coat; open?: number; casts?: boolean; order?: number } = {}): Made {
    const g = "build" in from ? from.build() : from;
    const coat = o.coat ?? "solid";
    const own = { bow: { value: new Vector4(0, 0, 0, 0) }, press: { value: new Vector4(0, 0, 0, 0) }, heat: { value: 0 }, open: { value: o.open ?? 1 }, sweep: { value: 0 } };
    const clear = coat === "ghost" || coat === "glass";
    const material = new RawShaderMaterial({
      glslVersion: GLSL3,
      defines: coat === "swept" ? { SWEPT: 1 } : {},
      vertexShader: SOLID_V,
      fragmentShader: coat === "ghost" ? GHOST_F : coat === "glass" ? GLASS_F : SOLID_F,
      uniforms: { ...this.shared, ...own },
      side: coat === "glass" ? DoubleSide : FrontSide,
      transparent: clear,
      blending: clear ? NormalBlending : NoBlending,
      depthWrite: !clear,
    });
    const mesh = new Mesh(g, material);
    mesh.renderOrder = o.order ?? (clear ? 20 : 0);
    parent.add(mesh);
    this.gone.add(g).add(material);
    this.info.triangles += g.getAttribute("position").count / 3;
    this.info.meshes++;
    if (o.casts !== false && coat !== "glass") {
      const twin = new Mesh(g, this.shadow.clone());
      twin.material.uniforms = own;
      this.twin(mesh, twin, clear);
    }
    return { mesh, uniforms: own };
  }
  /** Lets a mesh with a material of its own throw a shadow too. `vertexShader` is for one that places its own corners. */
  also(mesh: Mesh, vertexShader = CAST_V) {
    const material = vertexShader === CAST_V ? this.shadow.clone() : new RawShaderMaterial({ glslVersion: GLSL3, vertexShader, fragmentShader: CAST_F, blending: NoBlending });
    material.uniforms = { bow: { value: new Vector4(0, 0, 0, 0) }, press: { value: new Vector4(0, 0, 0, 0) } };
    this.twin(mesh, new Mesh(mesh.geometry, material), false);
  }
  private twin(from: Mesh, to: Mesh<BufferGeometry, RawShaderMaterial>, body: boolean) {
    to.matrixAutoUpdate = to.matrixWorldAutoUpdate = false;
    to.matrixWorld = from.matrixWorld;
    to.frustumCulled = false;
    this.casters.add(to);
    this.gone.add(to.material);
    this.twins.push({ from, to, body });
  }
  /** Takes a mesh out again. */
  drop(mesh: Mesh) {
    const i = this.twins.findIndex((t) => t.from === mesh);
    if (i >= 0) this.casters.remove(this.twins.splice(i, 1)[0]!.to);
    mesh.removeFromParent();
    mesh.geometry.dispose();
    this.gone.delete(mesh.geometry);
  }
  /** Bodywork stops throwing a shadow once it is mostly see-through, and writes depth only while it is solid. */
  fade(share: number) {
    this.ghost.value = share;
    for (const { from, to, body } of this.twins) {
      let on = true;
      for (let o: Object3D | null = from; o; o = o.parent) on &&= o.visible;
      to.visible = on && !(body && share > 0.5);
      if (body) (from.material as RawShaderMaterial).depthWrite = share < 0.02;
    }
  }
  group(parent: Object3D, x = 0, y = 0, z = 0) {
    const g = new Group();
    g.position.set(x, y, z);
    parent.add(g);
    return g;
  }
  dispose() {
    for (const x of this.gone) x.dispose();
  }
}
