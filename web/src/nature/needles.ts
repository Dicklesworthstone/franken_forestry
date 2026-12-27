/**
 * Loblolly foliage, rendered from its own needles. A shoot carries bundles of three needles, 13 to 21 cm long and about
 * 1.6 mm wide, set in a spiral around the twig (Pinus taeda, Flora of New Zealand and Gymnosperm Database). Four shoots
 * are drawn once at true size into a texture with their colour, their coverage and the way each needle faces, from the
 * side and from the tip. Four sprays of several shoots serve trees further away.
 */
import {
  BufferGeometry,
  Float32BufferAttribute,
  GLSL3,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  NoBlending,
  OrthographicCamera,
  RawShaderMaterial,
  Scene,
  Uint32BufferAttribute,
  UnsignedByteType,
  Vector3,
  WebGLRenderTarget,
  type PixelFormat,
  type WebGLRenderer,
} from "three";
import { finish, rng } from "../figures/lib";

/** Metres across one cell of the texture: a shoot, or a spray of shoots. */
export const SHOOT = 0.52;
export const SPRAY = 1.15;
export const COLS = 4;
export const ROWS = 4;

type Dice = () => number;
const up = new Vector3(0, 1, 0);

/** Three axes with `y` along `dir`. */
export function frame(dir: Vector3) {
  const y = dir.clone().normalize();
  const x = new Vector3().crossVectors(Math.abs(y.y) > 0.95 ? new Vector3(1, 0, 0) : up, y).normalize();
  return { x, y, z: new Vector3().crossVectors(x, y) };
}

interface Strips {
  /** Where the point is, which way the strip runs, side (-1 or 1) with half width, and colour with shade. */
  at: number[];
  along: number[];
  edge: number[];
  tint: number[];
  index: number[];
}
export const strips = (): Strips => ({ at: [], along: [], edge: [], tint: [], index: [] });

/** One tapered ribbon that always faces the camera, so a needle keeps its width from every side. */
export function ribbon(s: Strips, points: Vector3[], width: (t: number) => number, tint: [number, number, number], shade: (t: number) => number) {
  const first = s.at.length / 3;
  points.forEach((p, i) => {
    const t = i / (points.length - 1);
    const run = points[Math.min(i + 1, points.length - 1)]!.clone().sub(points[Math.max(i - 1, 0)]!).normalize();
    for (const side of [-1, 1]) {
      s.at.push(p.x, p.y, p.z);
      s.along.push(run.x, run.y, run.z);
      s.edge.push(side, width(t));
      s.tint.push(...tint, shade(t));
    }
    if (i) s.index.push(first + 2 * i - 2, first + 2 * i - 1, first + 2 * i, first + 2 * i, first + 2 * i - 1, first + 2 * i + 1);
  });
}

/** Adds one shoot growing from `from` along `dir`. */
export function shoot(s: Strips, u: Dice, from: Vector3, dir: Vector3, length: number, needle: number) {
  const f = frame(dir);
  const bend = (u() - 0.5) * 0.12;
  const spine = (t: number) =>
    from
      .clone()
      .addScaledVector(f.y, length * t)
      .addScaledVector(f.x, bend * length * t * t);
  ribbon(s, Array.from({ length: 7 }, (_, i) => spine(i / 6)), (t) => 0.0034 * (1 - 0.45 * t), [0.17, 0.105, 0.06], (t) => 0.5 + 0.4 * t);
  // The bud at the tip is pale and scaly.
  ribbon(s, [spine(1), spine(1.05)], () => 0.0028, [0.34, 0.25, 0.17], () => 1);
  const bundles = Math.round(length * 250);
  for (let i = 0; i < bundles; i++) {
    const t = 0.05 + 0.95 * (i / bundles);
    const turn = i * 2.39996 + u() * 0.5;
    // Needles near the tip point ahead, and the older ones lower down stand away from the twig.
    const open = (1.3 - 0.85 * t ** 1.8) * (0.62 + 0.62 * u());
    const root = spine(t);
    const out = f.x.clone().multiplyScalar(Math.cos(turn)).addScaledVector(f.z, Math.sin(turn));
    const axis = f.y.clone().multiplyScalar(Math.cos(open)).addScaledVector(out, Math.sin(open));
    const g = frame(axis);
    const long = needle * (0.78 + 0.34 * u()) * (t > 0.93 ? 0.8 : 1);
    const age = u();
    const base: [number, number, number] =
      age < 0.04 ? [0.24, 0.15, 0.07] : [0.05 + 0.034 * age + 0.012 * u(), 0.082 + 0.034 * age + 0.016 * u(), 0.030 + 0.014 * u()];
    for (let k = 0; k < 3; k++) {
      const a = (k / 3) * Math.PI * 2 + turn;
      const lean = 0.06 + 0.1 * u();
      const way = axis
        .clone()
        .addScaledVector(g.x, Math.cos(a) * lean)
        .addScaledVector(g.z, Math.sin(a) * lean)
        .normalize();
      const curl = (u() - 0.4) * 0.34;
      const l = long * (0.94 + 0.1 * u());
      const points = Array.from({ length: 6 }, (_, i) => {
        const v = i / 5;
        return root
          .clone()
          .addScaledVector(way, l * v)
          .addScaledVector(f.y, curl * l * v * v)
          .add(new Vector3(0, -0.13 * l * v * v, 0));
      });
      ribbon(s, points, (v) => 0.0009 * (v < 0.8 ? 1 : 1 - 0.8 * ((v - 0.8) / 0.2)), base, (v) => 0.42 + 0.58 * Math.min(1, v * 1.6));
    }
  }
}

/** A branch tip with a few shoots on it, for the middle distance. */
function spray(s: Strips, u: Dice, dir: Vector3) {
  const f = frame(dir);
  const root = f.y.clone().multiplyScalar(-0.42);
  ribbon(s, [root, f.y.clone().multiplyScalar(0.1), f.y.clone().multiplyScalar(0.3)], (t) => 0.006 * (1 - 0.6 * t), [0.15, 0.1, 0.065], () => 0.6);
  shoot(s, u, f.y.clone().multiplyScalar(0.08), f.y, 0.27, 0.16);
  for (let k = 0; k < 5; k++) {
    const t = -0.3 + 0.33 * (k / 4) + 0.03 * u();
    const a = k * 2.4 + u();
    const side = f.x.clone().multiplyScalar(Math.cos(a)).addScaledVector(f.z, Math.sin(a));
    const start = f.y.clone().multiplyScalar(t);
    const way = f.y.clone().multiplyScalar(0.75).addScaledVector(side, 0.9).normalize();
    const reach = 0.1 + 0.07 * u();
    const tip = start.clone().addScaledVector(way, reach);
    ribbon(s, [start, tip], () => 0.0035, [0.15, 0.1, 0.065], () => 0.6);
    shoot(s, u, tip, way.lerp(f.y, 0.35), 0.17 + 0.05 * u(), 0.155);
  }
}

export function stripGeometry(s: Strips) {
  const g = new BufferGeometry();
  g.setAttribute("position", new Float32BufferAttribute(s.at, 3));
  g.setAttribute("along", new Float32BufferAttribute(s.along, 3));
  g.setAttribute("edge", new Float32BufferAttribute(s.edge, 2));
  g.setAttribute("tint", new Float32BufferAttribute(s.tint, 4));
  g.setIndex(new Uint32BufferAttribute(s.index, 1));
  return g;
}

const VERTEX = `precision highp float;
uniform mat4 projectionMatrix, modelViewMatrix;
in vec3 position; in vec3 along; in vec2 edge; in vec4 tint;
out vec4 vt; out vec3 vside; out float ve;
void main() {
  vec4 p = modelViewMatrix * vec4(position, 1.0);
  vec3 run = mat3(modelViewMatrix) * along;
  vec3 side = normalize(cross(run, vec3(0.0, 0.0, 1.0)) + vec3(1e-5, 0.0, 0.0));
  p.xyz += side * edge.x * edge.y;
  vt = tint; vside = side; ve = edge.x;
  gl_Position = projectionMatrix * p;
}`;
/* A needle is round enough that its shading runs across it: the normal turns from one edge to the other. */
const FRAGMENT = `precision highp float;
in vec4 vt; in vec3 vside; in float ve;
layout(location = 0) out vec4 colour; layout(location = 1) out vec4 facing;
void main() {
  float a = ve * 1.1;
  vec3 n = normalize(vside * sin(a) + vec3(0.0, 0.0, 1.0) * cos(a));
  colour = vec4(sqrt(vt.rgb * (0.8 + 0.35 * abs(ve))), 1.0);
  facing = vec4(n * 0.5 + 0.5, vt.a);
}`;
export const stripMaterial = () => new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: VERTEX, fragmentShader: FRAGMENT, blending: NoBlending, side: 2 });

/** One shoot and one spray of a cell, from their own seeds. Every scene that bakes needles draws the same ones, so they
 *  are made once and kept; making them again held each later scene's first frame for about 12 ms. */
const cells: { near: BufferGeometry; far: BufferGeometry }[] = [];
function sprigs(c: number) {
  const near = strips();
  const far = strips();
  shoot(near, rng(100 + c), new Vector3(0, -0.17, 0), up, 0.25 + 0.03 * (c % 3), 0.17);
  spray(far, rng(200 + c), up);
  return { near: stripGeometry(near), far: stripGeometry(far) };
}

/**
 * The textures of a multisampled target drawn once, copied into a plain target of the same size, format and filtering,
 * and the multisampled one let go. Kept, it held its multisampled colour and depth buffers for good, though nothing
 * draws into it again: about 50 MB of graphics memory for a 1024 px straw tile, in each of the three scenes that bake
 * one. The copies are the same to the bit, and their smaller sizes are made again as the bake's were.
 */
export function shed(renderer: WebGLRenderer, drawn: WebGLRenderTarget) {
  const first = drawn.texture;
  const kept = new WebGLRenderTarget(drawn.width, drawn.height, {
    count: drawn.textures.length,
    depthBuffer: false,
    type: first.type,
    format: first.format as PixelFormat,
    internalFormat: first.internalFormat,
    minFilter: first.minFilter,
    magFilter: first.magFilter,
    wrapS: first.wrapS,
    wrapT: first.wrapT,
    anisotropy: first.anisotropy,
    generateMipmaps: first.generateMipmaps,
  });
  const was = renderer.getRenderTarget();
  renderer.initRenderTarget(kept);
  drawn.textures.forEach((t, i) => renderer.copyTextureToTexture(t, kept.textures[i]!));
  // The copy binds framebuffers of its own; the renderer's target is bound again as it was.
  renderer.setRenderTarget(was);
  drawn.dispose();
  return kept;
}

/** Draws every cell once. Colour is stored as its square root, and the empty space around it as nothing at all. */
export const bakeNeedles = (renderer: WebGLRenderer, cell: number) => finish(bakingNeedles(renderer, cell));

/** The same, a column of cells a step, for `pace`. The renderer is left as it was found between steps. */
export function* bakingNeedles(renderer: WebGLRenderer, cell: number) {
  const target = new WebGLRenderTarget(COLS * cell, ROWS * cell, {
    count: 2,
    samples: 4,
    type: UnsignedByteType,
    minFilter: LinearMipmapLinearFilter,
    magFilter: LinearFilter,
    generateMipmaps: true,
  });
  target.textures.forEach((t) => (t.anisotropy = 4));
  const camera = new OrthographicCamera();
  const material = stripMaterial();
  for (let c = 0; c < COLS; c++) {
    const before = { target: renderer.getRenderTarget(), auto: renderer.autoClear, alpha: renderer.getClearAlpha() };
    renderer.setRenderTarget(target);
    renderer.setClearColor(0x000000, 0);
    if (c === 0) renderer.clear();
    renderer.autoClear = false;
    const { near, far } = (cells[c] ??= sprigs(c));
    for (const [row, shape, size] of [[0, near, SHOOT], [1, near, SHOOT], [2, far, SPRAY], [3, far, SPRAY]] as const) {
      const scene = new Scene();
      const mesh = new Mesh(shape, material);
      // Rows one and three look down the shoot from its tip.
      if (row % 2) mesh.rotation.x = Math.PI / 2;
      scene.add(mesh);
      const h = size / 2;
      Object.assign(camera, { left: -h, right: h, top: h, bottom: -h, near: -2, far: 2 });
      camera.updateProjectionMatrix();
      target.viewport.set(c * cell, row * cell, cell, cell);
      target.scissor.set(c * cell, row * cell, cell, cell);
      target.scissorTest = true;
      renderer.setRenderTarget(target);
      renderer.render(scene, camera);
    }
    // Frees this context's copy; the shapes stay for the next scene's bake.
    near.dispose();
    far.dispose();
    renderer.setRenderTarget(before.target);
    renderer.autoClear = before.auto;
    renderer.setClearColor(0x000000, before.alpha);
    yield;
  }
  material.dispose();
  const kept = shed(renderer, target);
  return { colour: kept.textures[0]!, facing: kept.textures[1]!, dispose: () => kept.dispose() };
}
