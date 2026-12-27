/**
 * A log landing: a clearing in planted pine, scraped to red clay, where trees are piled and loaded. Tires have packed the
 * clay and cut ruts through it, and bark and broken limbs lie where logs are handled.
 */
import {
  DoubleSide, Float32BufferAttribute, FrontSide, GLSL3, InstancedBufferAttribute, InstancedBufferGeometry, Mesh, NoBlending, PlaneGeometry, RawShaderMaterial, type Scene, type WebGLRenderer,
} from "three";
import { rng } from "../figures/lib";
import { BLADES, blades, straws, TILE, TUFT } from "./ground";
import { LIGHT, type Studio } from "./light";

/** Half the clearing's size each way, in metres, and where its middle is. */
export const ROOM = { x: 23, z: 27, at: [2, -1] as const };
/** How far past the edge of the clearing a place is: below zero inside it, and about one per metre near the edge. */
export function past(x: number, z: number) {
  const [a, b] = [(x - ROOM.at[0]) / ROOM.x, (z - ROOM.at[1]) / ROOM.z];
  const far = (a ** 4 + b ** 4) ** 0.25;
  return (far - 1) * Math.min(ROOM.x, ROOM.z) + 1.3 * Math.sin(x * 0.31 + z * 0.17) + 0.9 * Math.sin(z * 0.43 - x * 0.12);
}
/** The clay is level. Past its edge lies a low bank of scraped soil, then the forest floor. */
export function height(x: number, z: number) {
  const p = past(x, z);
  if (p < -2) return 0;
  const bank = 0.34 * Math.exp(-(((p - 0.6) / 1.5) ** 2)) * (0.6 + 0.4 * Math.sin(x * 0.9 + z * 0.7));
  return bank + 0.35 * Math.min(1, Math.max(0, p / 14)) ** 1.5;
}

const LAND_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; in vec3 position; in float edge; out vec3 vw; out float ve;
void main() { vw = position; ve = edge; gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.0); }`;
const LAND_F = `precision highp float;
in vec3 vw; in float ve; layout(location = 0) out vec4 colour;
uniform sampler2D straw, strawFacing; uniform vec4 tracks; uniform vec4 heap;
${LIGHT}
float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
/* Two wheel tracks along z, worn by every truck that has stood here, and arcs where the skidder turned. */
float rut(vec2 p) {
  float x = p.x - tracks.x + 0.22 * sin(p.y * 0.21) + 0.1 * sin(p.y * 0.83);
  float a = abs(abs(x) - 0.95) / 0.34;
  float b = abs(abs(length(p - vec2(-14.0, -17.0)) - 13.0 + 0.2 * sin(p.y * 0.7)) - 1.05) / 0.42;
  return max(exp(-a * a), 0.8 * exp(-b * b) * smoothstep(9.0, 4.0, p.x));
}
/* Height of the small shapes in the clay, in metres. Cleats leave slanting bars in the ruts. */
float clods(vec2 p) {
  float r = rut(p), bars = 0.5 + 0.5 * sin((p.y + abs(p.x - tracks.x) * 0.8) * 19.0);
  return 0.05 * soft(p * 2.1) + 0.022 * soft(p * 7.0) + 0.011 * soft(p * 19.0) - 0.055 * r + 0.012 * r * bars;
}
void main() {
  vec2 p = vw.xz; float far = distance(eye, vw), fine = 1.0 / (1.0 + far * 0.035);
  float h = clods(p); vec2 e = vec2(0.012 + far * 0.0006, 0.0);
  vec3 n = normalize(vec3((h - clods(p + e.xy)) / e.x, 1.0, (h - clods(p + e.yx)) / e.x));
  float r = rut(p), damp = smoothstep(0.35, 0.95, r) * (0.55 + 0.45 * soft(p * 0.7)) + 0.35 * smoothstep(0.62, 0.8, soft(p * 0.16 + 4.0));
  // Piedmont clay: rust red where it is packed, paler where it has dried to dust.
  float dust = soft(p * 0.55 + 2.0) * 0.6 + soft(p * 3.7) * 0.4;
  vec3 clay = mix(vec3(0.205, 0.088, 0.040), vec3(0.330, 0.185, 0.105), dust) * (0.72 + 0.56 * mix(0.5, soft(p * 34.0), fine)) * (0.82 + 0.36 * soft(p * 9.0));
  clay *= 1.0 - 0.5 * damp;
  vec3 base = clay; float rough = 1.0 - 0.6 * damp;
  // Flakes of bark and broken straw, thick round the pile and beside the truck.
  float near = exp(-pow(length((p - heap.xy) * mat2(heap.z, heap.w, -heap.w, heap.z) / vec2(8.5, 3.6)), 4.0));
  near = max(near, 0.75 * exp(-pow((p.x - tracks.x) / 2.3, 4.0)) * exp(-pow(p.y / 9.5, 4.0)));
  float lies = 0.10 + 0.72 * near;
  for (int k = 0; k < 3; k++) {
    float s = 5.0 + 4.5 * float(k); vec2 q = p * s + float(k) * 17.3, i = floor(q), f = fract(q) - 0.5;
    float a = hash(i) * 6.28, c = cos(a), d = sin(a), pick = hash(i + 41.0);
    f = mat2(c, d, -d, c) * (f - 0.25 * (vec2(hash(i + 7.0), hash(i + 13.0)) - 0.5));
    float flake = smoothstep(0.02 + far * 0.004 * s * 0.12, 0.0, max(abs(f.x) - 0.33, abs(f.y) - 0.045 - 0.12 * hash(i + 3.0))) * step(pick, lies);
    base = mix(base, mix(vec3(0.085, 0.050, 0.034), vec3(0.270, 0.140, 0.065), hash(i + 23.0)) * (0.7 + 0.6 * soft(q * 6.0)), flake * 0.9);
    n = normalize(mix(n, vec3((hash(i + 5.0) - 0.5) * 0.5, 1.0, (hash(i + 9.0) - 0.5) * 0.5), flake * 0.6)); rough = mix(rough, 1.0, flake);
  }
  // Grass takes hold along the edge, and straw covers the floor under the pines.
  float edge = ve + 2.4 * (soft(p * 0.5) - 0.5) + 1.0 * (soft(p * 2.3) - 0.5);
  float green = smoothstep(-2.4, 0.2, edge) * (0.45 + 0.55 * smoothstep(0.3, 0.6, soft(p * 1.1)));
  vec3 grass = mix(vec3(0.062, 0.078, 0.022), vec3(0.170, 0.150, 0.062), soft(p * 1.3) * 0.6 + soft(p * 18.0) * 0.4) * (0.7 + 0.6 * soft(p * 8.0));
  base = mix(base, grass, green);
  vec4 c = texture(straw, p / ${TILE.toFixed(2)}), f = texture(strawFacing, p / ${TILE.toFixed(2)}); vec3 s = c.rgb / max(c.a, 0.02);
  float under = smoothstep(0.8, 4.5, edge);
  base = mix(base, mix(vec3(0.05, 0.036, 0.026), s * s, c.a) * (0.75 + 0.5 * soft(p * 0.3)), under);
  n = normalize(mix(n, vec3(0.0, 1.0, 0.0), 0.7 * max(green, under)));
  float on = lit(vw, 0.02);
  // Sun gets down between the crowns in flecks where its map ends.
  on *= mix(1.0, 0.25 + 0.75 * smoothstep(0.45, 0.75, soft(p * 0.45) * 0.6 + soft(p * 1.5) * 0.4), smoothstep(3.0, 9.0, ve));
  vec3 v = normalize(eye - vw);
  float shine = pow(max(dot(n, normalize(v + sun)), 0.0), 40.0) * 0.10 * damp * (1.0 - green) * rough;
  vec3 light = base * (sunlight * on * max(dot(n, sun), 0.0) * 0.318 + ambient(n, mix(0.95, 0.55, under)));
  colour = vec4(tame(light + shine * sunlight * on), 1.0);
}`;
const GRASS_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix; uniform float time;
in vec3 position; in vec4 spot; in vec2 kind; out vec3 vw; out vec2 vb; out float vs;
void main() {
  float size = ${TUFT.toFixed(2)} * spot.z, a = spot.w + position.z * 1.5708, up = position.y + 0.5;
  vec3 p = vec3(cos(a) * position.x, up, sin(a) * position.x) * size;
  p.x += 0.09 * sin(time * 1.9 + spot.x * 0.5 + spot.w * 3.0) * up * up * size;
  vw = vec3(spot.x, kind.y, spot.y) + p; vb = vec2((kind.x + position.x + 0.5) / ${BLADES}.0, up); vs = fract(spot.w * 3.7);
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;
const GRASS_F = `precision highp float;
in vec3 vw; in vec2 vb; in float vs; layout(location = 0) out vec4 colour;
uniform sampler2D blades, bladeFacing;
${LIGHT}
void main() {
  vec4 c = texture(blades, vb); if (c.a < 0.04) discard;
  vec3 base = c.rgb / c.a; base *= base; vec4 f = texture(bladeFacing, vb) / c.a;
  vec3 v = normalize(eye - vw), n = normalize(vec3(f.x * 2.0 - 1.0, 0.8, 0.0) + v * 0.4);
  float on = lit(vw, 0.5), through = pow(max(dot(-v, sun), 0.0), 3.0);
  vec3 light = base * (sunlight * on * (max(dot(n, sun), 0.0) * 0.318 + 0.32 * through) + ambient(n, clamp(f.a, 0.0, 1.0) * 0.9));
  colour = vec4(tame(light), c.a * 1.3 + (fract(52.9829 * fract(dot(gl_FragCoord.xy + vs * 91.0, vec2(0.06711, 0.00584)))) - 0.5) * 0.5);
}`;

/** `tracks` is where the truck stands, and `heap` the middle of the pile and the way its logs point, as [x, z, angle about y].
 *  The straw and the grass are baked, the land is laid and the tufts are placed each in a turn of `rest`'s, and nothing is
 *  added to the scene until all of it is made: at once, they held the page for over 50 ms at phone speed. */
export async function clearing(
  renderer: WebGLRenderer,
  studio: Studio,
  scene: Scene,
  tufts: number,
  detail: number,
  tracks: number,
  heap: [number, number, number],
  rest: () => Promise<void>,
) {
  const tile = straws(renderer, detail);
  await rest();
  const blade = blades(renderer, detail / 2);
  await rest();
  const uniforms = {
    ...studio.uniforms,
    time: { value: 0 },
    tracks: { value: [tracks, 0, 0, 0] },
    heap: { value: [heap[0], heap[1], Math.sin(heap[2]), Math.cos(heap[2])] },
    straw: { value: tile.textures[0] },
    strawFacing: { value: tile.textures[1] },
    blades: { value: blade.textures[0] },
    bladeFacing: { value: blade.textures[1] },
  };
  const make = (vertexShader: string, fragmentShader: string, side: typeof FrontSide | typeof DoubleSide) =>
    new RawShaderMaterial({ glslVersion: GLSL3, uniforms, vertexShader, fragmentShader, side, blending: NoBlending });

  // Corners close together near the middle and far apart in the distance.
  const g = new PlaneGeometry(2, 2, 96, 96).rotateX(-Math.PI / 2);
  const at = g.getAttribute("position");
  const edge = new Float32Array(at.count);
  const spread = (t: number) => Math.sign(t) * (34 * Math.abs(t) + 130 * Math.abs(t) ** 5);
  for (let i = 0; i < at.count; i++) {
    const [x, z] = [ROOM.at[0] + spread(at.getX(i)), ROOM.at[1] + spread(at.getZ(i))];
    at.setXYZ(i, x, height(x, z), z);
    edge[i] = past(x, z);
  }
  g.setAttribute("edge", new Float32BufferAttribute(edge, 1));
  const land = new Mesh(g, make(LAND_V, LAND_F, FrontSide));
  land.frustumCulled = false;
  land.renderOrder = 6;
  await rest();

  const u = rng(71);
  const [where, kind]: [number[], number[]] = [[], []];
  for (let tries = 0; where.length < tufts * 4 && tries < tufts * 60; tries++) {
    const [x, z] = [ROOM.at[0] + (u() * 2 - 1) * (ROOM.x + 9), ROOM.at[1] + (u() * 2 - 1) * (ROOM.z + 9)];
    const p = past(x, z);
    // Thickest on the bank, thin out on the clay and in the shade.
    if (u() > Math.exp(-(((p - 0.9) / (p < 0.9 ? 1.5 : 3.6)) ** 2))) continue;
    where.push(x, z, 0.35 + 0.75 * u() * (p < 0 ? 0.55 : 1), u() * 6.28);
    kind.push(Math.floor(u() * BLADES), height(x, z) - 0.04);
  }
  const tuft = new InstancedBufferGeometry();
  const corners = [-0.5, -0.5, 0.5, -0.5, 0.5, 0.5, -0.5, 0.5];
  tuft.setAttribute("position", new Float32BufferAttribute([0, 1].flatMap((k) => [0, 1, 2, 3].flatMap((i) => [corners[i * 2]!, corners[i * 2 + 1]!, k])), 3));
  tuft.setIndex([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
  tuft.setAttribute("spot", new InstancedBufferAttribute(Float32Array.from(where), 4));
  tuft.setAttribute("kind", new InstancedBufferAttribute(Float32Array.from(kind), 2));
  tuft.instanceCount = where.length / 4;
  const grass = new Mesh(tuft, make(GRASS_V, GRASS_F, DoubleSide));
  grass.material.alphaToCoverage = true;
  grass.frustumCulled = false;
  grass.renderOrder = 7;
  scene.add(land, grass);
  return { uniforms };
}
