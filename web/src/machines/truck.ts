/**
 * A loaded log truck: a conventional tractor and a 42-foot log trailer.
 *
 * Sizes are in metres: 5.2 m from the steer axle to the middle of the drives, frame rails 10.6 inches deep set 34 inches
 * wide, 11R24.5 tires, a fifth wheel 49 inches up, trailer beams 21 inches deep with 5-inch by 8-foot standards. The
 * README of the physics crate says which come from makers' sheets. Every part that moves is placed by a number from the
 * Rust simulation.
 */
import { BufferAttribute, BufferGeometry, Euler, GLSL3, Matrix4, Mesh, NoBlending, RawShaderMaterial, Vector3, Vector4, type Group, type Object3D, type WebGLRenderer } from "three";
import { pace } from "../figures/lib";
import { BARK, bakeBark, bakingBark } from "../nature/bark";
import { LIGHT } from "../nature/light";
import { drives, HALF_TRACK, TIRE } from "./axles";
import { CRANK_Y, engine, type Lift, type Read } from "./engine";
import { gearbox, OUTPUT_X } from "./gearbox";
import { SHINE, type Made, type Workshop } from "./metal";
import {
  ALLOY, arc, band, bar, BLACK, bolt, box, CAST, CHROME, circle, FRAME, GROUND, loft, paint, Piece, pipe, place, plate, ring, rounded, RUBBER, skin, STEEL, turned, V,
  type Cutter, type Finish, type Point,
} from "./parts";

const TAU = Math.PI * 2;
export const STEER_X = 5.2;
export const HITCH = 0.45;
const PLATE = 1.25;
export const TRAILER = [-10.28, -11.52] as const;
/** Where each body turns about when it lifts, pitches and leans. */
const PIVOT = V(3.35, 0.75, 0);
export const DECK = 1.66;
const LONG = 12.8;
export const LOGS_AT = -5.55;
/** Green loblolly with its bark on, in kilograms a cubic metre. */
const GREEN = 960;

const matte = (colour: string, rough = 0.8): Finish => ({ colour, rough, metal: 0 });
const lampOf = (colour: string, glow: number): Finish => ({ colour, rough: 0.2, metal: 0, glow });
export const POLISHED: Finish = { colour: "#d3d7da", rough: 0.16, metal: 1 };
/** A shape whose x axis should run up, or out to the side. */
const UP = Math.PI / 2;
const sideways = (x: number, y: number, z: number) => place(x, y, z, 0, UP);

/* ---------- Wheels ---------- */
/** How far the truck goes for each radian a tire turns, in metres: the rolling radius the physics uses (478 turns a mile). */
const ROLLS = 0.536;
/** With `swept`, each row of tread blocks is the ring it smears into at speed, as dark as the gaps make it. */
function tire(lugs: boolean, swept = false) {
  const p = new Piece();
  const tread = lugs ? 0.534 : 0.552;
  const grooves = (lugs ? [] : [-0.066, -0.022, 0.022, 0.066]).flatMap((x): Point[] => [[x - 0.0045, tread], [x - 0.003, tread - 0.014], [x + 0.003, tread - 0.014], [x + 0.0045, tread]]);
  p.add(
    turned([[-0.105, 0.314], [-0.122, 0.322], [-0.128, 0.345], [-0.138, 0.385], [-0.1405, 0.43], [-0.136, 0.47], [-0.124, 0.51], [-0.114, tread - 0.006], [-0.104, tread], ...grooves, [0.104, tread], [0.114, tread - 0.006], [0.124, 0.51], [0.136, 0.47], [0.1405, 0.43], [0.138, 0.385], [0.128, 0.345], [0.122, 0.322], [0.105, 0.314]], 72),
    RUBBER,
  );
  // The raised letters' band and the rim guard.
  for (const s of [-1, 1]) p.add(turned([[s * 0.139, 0.405], [s * 0.1425, 0.41], [s * 0.1425, 0.418], [s * 0.139, 0.423]], 72), RUBBER);
  if (lugs && swept)
    for (let row = 0; row < 4; row++) {
      const x = -0.0825 + row * 0.055;
      p.add(turned([[x - 0.0225, 0.53], [x - 0.0225, 0.551], [x - 0.02, 0.5535], [x + 0.02, 0.5535], [x + 0.0225, 0.551], [x + 0.0225, 0.53]], 72), { ...RUBBER, colour: "#1a1918" });
    }
  else if (lugs)
    for (let row = 0; row < 4; row++)
      for (let i = 0; i < 46; i++) {
        const a = ((i + (row % 2) * 0.5) / 46) * TAU;
        const block = box(0.045, 0.024, 0.052, 0.003);
        p.add(block, RUBBER, place(-0.0825 + row * 0.055, 0.5415 * Math.sin(a), 0.5415 * Math.cos(a), Math.PI / 2 - a + Math.PI));
      }
  return p.build();
}
/**
 * A forged aluminium disc wheel. The disc stands at `disc` from the middle of the tire, dished toward the rim. With `swept`
 * its hand holes and nuts are left to the shader, which knows how far they move while the shutter is open.
 */
export function wheel(p: Piece, middle: number, disc: number, hub: number, swept = false) {
  const m = middle;
  p.add(turned([[m - 0.118, 0.33], [m - 0.112, 0.334], [m - 0.1, 0.314], [m - 0.05, 0.305], [m + 0.05, 0.305], [m + 0.1, 0.314], [m + 0.112, 0.334], [m + 0.118, 0.33], [m + 0.106, 0.302], [m + 0.05, 0.293], [m - 0.05, 0.293], [m - 0.106, 0.302]], 60), POLISHED);
  const d = m + disc;
  const hand = Array.from({ length: 10 }, (_, i) => circle(0.027, 16, 0.226 * Math.cos((i / 10) * TAU), 0.226 * Math.sin((i / 10) * TAU)));
  p.add(plate(circle(0.262, 60), d - 0.011, d + 0.011, swept ? [circle(0.11, 40)] : [circle(0.11, 40), ...hand]), POLISHED);
  const way = Math.sign(-disc) || 1;
  p.add(turned([[d - way * 0.011, 0.258], [d + way * 0.011, 0.258], [d + way * 0.06, 0.294], [d + way * 0.036, 0.296]], 60), POLISHED);
  for (let i = 0; i < 10 && !swept; i++) {
    const a = ((i + 0.5) / 10) * TAU;
    p.add(turned([[d + 0.011, 0], [d + 0.011, 0.024], [d + 0.016, 0.024], [d + 0.018, 0.019], [d + 0.046, 0.018], [d + 0.05, 0.012], [d + 0.05, 0]], 6), CHROME, place(0, 0.1675 * Math.sin(a), 0.1675 * Math.cos(a)));
  }
  p.add(turned([[d - 0.05, 0.02], [d - 0.05, 0.109], [d + 0.012, 0.109], [d + 0.03, 0.1], [d + hub - 0.03, 0.082], [d + hub, 0.078], [d + hub + 0.006, 0.06], [d + hub + 0.006, 0]], 40), CAST);
  for (let i = 0; i < 8 && !swept; i++) p.add(bolt(0.008), STEEL, place(d + hub + 0.004, 0.062 * Math.sin((i / 8) * TAU), 0.062 * Math.cos((i / 8) * TAU)));
}
const drum = (p: Piece, x0: number, x1: number) => p.add(turned([[x0, 0.19], [x0, 0.222], [x0 + 0.02, 0.222], [x0 + 0.024, 0.214], [x1 - 0.02, 0.212], [x1, 0.2], [x1, 0.1], [x1 - 0.012, 0.1], [x1 - 0.014, 0.19]], 48), CAST);

/* ---------- Logs ---------- */
export const LOG_F = `precision highp float;
in vec3 vw, vn, vt; in vec2 vb; in vec3 ve; layout(location = 0) out vec4 colour;
uniform sampler2D barkColour, barkFacing; uniform float open;
${LIGHT}${SHINE}
void main() {
  vec3 n = normalize(vn); float on;
  if (ve.x < 1.5) {
    // Sawn end: rings, darker heartwood, cracks running out from the middle, and the marks the saw left.
    float r = ve.x, a = ve.y, seed = ve.z;
    float ring = r * (9.0 + 9.0 * r) + 0.35 * noise3(vec3(cos(a) * 1.7, sin(a) * 1.7, seed)) * r * 3.0;
    float late = smoothstep(0.45, 0.92, fract(ring));
    vec3 base = mix(vec3(0.62, 0.41, 0.20), vec3(0.40, 0.21, 0.085), late * 0.75);
    base = mix(base * vec3(0.86, 0.68, 0.52), base, smoothstep(0.32, 0.5, r));
    float crack = smoothstep(0.035, 0.0, abs(fract(a * 0.796 + seed * 3.0 + 0.05 * noise3(vec3(r * 9.0, a, seed))) - 0.5) * r) * smoothstep(0.75, 0.2, r);
    base *= (1.0 - 0.7 * crack) * (0.86 + 0.28 * noise3(vec3(vw.y * 160.0, vw.z * 24.0, seed)));
    base = mix(base, vec3(0.10, 0.065, 0.045), smoothstep(0.90, 0.935, r));
    on = sunny(vw, n);
    colour = vec4(tame(surface(vw, n, base, 0.8, 0.0, open, on)), 1.0); return;
  }
  vec3 t = normalize(vt), up = cross(t, n);
  vec4 c = texture(barkColour, vb), f = texture(barkFacing, vb); vec3 m = f.xyz * 2.0 - 1.0;
  vec3 w = normalize(t * m.x + up * m.y + n * m.z);
  vec3 base = c.rgb * c.rgb;
  // Hauling and the loader knock bark off in patches.
  float bare = smoothstep(0.66, 0.72, noise3(vec3(vb * vec2(3.0, 0.9), ve.z * 5.0)) * 0.75 + 0.25 * noise3(vec3(vb * vec2(17.0, 6.0), 2.0)));
  base = mix(base, vec3(0.33, 0.185, 0.085) * (0.75 + 0.5 * noise3(vec3(vb * vec2(40.0, 5.0), 1.0))), bare);
  w = normalize(mix(w, n, bare));
  on = sunny(vw, n);
  // Logs deep in the load see little sky.
  colour = vec4(tame(surface(vw, w, base, 0.9, 0.0, open * mix(f.a, 1.0, bare), on)), 1.0);
}`;
const LOG_V = `precision highp float;
in vec3 position, normal, around, mark; in vec2 uv; uniform mat4 modelMatrix, viewMatrix, projectionMatrix;
out vec3 vw, vn, vt, ve; out vec2 vb;
void main() { vec4 w = modelMatrix * vec4(position, 1.0); vw = w.xyz; vn = mat3(modelMatrix) * normal; vt = mat3(modelMatrix) * around; vb = uv; ve = mark; gl_Position = projectionMatrix * viewMatrix * w; }`;

interface Log {
  butt: number;
  top: number;
  /** Middle of the front and back ends, as [z, y]. */
  ends: [Point, Point];
  mass: number;
  seed: number;
}
/** Pine tapers faster near the butt. `t` runs from the butt to the top of the piece. */
const radius = (l: Log, t: number) => l.top + (l.butt - l.top) * (0.82 * (1 - t) + 0.18 * (1 - t) ** 6);
/**
 * Drops stems one after another between the standards and lets them roll until they lie still: each presses on the ones
 * it touches at both bunks and in the middle, and none may sink into another. Written as steps, one a stem, so that a page
 * can let other work in between.
 */
export function* stack(mass: number, u: () => number, thin = 0.135, spread = 0.055): Generator<unknown, Log[]> {
  const logs: Log[] = [];
  const [HALF, SPOTS] = [1.135, [0.06, 0.5, 0.94]];
  for (let sum = 0; sum < mass; ) {
    const butt = thin + spread * u() + 0.02 * u();
    const l: Log = { butt, top: butt * (0.5 + 0.12 * u()), ends: [[0, 0], [0, 0]], mass: 0, seed: u() };
    let volume = 0;
    for (let i = 0; i < 20; i++) volume += (Math.PI * radius(l, (i + 0.5) / 20) ** 2 * LONG) / 20;
    l.mass = volume * GREEN;
    // The last one is whichever brings the load closest.
    if (sum + l.mass / 2 > mass) break;
    sum += l.mass;
    logs.push(l);
  }
  /** One coordinate of a stem's middle, `t` of the way along it: 0 is across the trailer and 1 is up. */
  const at = (l: Log, t: number, way: 0 | 1) => l.ends[0][way] + (l.ends[1][way] - l.ends[0][way]) * t;
  const push = (l: Log, t: number, dz: number, dy: number) => {
    const k = 1 / ((1 - t) ** 2 + t * t);
    l.ends[0][0] += dz * (1 - t) * k;
    l.ends[0][1] += dy * (1 - t) * k;
    l.ends[1][0] += dz * t * k;
    l.ends[1][1] += dy * t * k;
  };
  const down: Log[] = [];
  /** The radius of each log in `down` at each spot. */
  const thick: number[][] = [];
  for (const l of logs) {
    const z = (u() * 2 - 1) * (HALF - 0.2);
    const y = Math.max(0, ...down.map((d) => Math.max(d.ends[0][1], d.ends[1][1]))) + 0.45;
    l.ends = [[z, y], [z + (u() - 0.5) * 0.12, y]];
    const mine = SPOTS.map((t) => radius(l, t));
    down.push(l);
    thick.push(mine);
    for (let k = 0; k < 90; k++) {
      // Gravity, eased off as the log comes to rest.
      const fall = k < 60 ? 0.022 : 0.006;
      l.ends[0][1] -= fall;
      l.ends[1][1] -= fall;
      for (let pass = 0; pass < 3; pass++) {
        for (let i = 0; i < SPOTS.length; i++)
          for (let j = 0; j < down.length - 1; j++) {
            const t = SPOTS[i]!;
            const o = down[j]!;
            const room = mine[i]! + thick[j]![i]! + 0.002;
            const dy = at(l, t, 1) - at(o, t, 1);
            if (Math.abs(dy) >= room) continue;
            const dz = at(l, t, 0) - at(o, t, 0);
            if (Math.abs(dz) >= room) continue;
            const far = Math.hypot(dz, dy) || 1e-4;
            const over = room - far;
            if (over <= 0) continue;
            // Logs already down give way a little, the new one the rest.
            push(l, t, (dz / far) * over * 0.94, (dy / far) * over * 0.94);
            push(o, t, (-dz / far) * over * 0.06, (-dy / far) * over * 0.06);
          }
        for (let j = 0; j < down.length; j++)
          for (let i = 0; i < SPOTS.length; i++) {
            const t = SPOTS[i]!;
            const o = down[j]!;
            const r = thick[j]![i]!;
            const z = at(o, t, 0);
            const y = at(o, t, 1);
            if (y < r) push(o, t, 0, r - y);
            if (Math.abs(z) > HALF - r) push(o, t, Math.sign(z) * (HALF - r) - z, 0);
          }
      }
    }
    yield;
  }
  // Bottom first, so a lighter load leaves the top ones off.
  return down.sort((a, b) => a.ends[0][1] + a.ends[1][1] - b.ends[0][1] - b.ends[1][1]);
}
/** All the logs as one mesh, in the order they were loaded, and how many corners each takes. */
/** The six corners of the two triangles across one face of a log's side, as steps round and along it. */
const SIX = [0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 0];
export function logMesh(logs: Log[], sides: number, rings: number) {
  const size = rings * sides * 6 + sides * 6;
  const data = Object.fromEntries((["position", "normal", "around", "mark"] as const).map((n) => [n, new Float32Array(logs.length * size * 3)]));
  const uv = new Float32Array(logs.length * size * 2);
  let at = 0;
  const [position, normal, around, mark] = [data.position!, data.normal!, data.around!, data.mark!];
  /** One log's side, corner by corner: where it is, how it faces, and where the bark falls on it. */
  const side = new Float64Array((rings + 1) * (sides + 1) * 7);
  const put = (p: number[], n: number[], t: number[], m: number[], u: number, v: number) => {
    data.position!.set(p, at * 3);
    data.normal!.set(n, at * 3);
    data.around!.set(t, at * 3);
    data.mark!.set(m, at * 3);
    uv.set([u, v], at * 2);
    at++;
  };
  for (const l of logs) {
    // The butts ride at the front.
    const spot = (i: number, k: number) => {
      const t = i / rings;
      const a = (k / sides) * TAU + l.seed * 9;
      const wave = 1 + 0.03 * Math.sin(3 * a + l.seed * 40 + t * 5) + 0.02 * Math.sin(5 * a + t * 11);
      const r = radius(l, t) * wave;
      const bow = 0.035 * Math.sin(Math.PI * t) * Math.sin(l.seed * 31);
      return { t, a, r, z: l.ends[0][0] + (l.ends[1][0] - l.ends[0][0]) * t + bow, y: l.ends[0][1] + (l.ends[1][1] - l.ends[0][1]) * t, x: LONG / 2 - LONG * t + (l.seed - 0.5) * 0.7 };
    };
    const wraps = Math.max(1, Math.round((TAU * l.butt) / (BARK.around * 0.62)));
    // Each corner of the side is shared by six triangle corners, so it is worked out once and copied.
    for (let i = 0; i <= rings; i++)
      for (let k = 0; k <= sides; k++) {
        const s = spot(i, k);
        const [c, d] = [Math.cos(s.a), Math.sin(s.a)];
        const o = (i * (sides + 1) + k) * 7;
        side[o] = s.x;
        side[o + 1] = s.y + s.r * d;
        side[o + 2] = s.z + s.r * c;
        side[o + 3] = d;
        side[o + 4] = c;
        side[o + 5] = (k / sides) * wraps + l.seed * 7;
        side[o + 6] = (s.t * LONG) / (BARK.up * 0.62) + l.seed * 3;
      }
    for (let i = 0; i < rings; i++)
      for (let k = 0; k < sides; k++)
        for (let q = 0; q < 12; q += 2) {
          const o = ((i + SIX[q]!) * (sides + 1) + k + SIX[q + 1]!) * 7;
          const a = at * 3;
          position[a] = side[o]!;
          position[a + 1] = side[o + 1]!;
          position[a + 2] = side[o + 2]!;
          normal[a] = 0;
          normal[a + 1] = side[o + 3]!;
          normal[a + 2] = side[o + 4]!;
          around[a] = 0;
          around[a + 1] = side[o + 4]!;
          around[a + 2] = -side[o + 3]!;
          mark[a] = 2;
          mark[a + 1] = 0;
          mark[a + 2] = l.seed;
          uv[at * 2] = side[o + 5]!;
          uv[at * 2 + 1] = side[o + 6]!;
          at++;
        }
    for (const [i, nx] of [[0, 1], [rings, -1]] as const)
      for (let k = 0; k < sides; k++) {
        const mid = spot(i, 0);
        const rim = (j: number) => {
          const s = spot(i, j);
          put([s.x, s.y + s.r * Math.sin(s.a), s.z + s.r * Math.cos(s.a)], [nx, 0, 0], [0, 1, 0], [1, s.a, l.seed * 10 + i], 0, 0);
        };
        const centre = () => put([mid.x, mid.y, mid.z], [nx, 0, 0], [0, 1, 0], [0, spot(i, k + 0.5).a, l.seed * 10 + i], 0, 0);
        centre();
        rim(nx > 0 ? k + 1 : k);
        rim(nx > 0 ? k : k + 1);
      }
  }
  const g = new BufferGeometry();
  for (const [n, d] of Object.entries(data)) g.setAttribute(n, new BufferAttribute(d, 3));
  g.setAttribute("uv", new BufferAttribute(uv, 2));
  return { g, size };
}

/* ---------- The bodies ---------- */
export function frameRails(right: Piece, left: Piece, both: Piece, bolts = true) {
  for (const [p, s] of [[right, 1], [left, -1]] as const) {
    p.add(plate(band([[s * 0.342, 1.0155], [s * 0.427, 1.0155], [s * 0.427, 0.7545], [s * 0.342, 0.7545]], 0.009), -1.55, 6.12), FRAME);
    for (let i = 0; bolts && i < 20; i++) for (const y of [0.83, 0.94]) p.put(bolt(0.008), STEEL, -1.4 + i * 0.37, y, s * 0.4315, 0, -s * UP);
  }
  for (const x of [-1.52, 0, 1.55, 3.2]) both.put(box(0.12, 0.2, 0.84, 0.01), FRAME, x, 0.885, 0);
}
export function cab(solid: Piece, glass: Piece, trim: Piece, colour: Finish) {
  const [back, foot, belt] = [3.28, 4.78, 1.98];
  const side: Point[] = [[back, 1.14], [foot, 1.14], [foot + 0.05, belt], [4.47, 2.74], [back, 2.78]];
  const window_: Point[] = [[3.93, 2.03], [4.69, 2.03], [4.4, 2.62], [4.33, 2.65], [3.99, 2.65], [3.93, 2.6]];
  const quarter: Point[] = [[3.45, 2.1], [3.78, 2.1], [3.78, 2.62], [3.5, 2.62], [3.45, 2.57]];
  const slope = Math.atan2(foot + 0.05 - 4.47, 2.74 - belt);
  const shield = place(foot + 0.05, belt, 0, 0, 0, slope);
  const pane = (s: number): Point[] => [[s * 0.05, 0.06], [s * 0.9, 0.06], [s * 0.86, 0.74], [s * 0.81, 0.79], [s * 0.05, 0.79]];
  for (const s of [1, -1]) {
    // On its side: x runs along the truck and the thickness faces out.
    const face = (o: Point[], z0: number, z1: number, holes: Point[][] = []) => plate(o, -z1, -z0, holes).applyMatrix4(sideways(0, 0, 0));
    const [a, b] = s > 0 ? [0.965, 1.0] : [-1.0, -0.965];
    solid.add(face(side, a, b, [window_, quarter]), colour);
    glass.add(face(window_, s * 0.985 - 0.002, s * 0.985 + 0.002), BLACK).add(face(quarter, s * 0.985 - 0.002, s * 0.985 + 0.002), BLACK);
    for (const w of [window_, quarter]) trim.add(plate(band([...w, w[0]!, w[1]!], 0.022), -0.004, 0.004).applyMatrix4(sideways(0, 0, s * 1.001)), BLACK);
    // Door: its edge, hinges, handle and grab bars.
    const door: Point[] = [[3.86, 1.19], [4.71, 1.19], [4.755, 1.96], [4.43, 2.69], [3.86, 2.69], [3.86, 1.19]];
    trim.add(plate(band(door, 0.008), -0.002, 0.002).applyMatrix4(sideways(0, 0, s * 1.0005)), BLACK);
    trim.put(box(0.13, 0.03, 0.03, 0.008), CHROME, 3.97, 1.86, s * 1.018);
    for (const y of [1.35, 1.85]) trim.put(box(0.07, 0.05, 0.018, 0.005), colour, 4.74, y, s * 1.006);
    for (const x of [3.82, 3.33]) trim.add(pipe([V(x, 1.35, s * 1.0), V(x, 1.38, s * 1.06), V(x, 2.2, s * 1.06), V(x, 2.23, s * 1.0)], 0.015, 10), CHROME);
    // West-coast mirror on its frame.
    trim.add(pipe([V(4.66, 2.62, s * 0.98), V(4.72, 2.64, s * 1.27), V(4.72, 1.92, s * 1.27), V(4.76, 1.9, s * 0.99)], 0.011, 8), CHROME);
    trim.put(box(0.05, 0.42, 0.2, 0.02), CHROME, 4.7, 2.36, s * 1.27).put(box(0.004, 0.38, 0.17, 0.001), { ...CHROME, colour: "#a9b9c6", rough: 0.02 }, 4.673, 2.36, s * 1.27);
    trim.put(box(0.05, 0.16, 0.2, 0.02), CHROME, 4.7, 2.03, s * 1.27);
    // Corner posts round the edges off.
    solid.add(pipe([V(back + 0.02, 1.14, s * 0.965), V(back + 0.02, 2.78, s * 0.965)], 0.036, 12), colour);
    solid.add(pipe([V(foot, 1.14, s * 0.965), V(foot + 0.035, belt, s * 0.965), V(4.455, 2.75, s * 0.965)], 0.036, 12), colour);
  }
  solid.add(plate([[-0.93, 0], [0.93, 0], [0.93, 0.86], [-0.93, 0.86]], -0.016, 0.016, [pane(1), pane(-1)]).applyMatrix4(shield), colour);
  for (const s of [1, -1]) {
    glass.add(plate(pane(s), -0.002, 0.002).applyMatrix4(shield), BLACK);
    trim.add(plate(band([...pane(s), pane(s)[0]!, pane(s)[1]!], 0.024), 0.012, 0.022).applyMatrix4(shield), BLACK);
    trim.add(pipe([V(0.03, 0.02, s * 0.25), V(0.035, 0.4, s * 0.5), V(0.03, 0.52, s * 0.56)], 0.007, 6).applyMatrix4(shield), BLACK);
  }
  solid.add(plate([[-0.96, 1.14], [0.96, 1.14], [0.96, belt + 0.02], [-0.96, belt + 0.02]], foot + 0.005, foot + 0.04), colour);
  const rear: Point[] = [[-0.55, 2.05], [0.55, 2.05], [0.55, 2.55], [-0.55, 2.55]];
  solid.add(plate([[-0.96, 1.14], [0.96, 1.14], [0.96, 2.78], [-0.96, 2.78]], back - 0.016, back + 0.016, [rear]), colour);
  glass.add(plate(rear, back - 0.002, back + 0.002), BLACK);
  const roof = (x: number, w: number, h: number) => ({ x, loop: [...arc(1, 0, Math.PI, 14).map(([z, y]): Point => [z * w, 2.735 + h * Math.max(0, y) ** 0.42])] });
  solid.add(skin([roof(back - 0.03, 0.9, 0.05), roof(back, 0.99, 0.09), roof(back + 0.16, 1.005, 0.16), roof(3.9, 1.005, 0.2), roof(4.32, 1.005, 0.17), roof(4.47, 0.995, 0.1), roof(4.53, 0.93, 0.04)]), colour);
  solid.put(box(1.52, 0.03, 1.94, 0.006), BLACK, 4.03, 1.15, 0);
  // Visor, horns, marker lights.
  trim.add(plate(band([[-0.97, -0.05], [-0.9, 0.0], [0.9, 0.0], [0.97, -0.05]], 0.008), 0, 0.2).applyMatrix4(place(4.46, 2.71, 0, 0, 0, -0.5).multiply(place(0, 0, 0, 0, 0, 0))), CHROME);
  for (const [i, z] of [-0.8, -0.4, 0, 0.4, 0.8].entries()) trim.put(box(0.09, 0.035, 0.05, 0.012), lampOf("#ff9a24", 0.3), 4.3, 2.935 - 0.05 * (i % 4 === 0 ? 1 : 0), z);
  for (const z of [-0.55, 0.55]) trim.add(turned([[0.36, 0.055], [0.36, 0.06], [0.28, 0.034], [0.1, 0.02], [0, 0.028], [-0.06, 0.028], [-0.06, 0], [0.1, 0.012], [0.28, 0.028]], 24), CHROME, place(3.85, 3.0, z)).put(box(0.03, 0.07, 0.03, 0.004), CHROME, 3.85, 2.95, z);
  // What shows through the glass.
  for (const z of [-0.45, 0.45]) trim.put(box(0.5, 0.14, 0.52, 0.05), matte("#3a3230"), 3.75, 1.62, z).add(box(0.13, 0.78, 0.5, 0.05), matte("#3a3230"), place(3.5, 2.02, z, 0, 0, 0.14)).put(box(0.3, 0.4, 0.34, 0.02), BLACK, 3.75, 1.36, z);
  trim.put(box(0.3, 0.36, 1.86, 0.06), matte("#2b2a29"), 4.62, 1.82, 0);
  trim.add(pipe(Array.from({ length: 25 }, (_, i) => V(0, 0.22 * Math.sin((i / 24) * TAU), 0.22 * Math.cos((i / 24) * TAU))), 0.013, 8), BLACK, place(4.27, 1.98, -0.45, 0, 0, 0.9 - UP)).add(pipe([V(4.27, 1.98, -0.45), V(4.55, 1.75, -0.45)], 0.02, 8), BLACK);
}
export function hood(solid: Piece, trim: Piece, colour: Finish) {
  const loop = (x: number, w: number, top: number, r: number) => ({ x, loop: [[w / 2, 1.1] as Point, ...arc(r, 0, UP, 6, w / 2 - r, top - r), ...arc(r, UP, Math.PI, 6, r - w / 2, top - r), [-w / 2, 1.1] as Point] });
  solid.add(skin([loop(4.83, 1.2, 1.975, 0.16), loop(5.2, 1.17, 1.955, 0.16), loop(5.7, 1.13, 1.915, 0.16), loop(6.12, 1.09, 1.87, 0.16), loop(6.2, 1.08, 1.855, 0.16)]), colour);
  trim.add(pipe([V(4.85, 1.985, 0), V(6.2, 1.865, 0)], 0.01, 8), CHROME);
  // Grille: a bright shell round upright bars.
  const shell = rounded(1.1, 0.94, 0.13, 0, 1.415, 6);
  trim.add(plate(band([...shell, shell[0]!, shell[1]!], 0.05), 6.19, 6.31), CHROME);
  trim.add(plate(rounded(1.06, 0.9, 0.11, 0, 1.415, 6), 6.2, 6.215), BLACK);
  for (let i = -8; i <= 8; i++) trim.add(box(0.03, i === 0 ? 0.88 : 0.87 - Math.max(0, Math.abs(i) - 6) * 0.05, i === 0 ? 0.034 : 0.013, 0.004), CHROME, place(6.262, 1.415, i * 0.059));
  // Louvres and latches down the sides.
  for (const s of [1, -1]) {
    for (let i = 0; i < 9; i++) trim.add(box(0.045, 0.24, 0.02, 0.006), colour, place(5.0 + i * 0.062, 1.5, s * 0.585, 0, s * 0.35));
    // Fenders.
    const centre = V(STEER_X, 0.56, 0);
    const path: Vector3[] = [];
    for (let i = 0; i <= 14; i++) {
      const a = Math.PI * (0.965 - (i / 14) * 0.78);
      path.push(V(centre.x + 0.72 * Math.cos(a), centre.y + 0.7 * Math.sin(a), 0));
    }
    path.push(V(6.08, 0.93, 0), V(6.34, 0.88, 0));
    const wide: Point[] = [[0.54, -0.02], [0.62, 0.0], [0.86, 0.012], [1.06, 0.008], [1.17, -0.008], [1.225, -0.035], [1.24, -0.085], [1.23, -0.085], [1.214, -0.042], [1.165, -0.018], [1.06, -0.003], [0.86, 0.001], [0.62, -0.011], [0.54, -0.031]];
    const loops = path.map((p, i) => {
      const way = path[Math.min(path.length - 1, i + 1)]!.clone().sub(path[Math.max(0, i - 1)]!).normalize();
      const up = V(-way.y, way.x, 0);
      return (s > 0 ? wide : [...wide].reverse()).map(([z, h]) => p.clone().addScaledVector(up, h * 1.0).setZ(s * z));
    });
    solid.add(loft(loops), colour);
    // Lamps, double round, on a bracket beside the grille.
    trim.add(pipe([V(6.17, 1.25, s * 0.54), V(6.2, 1.24, s * 0.95)], 0.018, 10), CHROME);
    for (const z of [0.7, 0.9]) {
      trim.add(turned([[-0.12, 0], [-0.11, 0.05], [-0.04, 0.092], [0.035, 0.1], [0.045, 0.092], [0.03, 0.088], [0.02, 0]], 28), CHROME, place(6.22, 1.25, s * z));
      trim.add(turned([[0.0, 0], [0.0, 0.087], [0.034, 0.08], [0.048, 0.045], [0.052, 0]], 28), lampOf("#f4f1e4", 0.16), place(6.22, 1.25, s * z));
    }
    trim.put(box(0.05, 0.06, 0.12, 0.02), lampOf("#ff8a1c", 0.25), 6.16, 1.4, s * 0.86).put(box(0.03, 0.11, 0.03, 0.005), CHROME, 6.15, 1.33, s * 0.86);
    // Air cleaners beside the cowl.
    trim.frame(place(4.98, 1.9, s * 0.86, 0, 0, UP)).add(turned([[-0.62, 0], [-0.62, 0.12], [-0.58, 0.165], [0.02, 0.165], [0.05, 0.15], [0.12, 0.17], [0.16, 0.17], [0.24, 0.1], [0.26, 0]], 40), CHROME);
    for (const h of [-0.45, -0.15]) trim.add(ring(h, h + 0.03, 0.17, 0.16, 40), STEEL);
    trim.frame().add(pipe([V(4.98, 1.6, s * 0.72), V(4.98, 1.6, s * 0.58)], 0.07, 16), CHROME);
  }
  // Bumper, with its ends swept back, and a plate and hooks.
  const swept: Point[] = [[-1.22, 0.16], [-1.17, 0.05], [-1.02, 0], [1.02, 0], [1.17, 0.05], [1.22, 0.16]];
  trim.add(plate(band(swept, 0.012), 0.44, 0.86).applyMatrix4(place(6.47, 0, 0, 0, 0, UP)), CHROME);
  for (const z of [-0.42, 0.42]) trim.put(box(0.36, 0.14, 0.05, 0.01), FRAME, 6.26, 0.74, z).add(pipe([V(6.44, 0.6, z), V(6.53, 0.6, z), V(6.55, 0.64, z), V(6.52, 0.68, z)], 0.014, 8), STEEL);
  for (const z of [-0.8, 0.8]) trim.add(turned([[0, 0], [0, 0.06], [0.03, 0.055], [0.036, 0]], 24), lampOf("#ffe9b8", 0.15), place(6.476, 0.66, z));
  trim.put(box(0.006, 0.15, 0.3, 0.002), matte("#dfe3e4", 0.4), 6.482, 0.65, 0);
}
export function outfit(p: Piece, slots = true) {
  for (const _ of outfitting(p, slots));
}
/** `outfit` a part at a time: it yields after each side's tank, stack, rack and guards. */
export function* outfitting(p: Piece, slots = true) {
  for (const s of [1, -1]) {
    // Fuel tank with its straps and steps.
    p.add(turned([[2.32, 0], [2.32, 0.27], [2.345, 0.3], [3.755, 0.3], [3.78, 0.27], [3.78, 0]], 48), POLISHED, place(0, 0.73, s * 0.83));
    for (const x of [2.6, 3.5]) p.add(ring(x - 0.03, x + 0.03, 0.306, 0.298, 48), CHROME, place(0, 0.73, s * 0.83)).put(box(0.06, 0.34, 0.12, 0.008), FRAME, x, 0.86, s * 0.48);
    p.add(turned([[0, 0], [0, 0.05], [0.05, 0.05], [0.05, 0]], 20), CHROME, place(2.8, 1.0, s * 0.92, 0, 0, UP));
    for (const [y, z] of [[0.52, 1.17], [0.86, 1.12]] as const) p.put(box(0.6, 0.03, 0.17, 0.006), ALLOY, 4.12, y, s * z).put(box(0.03, 0.42, 0.03, 0.004), ALLOY, 3.85, 0.72, s * 1.1);
    p.put(box(0.62, 0.62, 0.3, 0.02), ALLOY, 4.12, 0.78, s * 0.92);
    // Exhaust stacks with their heat shields.
    p.add(pipe([V(3.4, 0.98, s * 0.62), V(3.14, 1.0, s * 0.8), V(3.12, 1.12, s * 0.86), V(3.12, 1.5, s * 0.86), V(3.12, 3.55, s * 0.86), V(3.1, 3.68, s * 0.86), V(3.02, 3.8, s * 0.86)], 0.0635, 24), CHROME);
    p.frame(place(3.12, 0, s * 0.86, 0, 0, UP));
    p.add(turned([[1.6, 0.075], [1.6, 0.098], [1.64, 0.102], [2.6, 0.102], [2.64, 0.098], [2.64, 0.075]], 32), POLISHED);
    for (let i = 0; slots && i < 11; i++) for (let k = 0; k < 10; k++) p.put(box(0.05, 0.004, 0.018, 0.001), BLACK, 1.72 + i * 0.08, 0.1015 * Math.sin((k / 10) * TAU), 0.1015 * Math.cos((k / 10) * TAU), UP - (k / 10) * TAU);
    p.frame();
    p.put(box(0.1, 0.03, 0.14, 0.005), FRAME, 3.14, 2.2, s * 0.77);
    // Rack behind the cab.
    p.put(box(0.09, 1.95, 0.09, 0.01), ALLOY, 2.9, 2.0, s * 0.98);
    // Splash guards over the drives.
    for (const x of [1.42]) p.add(plate(band(arc(0.63, 0.5, 1.45, 10, -0.66 + 0.02, 0.52).map(([z, y]): Point => [z, y]), 0.006), -0.29, 0.29).applyMatrix4(sideways(x - 0.08, 0, s * HALF_TRACK)), POLISHED);
    p.put(box(0.014, 0.62, 0.6, 0.004), RUBBER, -1.72, 0.66, s * HALF_TRACK).add(pipe([V(-1.5, 0.99, s * 0.4), V(-1.71, 0.99, s * 0.45), V(-1.71, 0.99, s * 1.2)], 0.018, 10), CHROME);
    p.add(turned([[0, 0], [0, 0.052], [0.03, 0.05], [0.034, 0]], 24), lampOf("#d01810", 0.5), place(-1.566, 0.9, s * 0.62, 0, Math.PI));
    yield;
  }
  p.put(box(0.05, 0.05, 1.96, 0.008), ALLOY, 2.9, 2.95, 0).put(box(0.05, 0.05, 1.96, 0.008), ALLOY, 2.9, 1.1, 0);
  p.add(plate([[-0.95, 1.1], [0.95, 1.1], [0.95, 2.92], [-0.95, 2.92]], 2.895, 2.903, [[[-0.5, 1.9], [0.5, 1.9], [0.5, 2.55], [-0.5, 2.55]]]), ALLOY);
  for (let i = 0; i < 9; i++) p.put(box(0.012, 0.65, 0.025, 0.003), ALLOY, 2.9, 2.225, -0.45 + i * 0.1125);
  for (let i = 0; i < 7; i++) p.put(box(0.02, 0.03, 1.9, 0.004), ALLOY, 2.888, 1.25 + i * 0.09, 0);
  p.put(box(1.1, 0.012, 0.84, 0.003), ALLOY, 2.25, 1.028, 0);
  // Fifth wheel: the plate that carries the trailer, cut away behind for the kingpin.
  const slot: Point[] = [...arc(0.46, -UP + 0.42, Math.PI * 1.5 - 0.42, 40), [-0.19, 0.6], [-0.055, 0.2], ...arc(0.032, Math.PI, 0, 8, 0, 0.0), [0.055, 0.2], [0.19, 0.6]].map(([z, y]): Point => [z!, y!]);
  const horse = slot.map(([z, y]): Point => [z, y > 0.45 ? 0.45 : y]);
  p.add(plate(horse, 1.205, 1.235).applyMatrix4(place(HITCH, 0, 0, 0, 0, UP)), { ...BLACK, rough: 0.35 });
  for (const z of [-0.33, 0.33]) p.put(box(0.42, 0.05, 0.12, 0.01), FRAME, HITCH, 1.045, z).put(box(0.2, 0.16, 0.05, 0.02), CAST, HITCH, 1.13, z);
  p.put(bar(-0.36, 0.36, 0.03, 16), STEEL, HITCH, 1.14, 0, 0, UP);
}
export function trailerBody(p: Piece) {
  for (const _ of trailering(p));
}
/** `trailerBody` a part at a time: it yields after each side, after the cross members and after the third bunk. */
export function* trailering(p: Piece) {
  const paintwork = paint("#2a3036");
  for (const s of [1, -1]) {
    const z = s * 0.47;
    const face = (o: Point[], t: number) => plate(o, -z - t, -z + t).applyMatrix4(sideways(0, 0, 0));
    p.add(face([[0.95, 1.275], [0.95, 1.5], [-12, 1.5], [-12, 0.97], [-2.35, 0.97], [-1.85, 1.275]], 0.005), paintwork);
    p.put(box(12.95, 0.016, 0.13, 0.003), paintwork, -5.525, 1.5, z).put(box(2.8, 0.016, 0.13, 0.003), paintwork, -0.45, 1.275, z).put(box(9.65, 0.016, 0.13, 0.003), paintwork, -7.175, 0.97, z);
    p.add(box(0.59, 0.016, 0.13, 0.003), paintwork, place(-2.1, 1.122, z, 0, 0, Math.atan2(0.305, 0.5)));
    // Stiffeners, and the red and white tape the law asks for.
    for (let i = 0; i < 12; i++) p.put(box(0.01, 0.5, 0.055, 0.002), paintwork, -2.9 - i * 0.8, 1.235, z + s * 0.033);
    for (let i = 0; i < 16; i++) p.put(box(0.27, 0.05, 0.003, 0.0005), i % 2 ? matte("#c8201a", 0.35) : matte("#e8e8e6", 0.35), -2.75 - i * 0.6, 1.4, z + s * 0.0075);
    p.put(box(0.16, 0.62, 0.16, 0.01), paintwork, -3.0, 0.92, s * 0.38).put(box(0.1, 0.36, 0.1, 0.008), STEEL, -3.0, 0.55, s * 0.38).put(box(0.3, 0.02, 0.26, 0.004), STEEL, -3.0, 0.37, s * 0.38);
    p.put(box(0.014, 0.55, 0.6, 0.004), RUBBER, -12.25, 0.62, s * HALF_TRACK);
    for (const [i, dz] of [0.62, 0.78, 0.94].entries()) p.add(turned([[0, 0], [0, 0.052], [0.03, 0.05], [0.034, 0]], 24), lampOf(i === 1 ? "#ff7a12" : "#d01810", 0.5), place(-12.13, 1.02, s * dz, 0, Math.PI));
    for (const x of [0.8, -6]) p.put(box(0.06, 0.04, 0.02, 0.004), lampOf("#ff9a24", 0.3), x, 1.44, z + s * 0.012);
    yield;
  }
  p.put(box(0.1, 0.16, 2.44, 0.01), paintwork, -12.07, 1.02, 0).put(box(0.1, 0.1, 2.2, 0.01), paintwork, -12.12, 0.56, 0);
  for (const z of [-0.6, 0.6]) p.put(box(0.06, 0.4, 0.06, 0.005), paintwork, -12.1, 0.78, z);
  p.put(box(1.7, 0.02, 0.96, 0.004), { ...BLACK, rough: 0.4 }, -0.05, 1.262, 0).add(turned([[-0.09, 0], [-0.09, 0.044], [-0.06, 0.044], [-0.055, 0.0355], [-0.03, 0.0355], [-0.025, 0.025], [0, 0.025], [0, 0]], 24).applyMatrix4(place(0, 1.25, 0, 0, 0, UP)), GROUND);
  for (let i = 0; i < 9; i++) p.put(bar(-0.47, 0.47, 0.045, 14), paintwork, -2.7 - i * 1.13, 1.3, 0, 0, UP);
  yield;
  // Bunks: a beam across, a standard at each end, and the gussets that hold it upright.
  for (const [n, x] of [0.4, -2.6, -4.9, -7.2, -9.5, -11.6].entries()) {
    if (n === 3) yield;
    p.put(box(0.15, 0.15, 2.52, 0.008), paintwork, x, 1.583, 0);
    for (let i = 0; i < 12; i++) p.add(turned([[-0.06, 0], [-0.06, 0.012], [0.06, 0.012], [0.06, 0]], 3), STEEL, place(x, 1.656, -1.05 + i * 0.19));
    for (const s of [1, -1]) {
      p.put(box(0.127, 2.44, 0.127, 0.008), paintwork, x, 1.66 + 1.22 - 0.1, s * 1.205);
      p.put(box(0.131, 0.05, 0.131, 0.006), matte("#e8c21c", 0.5), x, 3.9, s * 1.205);
      p.add(plate([[s * 0.62, 1.53], [s * 1.14, 1.53], [s * 1.14, 1.66]], x - 0.09, x - 0.08), paintwork).add(plate([[s * 0.62, 1.53], [s * 1.14, 1.53], [s * 1.14, 1.66]], x + 0.08, x + 0.09), paintwork);
    }
  }
}

/* ---------- Putting it together ---------- */
export interface Kit {
  shop: Workshop;
  scene: Object3D;
  renderer: WebGLRenderer;
  cut: Cutter;
  lift: Lift;
  shifts: (a: number, b: number) => ArrayLike<number>;
  dice: () => number;
  /** Called between parts so that the page stays awake. */
  rest?: () => Promise<void>;
  /** Kilograms of logs the trailer holds when full. */
  full: number;
  bark: number;
}
export type Truck = Awaited<ReturnType<typeof truck>>;

export async function truck({ shop, scene, renderer, cut, lift, shifts, dice, rest, full, bark: fine }: Kit) {
  const root = shop.group(scene);
  /** A body that lifts, pitches and leans about a point, while its parts are placed by where they stand at rest. */
  const sprung = (at: Vector3) => {
    const outer = shop.group(root, at.x, at.y, at.z);
    return { outer, inner: shop.group(outer, -at.x, -at.y, -at.z) };
  };
  const chassis = sprung(PIVOT);
  const colour = paint("#5f1210");

  const [right, left, both] = [new Piece(), new Piece(), new Piece()];
  frameRails(right, left, both);
  // The frame and its fittings made a task of up to 152 ms, 93 of it the fittings, at phone size with the processor
  // slowed four times.
  await rest?.();
  for (const _ of outfitting(both)) await rest?.();
  await rest?.();
  const body = new Piece();
  const [glass, trim] = [new Piece(), new Piece()];
  cab(body, glass, trim, colour);
  hood(body, trim, colour);
  await rest?.();
  shop.add(chassis.inner, left);
  shop.add(chassis.inner, right, { coat: "ghost" });
  shop.add(chassis.inner, both, { coat: "ghost" });
  shop.add(chassis.inner, body, { coat: "ghost", order: 21 });
  shop.add(chassis.inner, trim, { coat: "ghost", order: 22 });
  shop.add(chassis.inner, glass, { coat: "glass", order: 23 });
  const radiator = new Piece();
  radiator.put(box(0.06, 0.86, 0.96, 0.006), BLACK, 6.13, 1.4, 0);
  for (let i = 0; i < 46; i++) radiator.put(box(0.066, 0.84, 0.0035, 0.0006), ALLOY, 6.13, 1.4, -0.46 + i * 0.0204);
  for (const y of [0.95, 1.85]) radiator.put(box(0.1, 0.08, 1.0, 0.02), ALLOY, 6.13, y, 0);
  radiator.add(pipe([V(6.1, 1.8, 0.3), V(5.95, 1.83, 0.26), V(5.7, 1.58, 0.1)], 0.032, 12), BLACK);
  shop.add(chassis.inner, radiator, { open: 0.5 });
  await rest?.();
  const motor = await engine(shop, chassis.inner, cut, lift, rest);
  await rest?.();
  const box_ = await gearbox(shop, chassis.inner, cut, shifts, rest);
  await rest?.();
  const axles = await drives(shop, root, cut, rest);
  await rest?.();

  /* Steer axle, its springs and its wheels. */
  const steerHome = shop.group(root, STEER_X, TIRE, 0);
  const beam = new Piece();
  const drop = [[-0.86, 0.02], [-0.72, 0.0], [-0.6, -0.055], [-0.45, -0.075], [0.45, -0.075], [0.6, -0.055], [0.72, 0], [0.86, 0.02]] as const;
  for (const [dy, w, h] of [[0.04, 0.11, 0.018], [0, 0.022, 0.08], [-0.04, 0.11, 0.018]] as const)
    beam.add(loft(drop.map(([z, y]) => [[w / 2, h / 2], [-w / 2, h / 2], [-w / 2, -h / 2], [w / 2, -h / 2]].map(([x, u]) => V(x!, y + dy + u!, z)))), CAST);
  for (const s of [1, -1]) beam.put(box(0.13, 0.03, 0.12, 0.008), CAST, 0, -0.018, s * 0.425).add(ring(-0.09, 0.09, 0.05, 0.02, 24), CAST, place(0, 0.02, s * 0.86, 0, 0, UP));
  shop.add(steerHome, beam);
  const rod_ = new Piece().put(bar(-0.8, 0.8, 0.02, 14), STEEL, -0.24, -0.05, 0, 0, UP);
  shop.add(steerHome, rod_);
  const knuckles = [1, -1].map((s) => {
    const g = shop.group(steerHome, 0, 0.0, s * 0.86);
    const p = new Piece();
    p.put(box(0.12, 0.24, 0.07, 0.015), CAST, 0, 0.0, s * 0.045).add(ring(0.075, 0.09, 0.2, 0.05, 40), BLACK, place(0, 0, 0, 0, (-s * UP))).put(bar(0.06, 0.16, 0.04, 20), GROUND, 0, 0, 0, 0, -s * UP);
    p.add(pipe([V(0, -0.05, s * 0.03), V(-0.14, -0.06, 0), V(-0.24, -0.05, -s * 0.06)], 0.022, 10), CAST);
    shop.add(g, p);
    return g;
  });
  // Each tire, and each pair of wheel shapes, in a turn of its own: the lugged one alone is 184 tread blocks.
  await rest?.();
  const slick = tire(false);
  await rest?.();
  const lugged = tire(true);
  await rest?.();
  const smeared = tire(true, true);
  await rest?.();
  const single = (swept: boolean) => {
    const p = new Piece();
    wheel(p, 0, 0.055, 0.14, swept);
    drum(p, -0.16, -0.0);
    return p.build();
  };
  const pair = (swept: boolean) => {
    const dual = new Piece();
    wheel(dual, 0.165, -0.142, 0.17, swept);
    dual.add(turned([[-0.283, 0.33], [-0.277, 0.334], [-0.265, 0.314], [-0.05, 0.305], [-0.053, 0.334], [-0.047, 0.33], [-0.06, 0.293], [-0.27, 0.293]], 48), POLISHED);
    drum(dual, -0.24, -0.0);
    return dual.build();
  };
  const frontShape = [single(false), single(true)] as const;
  await rest?.();
  const dualShape = [pair(false), pair(true)] as const;
  await rest?.();
  interface Wheel {
    spin: Group;
    name: string;
    way: number;
    axle: number;
    tires: { made: Made; out: number }[];
    /** What shows while it turns slowly, and what shows once it is a blur. */
    sharp: Object3D[];
    swept: Made[];
    hub: Object3D;
  }
  const wheels: Wheel[] = [];
  const mount = (hub: Object3D, s: number, name: string, axle: number, [rim, blur]: readonly [BufferGeometry, BufferGeometry], [tread, smear]: readonly [BufferGeometry, BufferGeometry], outs: number[]) => {
    const face = shop.group(hub);
    face.rotation.y = -s * UP;
    const spin = shop.group(face);
    const sharp: Object3D[] = [shop.add(spin, rim).mesh];
    const swept = [shop.add(spin, blur, { coat: "swept" })];
    const tires = outs.flatMap((out) =>
      (tread === smear ? [tread] : [tread, smear]).map((g, i) => {
        const made = shop.add(spin, g, { coat: "swept" });
        made.mesh.position.x = out;
        if (i) swept.push(made);
        else if (tread !== smear) sharp.push(made.mesh);
        return { made, out };
      }),
    );
    wheels.push({ spin, name, way: s, axle, hub, tires, sharp, swept });
  };
  knuckles.forEach((g, i) => mount(shop.group(g, 0, 0, (i ? -1 : 1) * 0.17), i ? -1 : 1, `front${i ? 0 : 1}`, 0, frontShape, [slick, slick], [0]));
  await rest?.();
  for (const [a, h] of axles.homes.entries()) {
    for (const s of [1, -1]) mount(shop.group(h, 0, 0, s * HALF_TRACK), s, `drive${s > 0 ? 1 : 0}`, a + 1, dualShape, [lugged, smeared], [0.165, -0.165]);
    await rest?.();
  }

  /* Springs. The leaves bend between the frame and the axle, and the air bags squash. */
  const leaf = (long: number, y: number, thick = 0.018, w = 0.09) => {
    const n = 18;
    return skin(Array.from({ length: n + 1 }, (_, i) => ({ x: -long + (2 * long * i) / n, loop: [[w / 2, y + thick / 2], [-w / 2, y + thick / 2], [-w / 2, y - thick / 2], [w / 2, y - thick / 2]] as Point[] })));
  };
  const pack = (longs: number[], half: number) => {
    const p = new Piece();
    longs.forEach((l, i) => p.add(leaf(l, -i * 0.021), STEEL));
    void half;
    return p.build();
  };
  const steerPack = pack([0.66, 0.6, 0.4], 0.66);
  const leaves = [1, -1].map((s) => {
    const made = shop.add(chassis.inner, steerPack, { open: 0.7 });
    made.mesh.position.set(STEER_X, 0.7, s * 0.425);
    const p = new Piece();
    p.put(box(0.1, 0.2, 0.1, 0.01), CAST, STEER_X + 0.66, 0.77, s * 0.425).add(pipe([V(STEER_X - 0.66, 0.7, s * 0.425), V(STEER_X - 0.72, 0.8, s * 0.425)], 0.024, 10), CAST);
    shop.add(chassis.inner, p);
    return made;
  });
  const clamps = [1, -1].map((s) => {
    const p = new Piece();
    for (const x of [-0.055, 0.055]) p.add(pipe([V(x, -0.05, s * 0.425 - 0.055), V(x, 0.1, s * 0.425 - 0.055), V(x, 0.1, s * 0.425 + 0.055), V(x, -0.05, s * 0.425 + 0.055)], 0.009, 8), STEEL);
    p.put(box(0.13, 0.03, 0.11, 0.004), CAST, 0, 0.015, s * 0.425);
    return shop.add(steerHome, p);
  });
  void clamps;
  await rest?.();
  const bagShape = new Piece()
    .frame(place(0, 0, 0, 0, 0, UP))
    .add(turned([[0, 0.02], [0, 0.085], [0.06, 0.1], [0.2, 0.128], [0.4, 0.135], [0.5, 0.118], [0.6, 0.135], [0.8, 0.13], [0.95, 0.1], [1, 0.09], [1, 0.02]], 32), RUBBER)
    .build();
  const arm = new Piece();
  arm.add(skin([[-0.42, 0.05, 0.1], [-0.3, 0.05, 0.12], [-0.05, 0.1, 0.1], [0.1, 0.1, 0.1], [0.45, 0.06, 0.09], [0.5, 0.05, 0.08]].map(([x, h, w]) => ({ x: x!, loop: rounded(w!, h!, 0.012, 0, 0, 2) }))), CAST);
  const armShape = arm.build();
  const hangers = new Piece();
  const bags = [0.66, -0.66].flatMap((x, a) =>
    [1, -1].map((s) => {
      hangers.put(box(0.14, 0.24, 0.1, 0.012), CAST, x + 0.5, 0.72, s * 0.425);
      hangers.put(box(0.24, 0.02, 0.2, 0.004), CAST, x - 0.4, 0.745, s * 0.46);
      const g = shop.group(chassis.inner, x + 0.5, 0.635, s * 0.44);
      const swing = shop.add(g, armShape, { open: 0.6 }).mesh;
      swing.position.x = -0.5;
      const bag = shop.add(chassis.inner, bagShape, { open: 0.6 }).mesh;
      return { g, bag, axle: a + 1, x, s };
    }),
  );
  shop.add(chassis.inner, hangers);
  await rest?.();
  const shocks = [
    ...[1, -1].map((s) => ({ top: V(STEER_X - 0.12, 0.98, s * 0.52), foot: V(STEER_X - 0.1, 0.48, s * 0.56), axle: 0 })),
    ...[0.66, -0.66].flatMap((x, a) => [1, -1].map((s) => ({ top: V(x + 0.16, 0.95, s * 0.53), foot: V(x + 0.12, 0.47, s * 0.55), axle: a + 1 }))),
  ];
  const [can, stem] = [
    new Piece().frame(place(0, 0, 0, 0, 0, UP)).add(turned([[-0.3, 0], [-0.3, 0.036], [0, 0.036], [0.01, 0.02], [0.01, 0]], 20), BLACK).build(),
    new Piece().frame(place(0, 0, 0, 0, 0, UP)).add(turned([[0, 0], [0, 0.03], [0.24, 0.03], [0.25, 0.01], [0.42, 0.01], [0.42, 0]], 20), CHROME).build(),
  ];
  const damper = shocks.map((k) => ({ ...k, can: shop.add(chassis.inner, can, { open: 0.6 }).mesh, stem: shop.add(chassis.inner, stem, { open: 0.6 }).mesh }));
  await rest?.();

  /* The trailer turns about its kingpin. Its axles follow the road, and its body rides on them. */
  const pin = shop.group(root, HITCH, 0, 0);
  const hinge = shop.group(pin, 0, PLATE, 0);
  const tilting = shop.group(hinge, 0, -PLATE, 0);
  const steel = new Piece();
  // The body took 85 ms of a 128 ms task at phone size with the processor slowed four times.
  for (const _ of trailering(steel)) await rest?.();
  await rest?.();
  shop.add(tilting, steel);
  await rest?.();
  const trailerHomes = TRAILER.map((x, a) => {
    const h = shop.group(pin, x, TIRE, 0);
    const p = new Piece().put(bar(-0.95, 0.95, 0.0635, 24), FRAME, 0, 0, 0, 0, UP);
    for (const s of [1, -1]) {
      p.put(ring(0.655, 0.672, 0.19, 0.05, 40), BLACK, 0, 0, 0, 0, -s * UP).put(box(0.15, 0.05, 0.1, 0.008), CAST, 0, 0.075, s * 0.47);
      p.frame(place(0.22, 0.05, s * 0.52, 0, 0, 0.2)).add(turned([[-0.09, 0], [-0.09, 0.06], [-0.02, 0.078], [0.02, 0.078], [0.085, 0.06], [0.085, 0]], 28), BLACK).frame();
      for (const x0 of [-0.05, 0.05]) p.add(pipe([V(x0, -0.07, s * 0.42), V(x0, 0.16, s * 0.42), V(x0, 0.16, s * 0.52), V(x0, -0.07, s * 0.52)], 0.009, 8), STEEL);
    }
    shop.add(h, p);
    for (const s of [1, -1]) mount(shop.group(h, 0, 0, s * HALF_TRACK), s, `towed${s > 0 ? 1 : 0}`, a + 3, dualShape, [slick, slick], [0.165, -0.165]);
    return h;
  });
  const trailerPack = pack([0.5, 0.46, 0.4, 0.34, 0.26], 0.5);
  const trailerLeaves = TRAILER.flatMap((x, a) =>
    [1, -1].map((s) => {
      const made = shop.add(tilting, trailerPack, { open: 0.6 });
      made.mesh.position.set(x, 0.74, s * 0.47);
      return { made, a, x };
    }),
  );
  const feet = new Piece();
  for (const s of [1, -1]) {
    for (const x of [TRAILER[0] + 0.56, TRAILER[1] - 0.56]) feet.put(box(0.12, 0.3, 0.11, 0.012), CAST, x, 0.83, s * 0.47);
    // The balance beam between the axles shares the load between their springs.
    feet.put(box(0.16, 0.24, 0.12, 0.012), CAST, (TRAILER[0] + TRAILER[1]) / 2, 0.86, s * 0.47).put(box(0.34, 0.07, 0.09, 0.02), CAST, (TRAILER[0] + TRAILER[1]) / 2, 0.76, s * 0.47);
  }
  shop.add(tilting, feet);

  /* The logs. */
  const logs = await pace(stack(full, dice), 12);
  const sides = fine > 512 ? 26 : 14;
  const { g: logShape, size } = logMesh(logs, sides, 10);
  // Baking the bark builds two programs and draws with them: a turn for each.
  await rest?.();
  const skins = rest ? await pace(bakingBark(renderer, fine), 0, rest) : bakeBark(renderer, fine);
  await rest?.();
  const logLook = { ...shop.shared, barkColour: { value: skins.colour }, barkFacing: { value: skins.facing }, open: { value: 0.75 } };
  const logMaterial = new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: LOG_V, fragmentShader: LOG_F, uniforms: logLook, blending: NoBlending });
  const load = new Mesh(logShape, logMaterial);
  load.position.set(LOGS_AT, DECK, 0);
  load.frustumCulled = false;
  tilting.add(load);
  shop.also(load);
  /** Binders over the load, drawn tight across whatever logs are there. */
  const straps = [-0.9, -3.8, -8.4].map((x) => ({ x, mesh: undefined as Mesh | undefined }));
  let count = -1;
  const pile = (mass: number) => {
    let [n, sum] = [0, 0];
    while (n < logs.length && sum + logs[n]!.mass / 2 < mass) sum += logs[n++]!.mass;
    if (n === count) return sum;
    count = n;
    logShape.setDrawRange(0, n * size);
    for (const s of straps) {
      if (s.mesh) shop.drop(s.mesh);
      s.mesh = undefined;
      const t = (LOGS_AT + LONG / 2 - s.x) / LONG;
      const rim = logs.slice(0, n).flatMap((l) => Array.from({ length: 12 }, (_, k): Point => {
        const r = radius(l, t) * 1.05 + 0.008;
        return [l.ends[0][0] + (l.ends[1][0] - l.ends[0][0]) * t + r * Math.cos((k / 12) * TAU), DECK + l.ends[0][1] + (l.ends[1][1] - l.ends[0][1]) * t + r * Math.sin((k / 12) * TAU)];
      }));
      if (rim.length < 40) continue;
      // The tight line over the top: the upper side of the shape that wraps them all.
      const line = [[-1.16, 1.5], ...rim, [1.16, 1.5]].map(([z, y]): Point => [z!, y!]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
      const over: Point[] = [];
      for (const q of line) {
        while (over.length > 1) {
          const [a, b] = [over[over.length - 2]!, over[over.length - 1]!];
          if ((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) < 0) break;
          over.pop();
        }
        over.push(q);
      }
      if (over.length > 2) s.mesh = shop.add(tilting, new Piece().add(plate(band(over, 0.005), s.x - 0.05, s.x + 0.05), matte("#d9a21b", 0.7))).mesh;
    }
    return sum;
  };
  pile(full);

  /* Air and light lines from the cab to the trailer, which sag and stretch as it turns. */
  const hoses = [["#b01818", -0.16], ["#1d3f9a", 0.0], ["#202020", 0.16]] as const;
  const made = hoses.map(([c, z]) => {
    const p = new Piece();
    p.add(pipe(Array.from({ length: 120 }, (_, i) => {
      const t = i / 119;
      const a = t * TAU * 15;
      const on = Math.min(1, Math.min(t, 1 - t) * 12);
      return V(2.86 - 1.42 * t, 1.75 - 0.22 * t - 0.34 * Math.sin(Math.PI * t) + 0.045 * on * Math.sin(a), z + 0.045 * on * Math.cos(a));
    }), 0.007, 6), matte(c, 0.4));
    return shop.add(chassis.inner, p, { casts: false });
  });
  void made;

  const joint = new Matrix4();
  const lean = new Euler();
  const press = new Vector4();
  const at = new Vector3();
  let shown = -1;
  /** Whether the wheels were last posed sharp, or swept round by the shutter. */
  let sharp: boolean | undefined;
  return {
    root,
    logs: () => ({ count, full: logs.length }),
    pile,
    /** Hides what nobody can see while the bodywork is solid. */
    fade(share: number) {
      const inside = share > 0.02;
      if (inside !== (shown > 0)) {
        shown = inside ? 1 : 0;
        motor.inside.visible = box_.inside.visible = inside;
        axles.insides.forEach((g) => (g.visible = inside));
      }
      shop.fade(share);
    },
    /** `slope` is how steeply the ground under the truck climbs. */
    /** `shutter` is how many seconds of driving each picture takes in. */
    pose(read: Read, slope: number, shutter = 0) {
      root.rotation.z = Math.atan(slope);
      chassis.outer.position.y = PIVOT.y + read("lift");
      chassis.outer.rotation.copy(lean.set(read("lean"), 0, read("pitch"), "ZYX"));
      const high = (x: number) => read("lift") + read("pitch") * (x - PIVOT.x);
      motor.pose(read);
      box_.pose(read);
      chassis.outer.updateMatrix();
      chassis.inner.updateMatrix();
      joint.makeTranslation(OUTPUT_X, CRANK_Y, 0).premultiply(chassis.inner.matrix).premultiply(chassis.outer.matrix);
      axles.pose(read, joint);

      steerHome.position.y = TIRE + read("axle0");
      knuckles.forEach((g, i) => {
        // The inner wheel turns a little tighter, so both roll about one centre (Ackermann).
        const s = read("steer");
        const r = s ? STEER_X / Math.tan(s) : 1e9;
        g.rotation.y = Math.atan(STEER_X / (r + (i ? -1 : 1) * 1.03));
      });
      leaves.forEach((m) => m.uniforms.bow.value.set(read("axle0") - high(STEER_X) - 0.085, 0.66, 0, 0));
      for (const b of bags) {
        const sink = read(`axle${b.axle}`) - high(b.x);
        b.g.rotation.z = Math.atan2(0.635 - 0.6 - sink, 0.5);
        const foot = 0.635 - Math.sin(b.g.rotation.z) * 0.9 + 0.025;
        b.bag.position.set(b.x - 0.4, foot, b.s * 0.46);
        b.bag.scale.y = Math.max(0.05, 0.737 - foot);
      }
      for (const d of damper) {
        at.copy(d.foot);
        at.y += read(`axle${d.axle}`) - high(d.top.x);
        const way = d.top.clone().sub(at);
        const turn = Math.atan2(way.z, way.y);
        d.can.position.copy(d.top);
        d.stem.position.copy(at);
        d.can.rotation.x = d.stem.rotation.x = turn;
      }

      pin.position.y = 0;
      pin.rotation.y = -read("hitch");
      hinge.position.y = PLATE + high(HITCH);
      hinge.rotation.copy(lean.set(read("sway"), 0, read("tilt"), "ZYX"));
      trailerHomes.forEach((h, a) => (h.position.y = TIRE + read(`axle${a + 3}`)));
      for (const l of trailerLeaves) l.made.uniforms.bow.value.set(read(`axle${l.a + 3}`) - high(HITCH) - read("tilt") * l.x - 0.09, 0.54, 0, 0);

      root.updateMatrixWorld(true);
      const sweep = (Math.abs(read("speed")) / ROLLS) * shutter;
      const now = sweep < 0.06;
      for (const w of wheels) {
        w.spin.rotation.x = -w.way * read(w.name);
        for (const s of w.sharp) s.visible = now;
        for (const s of w.swept) s.mesh.visible = !now;
        for (const s of [...w.swept, ...w.tires.map((t) => t.made)]) s.uniforms.sweep.value = sweep;
        for (const { made, out } of w.tires) {
          // The road under this tire, and how far the tire is pressed into it.
          at.set(0, 0, w.way * out);
          w.hub.localToWorld(at);
          const under = read(`ground${w.axle}`) + slope * at.x;
          press.set(under - slope * at.x, slope, at.z, Math.max(0.001, 0.552 - (at.y - under)));
          made.uniforms.press.value.copy(press);
        }
      }
      // The sun sees only the wheels on show. Left to `fade`, which comes before this in a picture, it saw the other
      // wheels in the first picture after a change: the only picture of a still with motion turned off.
      if (now !== sharp) {
        sharp = now;
        shop.fade(shop.ghost.value);
      }
    },
    dispose() {
      logShape.dispose();
      logMaterial.dispose();
      skins.dispose();
    },
  };
}
