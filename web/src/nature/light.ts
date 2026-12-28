/**
 * Light and air for the outdoor scenes: one sun with a shadow map, a sky that lights the shade, mist that the sun has to
 * shine through, and the last step that turns light into colours for a screen. The shafts of light between the trees
 * are the shadow map itself, added up along each line of sight. Nothing is painted on.
 */
import {
  BackSide,
  BoxGeometry,
  DepthTexture,
  FloatType,
  GLSL3,
  HalfFloatType,
  LinearFilter,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  NearestFilter,
  NoBlending,
  OrthographicCamera,
  PerspectiveCamera,
  PlaneGeometry,
  PMREMGenerator,
  RawShaderMaterial,
  RedFormat,
  RGBAFormat,
  Scene,
  Vector2,
  Vector3,
  WebGLRenderTarget,
  type BatchedMesh,
  type BufferGeometry,
  type Camera,
  type InstancedMesh,
  type Material,
  type Object3D,
  type Texture,
  type WebGLRenderer,
} from "three";
import { breathe } from "../figures/lib";

/** Heights above the ground, in metres, at which the sun is measured under tall trees. */
const TALL = [0.05, 2.4, 5, 8, 11.5, 15.5, 20, 25];

/** What every lit shader can use. */
export const LIGHT = `
uniform vec3 sun, sunlight, skylight, earthlight, eye;
uniform mat4 shadeFrom;
uniform sampler2D shadeLow, shadeHigh;
uniform float hilly, slope, slopeZ, groundBase, mist, mistHigh, canopy, HIGH[8];
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
/* The lie of the land. */
float ground(vec2 p) { return groundBase + slope * p.x + slopeZ * p.y + hilly * (0.32 * sin(p.x * 0.07 + 1.1) + 0.28 * sin(p.y * 0.09 + p.x * 0.03)); }
/* How much of the sun gets to a point: 0 in shadow, 1 in the open. Two textures hold the share of sunlight that gets
   down to eight heights above the ground, blurred by as much as the sun's own width blurs a shadow. Something solid asks
   a little higher up, so that it does not stand in its own shadow. */
float lit(vec3 w, float over) {
  vec3 q = (shadeFrom * vec4(w, 1.0)).xyz * 0.5 + 0.5;
  float h = w.y - ground(w.xz) + over;
  // Outside the map, only the tops of a stand as tall as canopy are in the sun.
  if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) return canopy > 0.0 && h > 0.6 ? mix(0.12, 1.0, smoothstep(0.35, 0.9, h / canopy)) : 1.0;
  vec4 a = texture(shadeLow, q.xy), b = texture(shadeHigh, q.xy);
  float v[9] = float[9](a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w, 1.0);
  for (int i = 0; i < 7; i++) if (h < HIGH[i + 1]) return mix(v[i], v[i + 1], clamp((h - HIGH[i]) / (HIGH[i + 1] - HIGH[i]), 0.0, 1.0));
  return mix(v[7], 1.0, clamp((h - HIGH[7]) / 6.0, 0.0, 1.0));
}
/* Squeezes light into 0..1 while the edges of needles are averaged with the bright sky behind. finish() undoes it. */
vec3 tame(vec3 c) { return c / (1.0 + max(c.r, max(c.g, c.b))); }
/* Light from the sky and off the ground, for a surface facing n that sees a share of it. */
vec3 ambient(vec3 n, float open) { return mix(earthlight, skylight, n.y * 0.5 + 0.5) * open; }
vec3 air(vec3 dir) {
  float up = max(dir.y, 0.0), toward = max(dot(dir, sun), 0.0);
  vec3 c = mix(skylight * 1.9, skylight * vec3(0.62, 0.82, 1.18), 1.0 - exp(-up * 3.2));
  c += sunlight * (0.045 * pow(toward, 4.0) + 0.12 * pow(toward, 24.0) + 0.5 * pow(toward, 900.0));
  return c;
}`;

const FULL = `precision highp float; in vec3 position; out vec2 at; void main() { at = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }`;
/* Marches from the eye to whatever is behind the pixel, adding the light the mist sends back where the sun reaches it. */
const MARCH = `precision highp float;
in vec2 at; out vec4 colour;
uniform highp sampler2D depth; uniform mat4 unview; uniform vec2 pixels; uniform int steps;
${LIGHT}
void main() {
  float z = texture(depth, at).r;
  vec4 far = unview * vec4(at * 2.0 - 1.0, z * 2.0 - 1.0, 1.0);
  vec3 to = far.xyz / far.w - eye; float reach = min(length(to), 150.0); to = normalize(to);
  float toward = dot(to, sun);
  // Mist sends most light onward, so shafts are bright looking toward the sun (Henyey and Greenstein, 1941).
  float g = 0.72, lobe = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * toward, 1.5) * 0.0796;
  float start = fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584))));
  float pass = 1.0; vec3 sum = vec3(0.0); float before = 0.0;
  for (int i = 0; i < steps; i++) {
    float s = (float(i) + start) / float(steps), t = reach * s * s, dt = t - before; before = t;
    vec3 w = eye + to * t;
    float thick = mist * exp(-max(w.y - (groundBase + slope * w.x + slopeZ * w.z), 0.0) / mistHigh);
    float on = lit(w, 0.0);
    float took = 1.0 - exp(-thick * dt);
    // Under the crowns most of the sky is hidden from the mist too.
    sum += pass * took * (sunlight * on * lobe * 2.2 + skylight * mix(0.16, 0.55, on));
    pass *= 1.0 - took;
  }
  colour = vec4(sum, pass);
}`;
/* Turns the sun's depth map into the share of light that gets down to each height. */
const SOFTEN = `precision highp float;
in vec2 at; layout(location = 0) out vec4 low; layout(location = 1) out vec4 high;
uniform highp sampler2D sharp; uniform mat4 shadeBack; uniform vec2 gap;
${LIGHT}
void main() {
  low = high = vec4(0.0);
  for (int y = 0; y < 4; y++) for (int x = 0; x < 4; x++) {
    vec2 p = at + (vec2(x, y) - 1.5) * gap;
    vec4 w = shadeBack * vec4(vec3(p, texture(sharp, p).r) * 2.0 - 1.0, 1.0);
    float h = w.y - ground(w.xz);
    low += step(h, vec4(HIGH[0], HIGH[1], HIGH[2], HIGH[3])); high += step(h, vec4(HIGH[4], HIGH[5], HIGH[6], HIGH[7]));
  }
  low /= 16.0; high /= 16.0;
}`;
const FINISH = `precision highp float;
in vec2 at; out vec4 colour;
uniform sampler2D scene; uniform highp sampler2D depth; uniform sampler2D fog;
uniform vec2 small, texel; uniform float exposure, near, far, focal;
float ign(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float line(float z) { return near * far / (far - z * (far - near)); }
vec3 untame(vec3 c) { return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.002); }
/* One-sided minimum-magnitude depth slope (keeps slopes flat without crossing silhouettes). */
float slope1(vec2 uv, vec2 stepUv, float z) {
  float da = z - line(texture(depth, clamp(uv - stepUv, vec2(0.0), vec2(1.0))).r);
  float db = line(texture(depth, clamp(uv + stepUv, vec2(0.0), vec2(1.0))).r) - z;
  return abs(da) < abs(db) ? da : db;
}
/* Horizon-aware screen-space contact AO and bounded local color bounce (franken_threed forward-studio). */
vec4 contact(vec2 uv, float rawZ, float z) {
  if (rawZ >= 0.99985 || z > far * 0.90) return vec4(0.0, 0.0, 0.0, 1.0);
  float dzx = slope1(uv, vec2(texel.x, 0.0), z);
  float dzy = slope1(uv, vec2(0.0, texel.y), z);
  float pxWorld = 2.0 * z * texel.y / max(focal, 0.25);
  float radPx = clamp(0.58 / max(pxWorld, 1e-4), 3.5, 20.0);
  float maxRange = clamp(0.075 * z, 0.42, 2.0);
  float a0 = 6.2831853 * ign(gl_FragCoord.xy);
  float aoSum = 0.0; vec3 bounce = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    float a = a0 + float(i) * 0.7853982;
    float r = radPx * ((i & 1) == 0 ? 0.44 : 1.0);
    vec2 off = vec2(cos(a), sin(a)) * r;
    vec2 q = clamp(uv + off * texel, vec2(0.0), vec2(1.0));
    float zq = line(texture(depth, q).r);
    float rise = (z + dzx * off.x + dzy * off.y) - zq;
    if (rise <= 0.0) continue;
    float distW = max(r * pxWorld, 0.02);
    float hSin = rise / sqrt(rise * rise + distW * distW);
    float inRange = smoothstep(0.014 + 0.002 * z, 0.055 + 0.006 * z, rise) *
      (1.0 - smoothstep(maxRange * 0.42, maxRange, rise));
    float occ = smoothstep(0.20, 0.85, hSin) * inRange;
    aoSum += occ;
    if (occ > 0.01) {
      vec3 d = untame(texture(scene, q).rgb);
      float peak = max(d.r, max(d.g, d.b));
      bounce += d / (1.0 + peak) * occ;
    }
  }
  float ao = 1.0 - clamp(aoSum * 0.125, 0.0, 1.0) * 0.38;
  return vec4(bounce * 0.125, ao);
}
/* AgX filmic tone map with medium-high contrast look (Rec.2020 inset/outset, franken_threed). */
vec3 film(vec3 x) {
  const mat3 toRec2020 = mat3(
    vec3(0.6274, 0.0691, 0.0164),
    vec3(0.3293, 0.9195, 0.0880),
    vec3(0.0433, 0.0113, 0.8956));
  const mat3 fromRec2020 = mat3(
    vec3(1.6605, -0.1246, -0.0182),
    vec3(-0.5876, 1.1329, -0.1006),
    vec3(-0.0728, -0.0083, 1.1187));
  const mat3 inset = mat3(
    vec3(0.85662715, 0.13731897, 0.11189821),
    vec3(0.09512124, 0.76124199, 0.07679942),
    vec3(0.04825161, 0.10143904, 0.81130237));
  const mat3 outset = mat3(
    vec3(1.12710058, -0.14132976, -0.14132976),
    vec3(-0.11060664, 1.15782370, -0.11060664),
    vec3(-0.01649394, -0.01649394, 1.25193641));
  vec3 c = inset * (toRec2020 * max(x * 1.38, vec3(0.0)));
  c = clamp((log2(max(c, vec3(1e-10))) + 12.47393) / (4.026069 + 12.47393), 0.0, 1.0);
  vec3 x2 = c * c; vec3 x4 = x2 * x2;
  c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + 0.4298 * x2 + 0.1191 * c - 0.00232;
  c = clamp(outset * c, 0.0, 1.0);
  // Subtle medium-high CDL look in AgX display space (preserves highlights while keeping deep natural greens/blacks).
  vec3 graded = pow(c, vec3(1.08));
  float luma = dot(graded, vec3(0.2126, 0.7152, 0.0722));
  c = clamp(vec3(luma) + (graded - vec3(luma)) * 1.08, 0.0, 1.0);
  c = pow(c, vec3(2.2));
  return clamp(fromRec2020 * c, 0.0, 1.0);
}
/* Jimenez/Vlachos/Gjøl zero-mean triangular IGN dither eliminating 8-bit sky and mist banding. */
vec3 dither(vec3 c, vec2 xy) {
  float n0 = ign(xy), n1 = ign(xy + vec2(1.0, 0.0));
  vec3 tri = vec3(n0 - n1, ign(xy + vec2(0.0, 1.0)) - n0, n1 - ign(xy + vec2(1.0, 1.0))) * (0.5 / 255.0);
  return clamp(c + tri, 0.0, 1.0);
}
void main() {
  float rawZ = texture(depth, at).r;
  float z = line(rawZ);
  // The mist was worked out on fewer pixels. Take it from neighbours at the same distance, so edges stay sharp.
  vec4 mistSum = vec4(0.0); float weight = 0.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 q = at + vec2(x, y) * small;
    float w = 1.0 / (0.02 + abs(line(texture(depth, q).r) - z) / z);
    mistSum += texture(fog, q) * w; weight += w;
  }
  vec4 m = mistSum / weight;
  vec3 c = untame(texture(scene, at).rgb);
  vec4 ct = contact(at, rawZ, z);
  float ao = mix(1.0, ct.a, m.a);
  c = c * ao + ct.rgb * (0.14 * m.a * (1.0 - ct.a));
  c = c * m.a + m.rgb;
  c = film(c * exposure);
  c = mix(12.92 * c, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c));
  colour = vec4(dither(c, gl_FragCoord.xy), 1.0);
}`;

const SKY_V = `precision highp float; in vec3 position; uniform mat4 projectionMatrix, viewMatrix; out vec3 vd;
void main() {
  vd = transpose(mat3(viewMatrix)) * vec3((position.x + projectionMatrix[2][0]) / projectionMatrix[0][0], (position.y + projectionMatrix[2][1]) / projectionMatrix[1][1], -1.0);
  gl_Position = vec4(position.xy, 1.0, 1.0);
}`;
const SKY_F = `precision highp float; in vec3 vd; layout(location = 0) out vec4 colour; ${LIGHT} void main() { colour = vec4(tame(air(normalize(vd))), 1.0); }`;

/** The sun is half a degree across, so the edge of a shadow cast from sixteen metres up is this many metres wide. */
const SUN_BLUR = 0.15;

export interface Day {
  sun: Vector3;
  sunlight: Vector3;
  skylight: Vector3;
  earthlight: Vector3;
  mist: number;
  mistHigh: number;
  exposure: number;
  /** 1 for the rolling floor of the stand, 0 for flat ground. */
  hilly: number;
  /** Eight heights above the ground at which the sun is measured, if not those of a tall stand. */
  heights?: number[];
  /** How tall the trees beyond the sun's map stand, if there are any. */
  canopy?: number;
  /** How wide the blur at a shadow's edge is, in metres. */
  blur?: number;
}

/**
 * Has the graphics driver build the program for each material in `scene` and reads it back, one at a time, with the page
 * getting a turn every 12 ms. three.js finds out whether a program is built by asking the driver, and the answer comes
 * only once everything sent ahead of the question is done: asked about a whole scene at once, or left to the first
 * drawing, it holds up the page for as long as the whole scene takes to build.
 */
export async function compileEach(renderer: WebGLRenderer, scene: Scene, camera: Camera) {
  // A material can need a different program on another kind of object, so one of each kind is built.
  const first = new Map<string, Object3D>();
  scene.traverse((o) => {
    const m = (o as Mesh).material as Material | Material[] | undefined;
    for (const k of !m ? [] : Array.isArray(m) ? m : [m]) {
      const key = `${k.uuid} ${kindOf(o)}`;
      if (!first.has(key)) first.set(key, o);
    }
  });
  await build(renderer, [...first.values()], camera, scene);
}

/**
 * The same for the programs three.js draws its own shadow map with, which `compile` leaves out. Passes over the shadow
 * map that draw nothing show which material it would draw each shape with. They also hand every shape to the graphics
 * card, which the first picture would otherwise do all at once, so each pass takes a few shapes.
 */
export async function compileShadows(renderer: WebGLRenderer, scene: Scene, camera: Camera) {
  const stands = new Map<string, Object3D>();
  let eye = camera;
  const draw = renderer.renderBufferDirect;
  const into = new WebGLRenderTarget(1, 1);
  const look = (shadow: Camera, onto: Scene | null, _shape: unknown, material: Material, object: Object3D) => {
    // Only the shadow map's own drawing comes without a scene.
    if (onto !== null) return;
    eye = shadow;
    const m = material as Material & { map?: { uuid: string } | null; alphaMap?: { uuid: string } | null };
    const key = `${m.uuid} ${m.side} ${m.map?.uuid} ${m.alphaMap?.uuid} ${m.alphaTest} ${kindOf(object)}`;
    // three.js sets one material up afresh for each shape, so a copy keeps how it was for this one.
    if (!stands.has(key)) stands.set(key, Object.create(object, { children: { value: [] }, material: { value: m.clone() } }));
  };
  const all: Mesh[] = [];
  scene.traverseVisible((o) => {
    if ((o as Mesh).isMesh) all.push(o as Mesh);
  });
  // Shapes are hidden only while a pass is drawn, so a picture drawn in between misses none.
  const pass = (some: Set<Mesh>) => {
    const was = renderer.getRenderTarget();
    for (const o of all) o.visible = some.has(o);
    renderer.renderBufferDirect = look;
    try {
      renderer.shadowMap.needsUpdate = true;
      renderer.setRenderTarget(into);
      renderer.render(scene, camera);
    } finally {
      renderer.renderBufferDirect = draw;
      renderer.setRenderTarget(was);
      renderer.shadowMap.needsUpdate = true;
      for (const o of all) o.visible = true;
    }
  };
  let [batch, size] = [new Set<Mesh>(), 0];
  for (const o of all) {
    batch.add(o);
    size += o.geometry.getAttribute("position")?.count ?? 0;
    if (size < 150_000) continue;
    pass(batch);
    [batch, size] = [new Set(), 0];
    await breathe();
  }
  pass(batch);
  await build(renderer, [...stands.values()], eye, scene, into);
  into.dispose();
}

/** What else about an object picks the program for its material. three.js calls an instanced or batched mesh a "Mesh"
 *  too, and what the shape carries counts as well. */
function kindOf(o: Object3D) {
  const { isInstancedMesh, instanceColor, isBatchedMesh, morphTargetInfluences, geometry } = o as InstancedMesh & BatchedMesh;
  const shape = !geometry ? "" : Object.entries(geometry.attributes).map(([name, a]) => name + a.itemSize).sort().join();
  return `${o.type} ${!!isInstancedMesh} ${!!instanceColor} ${!!isBatchedMesh} ${!!morphTargetInfluences?.length} ${shape} ${o.receiveShadow}`;
}

/** Builds the programs of each object in turn, lit as in `world`. For a shadow map they are drawn into a target, `into`,
 *  and with no mist, as three.js draws it. */
async function build(renderer: WebGLRenderer, objects: Object3D[], camera: Camera, world: Scene, into?: WebGLRenderTarget) {
  // Where the driver can say whether a program is built without waiting for it, the page goes on until it is. Elsewhere
  // reading it back waits for that one program, and `compileAsync` would only add a pause of its own to each.
  const parallel = renderer.extensions.has("KHR_parallel_shader_compile");
  let start = performance.now();
  const rest = async () => {
    if (performance.now() - start < 12) return;
    await breathe();
    start = performance.now();
  };
  for (const o of objects) {
    const [was, fog] = [renderer.getRenderTarget(), world.fog];
    if (into) {
      world.fog = null;
      renderer.setRenderTarget(into);
    }
    const made = renderer.compile(o, camera, world);
    if (into) {
      world.fog = fog;
      renderer.setRenderTarget(was);
    }
    for (const m of made) {
      const p = (renderer.properties.get(m) as { currentProgram?: { isReady(): boolean; getUniforms(): unknown } }).currentProgram;
      while (parallel && p && !p.isReady()) {
        await new Promise((res) => setTimeout(res, 5));
        start = performance.now();
      }
      p?.getUniforms();
    }
    await rest();
  }
  // A material drawn on two kinds of object has a program for each, and only the last is the material's own.
  for (const p of renderer.info.programs ?? []) {
    p.getUniforms();
    await rest();
  }
}
/** What `PMREMGenerator` keeps for `fromScene`, under its own names. */
export interface Generator {
  _setSize(size: number): void;
  _allocateTargets(): WebGLRenderTarget;
  _blurMaterial: Material | null;
  _lodPlanes: BufferGeometry[];
}

/**
 * `PMREMGenerator.fromScene`, for reflections of `room`, with the programs it draws with built first while the page goes
 * on. Left to the call, building them took 27 to 107 ms of its task at phone size with the processor slowed four times;
 * the drawing itself takes 60 to 80.
 */
export async function reflections(renderer: WebGLRenderer, room: Scene, sigma: number): Promise<Texture> {
  const pmrem = new PMREMGenerator(renderer);
  const own = pmrem as unknown as Partial<Generator>;
  // The call draws the room, and a box of the clear colour behind it, into the faces of a cube, then blurs them. The
  // blur's material comes with the targets made here, and the call keeps it. The call's box gets a new material each
  // time, with the same program as this one.
  const box = new Mesh(new BoxGeometry(), new MeshBasicMaterial({ side: BackSide, depthWrite: false, depthTest: false }));
  if (own._setSize && own._allocateTargets) {
    own._setSize(256);
    own._allocateTargets().dispose();
    const [eye, into] = [new PerspectiveCamera(90, 1, 0.1, 100), new WebGLRenderTarget(1, 1)];
    const more = new Scene().add(box);
    if (own._blurMaterial && own._lodPlanes?.[0]) more.add(new Mesh(own._lodPlanes[0], own._blurMaterial));
    await build(renderer, [room], eye, room, into);
    await build(renderer, [more], eye, more, into);
    into.dispose();
  }
  const texture = pmrem.fromScene(room, sigma).texture;
  pmrem.dispose();
  box.geometry.dispose();
  box.material.dispose();
  return texture;
}

/** The same for materials not yet in any scene. Only for those whose program does not depend on what they are drawn
 *  into or with, such as `RawShaderMaterial`. */
export async function prepare(renderer: WebGLRenderer, camera: Camera, materials: RawShaderMaterial[]) {
  const all = new Scene();
  const shape = new PlaneGeometry();
  for (const m of materials) all.add(new Mesh(shape, m));
  await compileEach(renderer, all, camera);
  shape.dispose();
}

export class Studio {
  /** Shared by every material in the scene. */
  readonly uniforms: Record<string, { value: unknown }>;
  readonly sunCamera = new OrthographicCamera();
  private readonly shade: WebGLRenderTarget;
  private readonly soft: WebGLRenderTarget;
  private readonly soften: RawShaderMaterial;
  private main!: WebGLRenderTarget;
  private fog!: WebGLRenderTarget;
  private readonly screen = new Mesh(new PlaneGeometry(2, 2));
  private readonly pane = new Scene();
  private readonly flat = new OrthographicCamera();
  private readonly march: RawShaderMaterial;
  private readonly finish: RawShaderMaterial;

  constructor(
    private readonly renderer: WebGLRenderer,
    private readonly day: Day,
    private readonly quality: { shade: number; steps: number; share: number },
  ) {
    // Only its depth is read. Its colour, which the casters draw as they go, was four bytes a pixel: 16 MB of graphics
    // memory at 2048 px, in each scene.
    this.shade = new WebGLRenderTarget(quality.shade, quality.shade, { format: RedFormat, minFilter: NearestFilter, magFilter: NearestFilter });
    this.shade.depthTexture = new DepthTexture(quality.shade, quality.shade, FloatType);
    this.soft = new WebGLRenderTarget(1024, 1024, { count: 2, minFilter: LinearFilter, magFilter: LinearFilter, depthBuffer: false });
    this.uniforms = {
      sun: { value: day.sun.clone().normalize() },
      sunlight: { value: day.sunlight },
      skylight: { value: day.skylight },
      earthlight: { value: day.earthlight },
      eye: { value: new Vector3() },
      shadeFrom: { value: new Matrix4() },
      shadeLow: { value: this.soft.textures[0] },
      shadeHigh: { value: this.soft.textures[1] },
      hilly: { value: day.hilly },
      slope: { value: 0 },
      slopeZ: { value: 0 },
      groundBase: { value: 0 },
      canopy: { value: day.canopy ?? 0 },
      HIGH: { value: day.heights ?? TALL },
      mist: { value: day.mist },
      mistHigh: { value: day.mistHigh },
    };
    const pass = (fragmentShader: string, uniforms: Record<string, { value: unknown }>) =>
      new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: FULL, fragmentShader, uniforms, blending: NoBlending, depthTest: false, depthWrite: false });
    this.soften = pass(SOFTEN, { ...this.uniforms, shadeLow: { value: null }, shadeHigh: { value: null }, sharp: { value: this.shade.depthTexture }, shadeBack: { value: new Matrix4() }, gap: { value: new Vector2() } });
    this.march = pass(MARCH, { ...this.uniforms, depth: { value: null }, unview: { value: new Matrix4() }, steps: { value: quality.steps } });
    this.finish = pass(FINISH, { scene: { value: null }, depth: { value: null }, fog: { value: null }, small: { value: new Vector2() }, texel: { value: new Vector2(1 / 8, 1 / 8) }, exposure: { value: day.exposure }, near: { value: 0.1 }, far: { value: 100 }, focal: { value: 1.5 } });
    this.screen.frustumCulled = false;
    this.pane.add(this.screen);
  }

  /** The nearest thing to the sun along each of its rays. */
  get depths() {
    return this.shade.depthTexture!;
  }
  /** The sky behind everything, in the light of the day. */
  sky() {
    const m = new RawShaderMaterial({ glslVersion: GLSL3, uniforms: this.uniforms, vertexShader: SKY_V, fragmentShader: SKY_F, blending: NoBlending, depthWrite: false });
    const mesh = new Mesh(this.screen.geometry, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = -1;
    return mesh;
  }

  /** `w` and `h` are in real pixels. */
  resize(w: number, h: number) {
    this.main?.dispose();
    this.fog?.dispose();
    this.main = new WebGLRenderTarget(w, h, { samples: 4, type: HalfFloatType, format: RGBAFormat, minFilter: LinearFilter, magFilter: LinearFilter });
    this.main.depthTexture = new DepthTexture(w, h);
    const s = this.quality.share;
    this.fog = new WebGLRenderTarget(Math.max(1, Math.round(w * s)), Math.max(1, Math.round(h * s)), { type: HalfFloatType, minFilter: LinearFilter, magFilter: LinearFilter, depthBuffer: false });
    (this.finish.uniforms.small!.value as Vector2).set(1 / this.fog.width, 1 / this.fog.height);
    (this.finish.uniforms.texel!.value as Vector2).set(1 / Math.max(1, w), 1 / Math.max(1, h));
  }

  /** Sets how thick the mist is and how long the picture is exposed. */
  expose(exposure: number, mist: number) {
    this.finish.uniforms.exposure!.value = exposure;
    this.uniforms.mist!.value = mist;
  }

  /** Points the sun's camera at a box around `middle`. */
  aim(middle: Vector3, half: number, deep: number) {
    const sun = this.uniforms.sun!.value as Vector3;
    const c = this.sunCamera;
    Object.assign(c, { left: -half, right: half, top: half, bottom: -half, near: 0, far: deep * 2 });
    c.position.copy(middle).addScaledVector(sun, deep);
    c.lookAt(middle);
    c.updateProjectionMatrix();
    c.updateMatrixWorld();
    (this.uniforms.shadeFrom!.value as Matrix4).multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse);
    (this.soften.uniforms.shadeBack!.value as Matrix4).copy(this.uniforms.shadeFrom!.value as Matrix4).invert();
    (this.soften.uniforms.gap!.value as Vector2).setScalar((this.day.blur ?? SUN_BLUR) / 4 / (half * 2));
  }

  /** Has the graphics driver build every shader in the background, so that the first picture does not hold up the page. */
  async warm(scene: Scene, camera: PerspectiveCamera, ...casters: Scene[]) {
    const passes = [this.soften, this.march, this.finish].map((m) => {
      const s = new Scene();
      s.add(new Mesh(this.screen.geometry, m));
      return s;
    });
    for (const [s, eye] of [[scene, camera], ...[...casters, ...passes].map((c) => [c, this.sunCamera])] as [Scene, Camera][]) await compileEach(this.renderer, s, eye);
    if (!this.main) this.resize(8, 8);
    // The first drawing also hands every shape to the graphics card, so it goes a few shapes at a time.
    for (const [from, eye, target] of [[scene, camera, this.main], ...casters.map((c) => [c, this.sunCamera, this.shade])] as [Scene, Camera, WebGLRenderTarget][]) {
      const all: { o: Mesh; culled: boolean }[] = [];
      from.traverseVisible((o) => {
        if ((o as Mesh).isMesh) all.push({ o: o as Mesh, culled: o.frustumCulled });
      });
      for (const { o } of all) o.visible = o.frustumCulled = false;
      const draw = async (some: typeof all) => {
        for (const { o } of some) o.visible = true;
        this.renderer.setRenderTarget(target);
        this.renderer.render(from, eye);
        for (const { o } of some) o.visible = false;
        await breathe();
      };
      let [batch, size] = [[] as typeof all, 0];
      for (const one of all) {
        batch.push(one);
        size += one.o.geometry.getAttribute("position").count;
        if (size < 150_000) continue;
        await draw(batch);
        [batch, size] = [[], 0];
      }
      await draw(batch);
      for (const { o, culled } of all) [o.visible, o.frustumCulled] = [true, culled];
    }
    this.renderer.setRenderTarget(null);
  }
  /** Draws what the sun can see. Call it when something that throws a shadow has moved. */
  cast(...casters: Scene[]) {
    this.renderer.setRenderTarget(this.shade);
    this.renderer.clear();
    for (const c of casters) this.renderer.render(c, this.sunCamera);
    this.screen.material = this.soften;
    this.renderer.setRenderTarget(this.soft);
    this.renderer.render(this.pane, this.flat);
    this.renderer.setRenderTarget(null);
  }

  render(scene: Scene, camera: PerspectiveCamera) {
    const { renderer, screen } = this;
    (this.uniforms.eye!.value as Vector3).setFromMatrixPosition(camera.matrixWorld);
    renderer.setRenderTarget(this.main);
    renderer.clear();
    renderer.render(scene, camera);
    screen.material = this.march;
    this.march.uniforms.depth!.value = this.main.depthTexture;
    (this.march.uniforms.unview!.value as Matrix4).multiplyMatrices(camera.matrixWorld, camera.projectionMatrixInverse);
    renderer.setRenderTarget(this.fog);
    renderer.render(this.pane, this.flat);
    screen.material = this.finish;
    const f = this.finish.uniforms;
    f.scene!.value = this.main.texture;
    f.depth!.value = this.main.depthTexture;
    f.fog!.value = this.fog.texture;
    f.near!.value = camera.near;
    f.far!.value = camera.far;
    f.focal!.value = camera.projectionMatrix.elements[5] ?? 1.5;
    renderer.setRenderTarget(null);
    renderer.render(this.pane, this.flat);
  }

  dispose() {
    this.shade.dispose();
    this.soft.dispose();
    this.soften.dispose();
    this.main?.dispose();
    this.fog?.dispose();
    this.march.dispose();
    this.finish.dispose();
    this.screen.geometry.dispose();
  }
}
