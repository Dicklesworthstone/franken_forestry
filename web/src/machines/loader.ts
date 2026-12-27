/**
 * A knuckleboom log loader on its stand.
 *
 * Outlines and pins were measured from a 15-tonne loader's side view and data sheet: 9.75 m of reach, a 165 mm hoist
 * cylinder and a 140 mm stick cylinder, both under the boom, a 1,190 mm swing bearing with teeth on the inside, and four
 * stabilizers on a 3.8 by 4.65 m base. Rust holds the same pins, so a rod is as long here as the oil has pushed it there.
 * x points along the boom at rest, y up and z to the operator's right, from the ground under the bearing.
 */
import { type Group, type Object3D, type Vector3 } from "three";
import type { Read } from "./engine";
import type { Made, Workshop } from "./metal";
import {
  ALLOY, band, bar, BLACK, BRASS, bolt, box, CAST, CHROME, circle, cutFaces, gear, GROUND, paint, Piece, pipe, place, plate, ring, rounded, seenFrom, skin, STEEL, turned, V,
  type Cutter, type Finish, type Point,
} from "./parts";

const TAU = Math.PI * 2;
const UP = Math.PI / 2;

/* The same pins as loader.rs. */
export const FOOT: Point = [0.64, 3.16];
const HOIST_LOW: Point = [0.76, 2.28];
export const BOOM = 4.77;
const HOIST_HIGH: Point = [1.93, -0.45];
const STICK_LOW: Point = [2.49, -0.43];
export const STICK = 4.42;
const STICK_HIGH: Point = [0.685, -0.11];
const HANGER = 0.34;
const ROTATOR = 0.36;
const HINGE = 0.42;
const JAW_HIGH: Point = [0.33, 0.37];
const JAW_LOW: Point = [0.63, -0.18];
const JAW: Point[] = [[0.08, -0.161], [0.312, -0.2245], [0.549, -0.375], [0.6665, -0.54], [0.7247, -0.835], [0.7757, -0.832], [0.848, -0.584], [0.795, -0.253], [0.367, 0.115]];
const TINES = [0.2, 0.07] as const;
/** Swing bearing: module, and teeth of the pinion and the ring, with their profile shift. */
const SLEW = { module: 0.01, pinion: 15, ring: 104, shift: 0.5, thin: 1e-4 };
const APART = (SLEW.module * (SLEW.ring - SLEW.pinion)) / 2;
/** Where the swing gearbox stands on the upper works, as an angle round the bearing. */
const DRIVE = 2.625;
/** Sun, planet and ring teeth of the two planetary stages, their module, and where they stand. */
const STAGES = [
  { sun: 21, planet: 24, ring: 69, module: 0.003, y: 2.8, wide: 0.05 },
  { sun: 18, planet: 21, ring: 60, module: 0.0045, y: 2.68, wide: 0.07 },
] as const;

const matte = (colour: string, rough = 0.8): Finish => ({ colour, rough, metal: 0 });
const BODY = paint("#c98509");
const ARM = paint("#c98509");
const DARK = paint("#23272a");
const OIL: Finish = { colour: "#b5680c", rough: 0.12, metal: 0 };
const HOSE = matte("#141516", 0.55);
const SEAL = matte("#1b4f86", 0.5);

/** A plate that stands in the plane of the boom, from one z to another. */
const side = (o: Point[], z0: number, z1: number, holes: Point[][] = [], soft?: number) => plate(o, -z1, -z0, holes, soft).applyMatrix4(place(0, 0, 0, 0, UP));
/** A strip of plate along a line in the plane of the boom, this thick and this wide. */
const strip = (line: Point[], thick: number, z0: number, z1: number) => side(band(line, thick), z0, z1, [], 0.6);
/** A round part about an upright line, and one that lies across the machine. */
const upright = (x: number, y: number, z: number) => place(x, y, z, 0, 0, UP);
const across = (x: number, y: number, z = 0) => place(x, y, z, 0, UP);
const pin = (p: Piece, x: number, y: number, half: number, r: number, f: Finish = GROUND) => {
  p.add(bar(-half, half, r, 28), f, across(x, y));
  for (const s of [1, -1]) p.add(turned([[0, 0], [0, r * 1.45], [0.012, r * 1.45], [0.014, 0]], 28), STEEL, place(x, y, s * half, 0, -s * UP)).add(bolt(0.011), STEEL, place(x + r * 0.6, y, s * (half + 0.012), 0, -s * UP));
};
/** Rounds the corners of an outline by cutting them, keeping the ones listed. */
const soften = (o: Point[], keep: number[] = [], times = 2) => {
  let now = o.map((p, i) => ({ p, hard: keep.includes(i) }));
  for (let k = 0; k < times; k++)
    now = now.flatMap(({ p, hard }, i): { p: Point; hard: boolean }[] => {
      if (hard) return [{ p, hard }];
      const [a, b] = [now[(i + now.length - 1) % now.length]!.p, now[(i + 1) % now.length]!.p];
      const at = (q: Point): Point => [p[0] + (q[0] - p[0]) * 0.22, p[1] + (q[1] - p[1]) * 0.22];
      return [{ p: at(a), hard: false }, { p: at(b), hard: false }];
    });
  return now.map((n) => n.p);
};
const spun = (tooth: Point[], teeth: number): Point[] =>
  Array.from({ length: teeth }, (_, k) => {
    const [c, s] = [Math.cos((k / teeth) * TAU), Math.sin((k / teeth) * TAU)];
    return tooth.map(([x, y]) => [x * c - y * s, x * s + y * c] as Point);
  }).flat();
/** A ring with teeth on the inside. A gap between teeth points along +z. */
const toothed = (gap: Point[], teeth: number, x0: number, x1: number, outer: number) => plate(circle(outer, 96), x0, x1, [spun(gap, teeth)]);

/* ---------- Hydraulic cylinders ---------- */

interface Size {
  bore: number;
  rod: number;
  /** Pin to pin when closed, and how far it opens. */
  closed: number;
  stroke: number;
  /** Half the width of the eyes the pins go through. */
  eye: number;
}
/** A cylinder and its rod. The barrel can be shown whole, or with a third of it cut away to show the piston and the oil. */
async function ram(
  shop: Shop,
  parent: Object3D,
  { bore, rod, closed, stroke, eye }: Size,
  coat: Finish,
  whole = true,
  far = false,
  rest?: () => Promise<void>,
) {
  const [barrel, sliding] = [shop.group(parent), shop.group(parent)];
  const r = bore / 2;
  const wall = r + 0.012 + bore * 0.03;
  const head = bore * 0.62;
  const end = closed - 0.1;
  const start = 0.075 + bore * 0.12;
  /** Where the piston's back face is when closed, from the lower pin. */
  const seat = start + 0.03;
  const thick = Math.min(0.09, bore * 0.5);
  const eyes = (p: Piece, x: number, way: number) =>
    p.add(ring(-eye, eye, head, rod * 0.42, 36), coat, across(x, 0)).add(ring(-eye - 0.004, eye + 0.004, rod * 0.5, rod * 0.4, 28), BRASS, across(x, 0)).put(box(head * 0.9, head * 1.35, eye * 1.7, 0.012), coat, x + way * head * 0.75, 0, 0);
  const plain = new Piece();
  const tube: Point[] = [[start - 0.02, 0], [start - 0.02, wall], [end - 0.075, wall], [end - 0.075, wall + 0.012], [end, wall + 0.012], [end, rod / 2 + 0.008], [end - 0.06, rod / 2 + 0.002], [end - 0.06, r], [start, r], [start, 0]];
  eyes(plain, 0, 1);
  plain.add(turned(tube, 44), coat);
  // Gland bolts, the ports at both ends and the hard line that feeds the far one.
  for (let i = 0; i < 8; i++) plain.add(bolt(0.008), STEEL, place(end, (wall - 0.004) * Math.sin((i / 8) * TAU + 0.4), (wall - 0.004) * Math.cos((i / 8) * TAU + 0.4)));
  const ports = (p: Piece) => {
    for (const x of [start + 0.06, end - 0.13]) p.add(ring(0, 0.04, 0.024, 0.01, 18), STEEL, place(x, wall - 0.006, 0, 0, 0, UP));
    p.add(pipe([V(end - 0.13, wall + 0.03, 0), V(end - 0.2, wall + 0.045, 0), V(end - 0.3, wall + 0.03, 0.012), V(start + 0.2, wall + 0.03, 0.012), V(start + 0.12, wall + 0.05, 0.03)], 0.0105, 10), STEEL);
    p.put(box(0.05, 0.02, 0.05, 0.004), STEEL, (start + end) / 2, wall + 0.012, 0.012);
  };
  ports(plain);
  const solid = whole ? shop.add(barrel, plain) : undefined;
  // A turn for the barrel, the rod, the barrel opened and the piston: one cylinder took 55 to 125 ms in one at phone size
  // with the processor slowed four times.
  await rest?.();

  /* Rod and the far eye. The group's origin is the far pin. */
  const inner = new Piece();
  const back = -(closed - seat);
  inner.add(turned([[back, 0], [back, rod / 2 - 0.004], [back + 0.004, rod / 2], [-head * 0.95, rod / 2], [-head * 0.95, 0]], 36), CHROME);
  eyes(inner, 0, -1);
  shop.add(sliding, inner);
  await rest?.();
  const stand = (a: Point, b: Point, z = 0) => {
    const way = Math.atan2(b[1] - a[1], b[0] - a[0]);
    barrel.position.set(a[0], a[1], z);
    sliding.position.set(b[0], b[1], z);
    barrel.rotation.z = sliding.rotation.z = way;
    return Math.hypot(b[0] - a[0], b[1] - a[1]);
  };
  if (far) return { barrel, set: (a: Point, b: Point, _oil: Point, z = 0) => void stand(a, b, z), reveal(_on: boolean) {} };

  /* The same barrel, opened toward the camera's side. */
  const window: [number, number] = [0.62 * Math.PI, 1.72 * Math.PI];
  const [from, to] = [window[1] - TAU, window[0]];
  const cutaway = shop.group(barrel);
  const open = new Piece();
  eyes(open, 0, 1);
  open.add(turned(tube, 44, from, to), coat).add(cutFaces(tube, from, to), { colour: "#b23a24", rough: 0.55, metal: 0 });
  ports(open);
  shop.add(cutaway, open);
  const block = (outline: Point[]) => {
    const p = new Piece();
    p.add(turned(outline, 36, from, to), OIL).add(cutFaces(outline, from, to), OIL);
    return shop.add(cutaway, p, { casts: false, open: 0.8 });
  };
  const oils = [block([[0, 0], [0, r - 0.001], [1, r - 0.001], [1, 0]]), block([[0, rod / 2 + 0.001], [0, r - 0.001], [1, r - 0.001], [1, rod / 2 + 0.001]])];
  cutaway.visible = !whole;
  await rest?.();

  /* The piston with its seals. */
  const piston = new Piece();
  const lands = [0.12, 0.34, 0.56, 0.78];
  piston.add(turned([[back, 0], [back, r - 0.003], [back + thick, r - 0.003], [back + thick, 0]], 44), ALLOY).add(turned([[back - 0.022, 0], [back - 0.022, rod * 0.36], [back, rod * 0.36], [back, 0]], 6), STEEL);
  for (const [i, t] of lands.entries()) piston.add(ring(back + thick * t - thick * 0.06, back + thick * t + thick * 0.06, r - 0.0008, r - 0.02, 44, 0.001), i % 3 ? SEAL : BLACK);
  const slug = shop.add(sliding, piston, { open: 0.8 });
  slug.mesh.visible = !whole;

  return {
    barrel,
    /** Puts the cylinder between two points in the parent's plane of the boom. `oil` is the pressure on both sides, in pascals. */
    set(a: Point, b: Point, oil: Point, z = 0) {
      const long = stand(a, b, z);
      const face = long - closed + seat;
      const [low, high] = [oils[0]!, oils[1]!];
      low.mesh.position.x = start;
      low.mesh.scale.x = Math.max(0.001, face - start);
      high.mesh.position.x = face + thick;
      high.mesh.scale.x = Math.max(0.001, end - 0.06 - face - thick);
      low.uniforms.heat.value = 0.34 * Math.min(1.2, oil[0] / 28e6);
      high.uniforms.heat.value = 0.34 * Math.min(1.2, oil[1] / 28e6);
      return stroke;
    },
    /** Shows the inside. */
    reveal(on: boolean) {
      if (solid) solid.mesh.visible = !on;
      cutaway.visible = slug.mesh.visible = on || !whole;
    },
  };
}

/* ---------- The stand ---------- */

async function stand(p: Piece, rest: () => Promise<void>) {
  // Two deep rails and a deck.
  for (const s of [1, -1]) p.put(box(4.1, 0.42, 0.14, 0.015), DARK, 0, 1.66, s * 0.62);
  p.put(box(3.9, 0.02, 1.3, 0.004), DARK, 0, 1.88, 0).put(box(3.9, 0.016, 1.3, 0.004), DARK, 0, 1.47, 0);
  for (let i = 0; i < 30; i++) for (const s of [1, -1]) p.put(box(0.05, 0.006, 0.02, 0.001), STEEL, -1.86 + i * 0.128, 1.893, s * 0.5);
  p.add(turned([[1.86, 0.5], [1.86, 0.66], [1.98, 0.64], [2.0, 0.63], [2.0, 0.5]], 64), DARK, upright(0, 0, 0));
  // The deck and each end took about 95 ms together at phone size with the processor slowed four times.
  await rest();
  for (const s of [1, -1]) {
    // A box across each end carries two legs.
    for (const t of [1, -1]) p.add(plate([[-0.98, 1.98], [0.98, 1.98], [1.12, 1.86], [1.12, 1.2], [0.98, 1.08], [0.72, 1.12], [0.6, 1.42], [-0.6, 1.42], [-0.72, 1.12], [-0.98, 1.08], [-1.12, 1.2], [-1.12, 1.86]], s * 2.02 + t * 0.15 - 0.012, s * 2.02 + t * 0.15 + 0.012), DARK);
    p.put(box(0.3, 0.02, 1.96, 0.004), DARK, s * 2.02, 1.98, 0).put(box(0.3, 0.02, 1.2, 0.004), DARK, s * 2.02, 1.42, 0);
    for (const z of [-0.62, 0.62]) p.put(box(0.28, 0.5, 0.016, 0.003), DARK, s * 2.02, 1.7, z);
    // Sloped covers over the ends of each box.
    for (const t of [1, -1]) p.add(plate(band([[t * 0.97, 1.975], [t * 1.112, 1.855], [t * 1.112, 1.4]], 0.016), s * 2.02 - 0.15, s * 2.02 + 0.15), DARK);
    // Steps up to the deck.
    for (const z of [-0.2, 0.2]) p.add(pipe([V(s * 2.2, 1.9, z), V(s * 2.36, 1.8, z), V(s * 2.52, 0.86, z)], 0.02, 10), DARK);
    for (const [i, y] of [1.62, 1.32, 1.02].entries()) p.put(box(0.06, 0.03, 0.4, 0.006), DARK, s * (2.392 + i * 0.05), y, 0);
    p.add(pipe([V(s * 2.17, 1.98, -0.32), V(s * 2.17, 2.16, -0.32), V(s * 2.17, 2.18, -0.28), V(s * 2.17, 2.18, 0.28), V(s * 2.17, 2.16, 0.32), V(s * 2.17, 1.98, 0.32)], 0.012, 8), DARK);
    await rest();
  }
}
/** One stabilizer: a leg that swings down from the end box, its foot, and the cylinder that holds it there. */
async function stabilizer(shop: Shop, root: Object3D, x: number, s: number, far: boolean, rest: () => Promise<void>) {
  const g = shop.group(root, x, 0, 0);
  if (s < 0) g.rotation.y = Math.PI;
  const p = new Piece();
  // Drawn in the plane across the machine, out along +z.
  const leg: Point[] = [[0.78, 1.32], [0.98, 1.42], [1.28, 1.2], [1.34, 1.05], [2.16, 0.24], [2.1, 0.09], [1.96, 0.1], [1.06, 0.86], [0.8, 1.14]];
  for (const t of [1, -1]) p.add(plate(leg, t * 0.105 - 0.01, t * 0.105 + 0.01), DARK);
  p.add(plate(band([[1.3, 1.1], [2.14, 0.27]], 0.016), -0.105, 0.105), DARK).add(plate(band([[1.05, 0.89], [1.95, 0.13]], 0.016), -0.105, 0.105), DARK);
  const pivot = (z: number, y: number, r: number, half: number) => p.add(bar(-half, half, r, 24), GROUND, place(0, y, z)).add(turned([[half, 0], [half, r * 1.5], [half + 0.012, r * 1.5], [half + 0.012, 0]], 24), STEEL, place(0, y, z)).add(turned([[-half - 0.012, 0], [-half - 0.012, r * 1.5], [-half, r * 1.5], [-half, 0]], 24), STEEL, place(0, y, z));
  pivot(0.9, 1.26, 0.04, 0.17);
  pivot(1.24, 1.12, 0.035, 0.13);
  pivot(2.06, 0.18, 0.035, 0.13);
  // The foot turns on its pin and lies flat on the clay.
  p.put(box(0.585, 0.03, 0.71, 0.01), DARK, 0, 0.02, 2.06);
  for (const t of [1, -1]) p.add(plate([[1.8, 0.035], [2.32, 0.035], [2.12, 0.25], [2.0, 0.25]], t * 0.135 - 0.009, t * 0.135 + 0.009), DARK);
  for (const t of [1, -1]) p.add(box(0.585, 0.018, 0.1, 0.005), DARK, place(0, 0.045, 2.06 + t * 0.39, -t * 0.55));
  shop.add(g, p);
  await rest();
  // The cylinder lies in the same plane, from the end box down to the leg.
  const plane = shop.group(g);
  plane.rotation.y = -UP;
  const legRam = await ram(shop, plane, { bore: 0.165, rod: 0.09, closed: 0.72, stroke: 0.3, eye: 0.05 }, DARK, true, far, rest);
  legRam.set([0.5, 1.8], [1.24, 1.12], [9e6, 1e6]);
}

/* ---------- The upper works ---------- */

const DECK = 2.75;
async function upper(solid: Piece, body: Piece, glass: Piece, rest: () => Promise<void>) {
  // The turntable, bolted to the bearing.
  solid.add(turned([[2.13, 0.52], [2.13, 0.655], [2.2, 0.655], [2.22, 0.69], [2.25, 0.69], [2.25, 0.52]], 72), BODY, upright(0, 0, 0));
  for (let i = 0; i < 44; i++) solid.add(bolt(0.011), STEEL, place(0.632 * Math.cos((i / 44) * TAU), 2.13, 0.632 * Math.sin((i / 44) * TAU), 0, 0, -UP));
  // Tower plates that hold the boom's foot and the hoist cylinder.
  const tower: Point[] = [[0.3, 2.26], [0.62, 2.14], [0.9, 2.14], [0.98, 2.3], [0.92, 2.75], [0.84, 3.24], [0.74, 3.36], [0.5, 3.36], [0.36, 3.24], [-0.1, 2.8], [-0.1, 2.26]];
  for (const s of [1, -1]) {
    solid.add(side(soften(tower, [0, 9, 10], 2), s * 0.275 - 0.014, s * 0.275 + 0.014), BODY);
    solid.add(ring(-0.03, 0.03, 0.11, 0.05, 32), BODY, across(FOOT[0], FOOT[1], s * 0.3)).add(ring(-0.03, 0.03, 0.1, 0.05, 32), BODY, across(HOIST_LOW[0], HOIST_LOW[1], s * 0.3));
    solid.put(box(0.5, 0.5, 0.02, 0.004), BODY, 0.12, 2.5, s * 0.34);
  }
  pin(solid, FOOT[0], FOOT[1], 0.34, 0.055);
  pin(solid, HOIST_LOW[0], HOIST_LOW[1], 0.34, 0.05);

  // A turn for each part of the works: they took 71 to 239 ms in one at phone size with the processor slowed four times.
  await rest();
  // Frame, counterweight and the front box under the cab.
  body.add(skin([[-2.78, 0.44], [-2.5, 0.5], [0.3, 0.5], [0.34, 0.5]].map(([x, h]) => ({ x: x!, loop: rounded(2.4, h!, 0.03, 0, 2.5) }))), BODY);
  for (const s of [1, -1]) {
    body.put(box(2.7, 0.03, 0.012, 0.002), DARK, -1.35, 2.66, s * 1.204).put(box(2.7, 0.012, 0.012, 0.002), DARK, -1.35, 2.61, s * 1.204);
    body.put(box(0.42, 0.06, 0.02, 0.01), DARK, -2.15, 2.5, s * 1.205);
  }
  body.add(skin([[-2.86, 0.34], [-2.83, 0.5], [-2.72, 0.54], [-2.68, 0.54]].map(([x, h]) => ({ x: x!, loop: rounded(2.44, h!, 0.05, 0, 2.52) }))), DARK);
  body.add(skin([[0.3, 0.56], [0.98, 0.5], [1.02, 0.44]].map(([x, h]) => ({ x: x!, loop: rounded(0.86, h!, 0.04, 0.77, 2.54) }))), BODY);
  await rest();
  // Engine house: doors with their hinges and latches, the cooler's grille, a sloped top and the stack.
  body.add(skin([[-2.62, 0.94], [-2.58, 1.0], [-1.28, 1.04], [-1.24, 1.0]].map(([x, h]) => ({ x: x!, loop: rounded(2.28, h!, 0.04, 0, DECK + h! / 2) }))), BODY);
  for (const s of [1, -1]) {
    body.put(box(0.8, 0.84, 0.014, 0.012), BODY, -1.72, 3.27, s * 1.147).put(box(0.09, 0.03, 0.02, 0.006), DARK, -1.4, 3.3, s * 1.158);
    for (const y of [2.98, 3.55]) body.add(bar(-0.05, 0.05, 0.012, 12), STEEL, place(-2.13, y, s * 1.152, 0, 0, UP));
    body.put(box(0.4, 0.84, 0.012, 0.008), DARK, -2.38, 3.27, s * 1.146);
    for (let i = 0; i < 15; i++) body.put(box(0.36, 0.01, 0.016, 0.002), STEEL, -2.38, 2.9 + i * 0.053, s * 1.153);
  }
  body.put(box(0.02, 0.86, 1.8, 0.006), DARK, -2.625, 3.24, 0);
  for (let i = 0; i < 22; i++) body.put(box(0.018, 0.82, 0.012, 0.002), STEEL, -2.638, 3.24, -0.84 + i * 0.08);
  body.add(turned([[3.78, 0], [3.78, 0.1], [3.86, 0.1], [3.86, 0.15], [4.0, 0.155], [4.03, 0.12], [4.04, 0]], 36), BLACK, upright(-1.75, 0, -0.55));
  body.add(turned([[3.78, 0], [3.78, 0.055], [4.12, 0.055], [4.12, 0.047], [3.8, 0.047], [3.8, 0]], 28), STEEL, upright(-2.05, 0, 0.45));
  await rest();
  // The walk-up platform beside the boom, with its tread, valve cover and rails.
  body.put(box(1.42, 0.03, 0.86, 0.004), DARK, -0.52, DECK + 0.015, -0.75);
  for (let i = 0; i < 11; i++) for (let k = 0; k < 7; k++) body.put(box(0.05, 0.006, 0.016, 0.001), STEEL, -1.14 + i * 0.12 + (k % 2) * 0.05, DECK + 0.033, -1.1 + k * 0.115);
  body.put(box(0.62, 0.5, 0.5, 0.025), BODY, 0.48, 2.99, -0.62);
  const rail = (points: Vector3[]) => body.add(pipe(points, 0.019, 10), DARK);
  rail([V(0.74, 2.6, -1.16), V(0.74, 3.6, -1.16), V(0.68, 3.68, -1.16), V(-1.12, 3.68, -1.16), V(-1.18, 3.6, -1.16), V(-1.18, 2.78, -1.16)]);
  rail([V(0.74, 3.2, -1.16), V(-1.18, 3.2, -1.16)]);
  rail([V(-0.2, 2.78, -1.16), V(-0.2, 3.68, -1.16)]);

  await rest();
  // The cab: posts, sills and roof with real openings, and glass set in them.
  const [x0, x1, y0, y1, z0, z1] = [-1.16, 0.62, 2.62, 4.46, 0.34, 1.26];
  const wall = (z: number) => {
    const slope = 0.1;
    const outline: Point[] = [[x0, y0], [x1 + slope, y0], [x1 + slope, y0 + 0.55], [x1 - 0.02, y1], [x0, y1]];
    const door = rounded(0.6, 1.02, 0.07, -0.34, 3.76).map(([a, b]): Point => [a, b]);
    const front = rounded(0.42, 1.24, 0.06, 0.32, 3.62).map(([a, b]): Point => [a, b]);
    body.add(side(outline, z - 0.02, z + 0.02, [door, front]), BODY);
    glass.add(side(door, z - 0.004, z + 0.004), DARK).add(side(front, z - 0.004, z + 0.004), DARK);
    for (const o of [door, front]) body.add(side(o.map(([a, b]): Point => [a, b]), z - 0.026, z + 0.026, [soften(o.map(([a, b]): Point => [o === door ? -0.34 + (a + 0.34) * 0.93 : 0.32 + (a - 0.32) * 0.9, (o === door ? 3.76 : 3.62) + (b - (o === door ? 3.76 : 3.62)) * 0.955]), [], 0)]), BLACK);
  };
  wall(z0);
  wall(z1);
  const mid = (z0 + z1) / 2;
  const deep = z1 - z0;
  body.put(box(x1 - x0 + 0.16, 0.07, deep + 0.12, 0.03), BODY, (x0 + x1) / 2, y1 + 0.02, mid).put(box(0.04, y1 - y0, deep, 0.008), BODY, x0, (y0 + y1) / 2, mid);
  body.put(box(0.05, 0.5, deep, 0.01), BODY, x1 + 0.09, y0 + 0.25, mid).put(box(0.06, 0.1, deep, 0.01), BODY, x1, y1 - 0.06, mid);
  glass.add(box(0.01, 1.24, deep - 0.06, 0.002), DARK, place(x1 + 0.048, 3.76, mid, 0, 0, 0.094));
  // Work lights, a wiper, a mirror, and the seat with its two levers.
  for (const z of [z0 + 0.12, z1 - 0.12, mid]) body.add(turned([[0, 0], [0, 0.055], [0.05, 0.062], [0.06, 0.055], [0.06, 0]], 24), { colour: "#f4eeda", rough: 0.15, metal: 0, glow: 0.12 }, place(x1 + 0.02, y1 - 0.06, z)).add(ring(-0.04, 0.045, 0.07, 0.06, 24), BLACK, place(x1 + 0.02, y1 - 0.06, z));
  body.add(pipe([V(x1 + 0.13, 3.2, mid), V(x1 + 0.08, 3.75, mid + 0.18)], 0.008, 8), BLACK).add(pipe([V(x1 + 0.04, 4.2, z1 + 0.02), V(x1 + 0.2, 4.2, z1 + 0.2), V(x1 + 0.2, 4.05, z1 + 0.2)], 0.01, 8), BLACK).put(box(0.03, 0.34, 0.18, 0.012), BLACK, x1 + 0.2, 3.9, z1 + 0.2);
  const cloth = matte("#24272b", 0.92);
  body.put(box(0.5, 0.13, 0.5, 0.05), cloth, -0.42, 3.12, mid).add(box(0.14, 0.72, 0.48, 0.05), cloth, place(-0.7, 3.5, mid, 0, 0, 0.14)).put(box(0.36, 0.3, 0.36, 0.02), BLACK, -0.42, 2.9, mid).add(box(0.1, 0.2, 0.28, 0.04), cloth, place(-0.77, 3.95, mid, 0, 0, 0.14));
  for (const s of [1, -1]) body.put(box(0.42, 0.07, 0.09, 0.02), cloth, -0.36, 3.36, mid + s * 0.31).add(pipe([V(-0.12, 3.38, mid + s * 0.31), V(-0.1, 3.5, mid + s * 0.31), V(-0.12, 3.58, mid + s * 0.3)], (t) => 0.014 + 0.012 * t, 12), BLACK);
}

/* ---------- Boom and stick ---------- */

function boom(p: Piece) {
  const outline: Point[] = [[-0.16, -0.08], [-0.16, 0.12], [0.0, 0.21], [0.41, 0.24], [4.72, 0.37], [4.92, 0.3], [4.95, 0.02], [4.88, -0.1], [4.68, -0.1], [4.5, 0.0], [2.96, -0.18], [2.68, -0.48], [2.54, -0.54], [1.86, -0.56], [1.76, -0.5], [1.56, -0.3], [0.2, -0.225], [-0.08, -0.17]];
  const shape = soften(outline, [], 2);
  // Side plates outside, with top and bottom plates let in between them. The belly stays open for both cylinders.
  for (const s of [1, -1]) p.add(side(shape, s * 0.19 - 0.009, s * 0.19 + 0.009), ARM);
  p.add(strip([[0.02, 0.2], [0.41, 0.225], [4.5, 0.348]], 0.02, -0.185, 0.185), ARM);
  p.add(strip([[0.1, -0.205], [1.5, -0.275]], 0.018, -0.185, 0.185), ARM).add(strip([[2.98, -0.16], [4.02, -0.045]], 0.018, -0.185, 0.185), ARM);
  p.add(ring(-0.24, 0.24, 0.11, 0.055, 32), ARM, across(0, 0));
  for (const s of [1, -1]) {
    p.add(ring(-0.022, 0.022, 0.13, 0.055, 36), ARM, across(BOOM, 0, s * 0.21));
    for (const [x, y] of [HOIST_HIGH, STICK_LOW]) p.add(ring(-0.018, 0.018, 0.095, 0.045, 32), ARM, across(x, y, s * 0.205));
    // Steel lines from the valves run along both sides of the back.
    for (let i = 0; i < 3; i++) p.add(pipe([V(0.4, 0.27, s * (0.05 + i * 0.045)), V(2.4, 0.327, s * (0.05 + i * 0.045)), V(4.3, 0.385, s * (0.05 + i * 0.045))], 0.0135, 8), STEEL);
  }
  for (const x of [0.9, 1.9, 2.9, 3.9]) p.add(box(0.05, 0.022, 0.32, 0.004), DARK, place(x, 0.27 + x * 0.03, 0, 0, 0, 0.03));
  pin(p, BOOM, 0, 0.235, 0.055);
  pin(p, HOIST_HIGH[0], HOIST_HIGH[1], 0.225, 0.045);
  pin(p, STICK_LOW[0], STICK_LOW[1], 0.225, 0.045);
  // Lifting eye and work lights.
  p.add(ring(-0.012, 0.012, 0.05, 0.026, 24), ARM, across(3.7, 0.38));
  for (const s of [1, -1]) p.put(box(0.1, 0.13, 0.12, 0.012), BLACK, 3.3, 0.02, s * 0.262).add(turned([[0, 0], [0, 0.045], [0.02, 0.045], [0.025, 0]], 20), { colour: "#f4eeda", rough: 0.15, metal: 0, glow: 0.12 }, place(3.35, 0.02, s * 0.262));
}
function stick(p: Piece) {
  const outline: Point[] = [[-0.12, -0.08], [-0.1, 0.1], [0.12, 0.17], [0.66, 0.38], [4.06, 0.45], [4.34, 0.33], [4.54, 0.08], [4.52, -0.09], [4.38, -0.13], [4.26, -0.04], [4.1, 0.08], [3.3, 0.02], [3.02, -0.78], [2.8, -0.82], [2.52, -0.14], [2.36, -0.06], [0.84, -0.2], [0.6, -0.21]];
  const shape = soften(outline, [], 2);
  for (const s of [1, -1]) p.add(side(shape, s * 0.135 - 0.008, s * 0.135 + 0.008), ARM);
  p.add(strip([[0.12, 0.155], [0.68, 0.365], [4.02, 0.435]], 0.018, -0.13, 0.13), ARM).add(strip([[0.92, -0.18], [2.34, -0.055], [2.5, -0.13], [2.79, -0.79]], 0.016, -0.13, 0.13), ARM).add(strip([[3.02, -0.75], [3.29, 0.02], [4.06, 0.08]], 0.016, -0.13, 0.13), ARM);
  p.add(ring(-0.165, 0.165, 0.115, 0.055, 32), ARM, across(0, 0)).add(ring(-0.15, 0.15, 0.075, 0.045, 28), ARM, across(STICK, 0));
  for (const s of [1, -1]) p.add(ring(-0.016, 0.016, 0.1, 0.045, 32), ARM, across(STICK_HIGH[0], STICK_HIGH[1], s * 0.15));
  pin(p, STICK_HIGH[0], STICK_HIGH[1], 0.17, 0.045);
  pin(p, STICK, 0, 0.16, 0.04);
  // The heel rack, which a long stem's butt is braced against.
  for (const s of [1, -1]) p.add(pipe([V(2.9, -0.78, s * 0.07), V(2.9, -0.9, s * 0.2), V(2.84, -1.16, s * 0.34)], (t) => 0.045 - 0.018 * t, 12), DARK).add(pipe([V(2.94, -0.78, s * 0.05), V(3.06, -0.92, s * 0.1), V(3.16, -1.14, s * 0.16)], (t) => 0.045 - 0.018 * t, 12), DARK);
  p.put(box(0.3, 0.06, 0.34, 0.015), DARK, 2.92, -0.8, 0);
  for (let i = 0; i < 5; i++) p.add(pipe([V(0.72, 0.4, -0.09 + i * 0.045), V(2.4, 0.435, -0.09 + i * 0.045), V(4.0, 0.468, -0.09 + i * 0.045)], 0.0125, 8), STEEL);
  for (const x of [1.0, 1.9, 2.8, 3.7]) p.add(box(0.05, 0.022, 0.25, 0.004), DARK, place(x, 0.4 + x * 0.0205, 0, 0, 0, 0.02));
  for (const x of [1.15, 3.9]) p.add(ring(-0.012, 0.012, 0.045, 0.024, 24), ARM, across(x, 0.44 + (x > 2 ? 0.05 : 0)));
}

/* ---------- The grapple ---------- */

function jaw(p: Piece, tines: number, thick: number) {
  // One plate from the hinge to the point. Its inside edge runs through the points the simulation pushes logs with.
  const whole: Point[] = [[-0.062, -0.078], ...JAW, [0.05, 0.09], [-0.055, 0.082], [-0.1, 0]];
  const tip = JAW[4]!;
  const shape = soften(whole, [5, 6], 3);
  const edge = shape.slice(shape.findIndex(([x, y]) => x > 0.27 && y < -0.18), shape.indexOf(tip));
  for (const s of [1, -1]) {
    p.add(side(shape, s * tines - thick / 2, s * tines + thick / 2, [], 0.7), DARK);
    p.add(ring(-0.028, 0.028, 0.1, 0.045, 32), DARK, across(0, 0, s * tines));
    // A wide wear strip lines the inside.
    p.add(strip(edge, 0.02, s * tines - thick * 0.95, s * tines + thick * 0.95), STEEL);
  }
  p.add(side(band([[0.3, 0.02], [0.62, -0.02], [0.8, -0.28], [0.82, -0.5]], 0.018), -tines, tines, [], 0.6), DARK);
  p.add(bar(-tines - 0.02, tines + 0.02, 0.034, 24), GROUND, across(JAW_LOW[0], JAW_LOW[1]));
}
function grappleBody(p: Piece) {
  const plateShape = soften([[-0.44, 0.44], [0.44, 0.44], [0.44, 0.3], [0.15, -0.09], [-0.15, -0.09], [-0.44, 0.3]], [], 2);
  for (const s of [1, -1]) {
    p.add(side(plateShape, s * 0.262 - 0.012, s * 0.262 + 0.012, [soften([[-0.13, 0.16], [0.13, 0.16], [0.17, 0.33], [-0.17, 0.33]], [], 2)]), DARK);
    for (const t of [1, -1]) p.add(ring(-0.02, 0.02, 0.06, 0.034, 28), DARK, across(t * JAW_HIGH[0], JAW_HIGH[1], s * 0.28));
    p.add(ring(-0.022, 0.022, 0.1, 0.045, 32), DARK, across(0, 0, s * 0.28));
  }
  p.put(box(0.9, 0.025, 0.55, 0.006), DARK, 0, 0.445, 0);
  for (const t of [1, -1]) p.add(bar(-0.31, 0.31, 0.033, 24), GROUND, across(t * JAW_HIGH[0], JAW_HIGH[1]));
  p.add(bar(-0.33, 0.33, 0.045, 28), GROUND, across(0, 0));
  for (const s of [1, -1]) p.add(turned([[0, 0], [0, 0.066], [0.014, 0.066], [0.016, 0]], 28), STEEL, place(0, 0, s * 0.33, 0, -s * UP));
  // The turning half of the rotator's bearing, bolted down.
  p.add(turned([[0.455, 0], [0.455, 0.3], [0.5, 0.3], [0.5, 0]], 56), DARK, upright(0, 0, 0));
  for (let i = 0; i < 24; i++) p.add(bolt(0.009), STEEL, place(0.275 * Math.cos((i / 24) * TAU), 0.5, 0.275 * Math.sin((i / 24) * TAU), 0, 0, UP));
}

/** The swing drive: a motor, two planetary stages and the pinion that walks round inside the ring. */
async function swingDrive(shop: Shop, cut: Cutter, turning: Object3D, rest: () => Promise<void>) {
  const drive = shop.group(turning, -APART * Math.sin(DRIVE), 0, APART * Math.cos(DRIVE));
  const axis = (y: number) => {
    const g = shop.group(drive, 0, y, 0);
    g.rotation.z = UP;
    return g;
  };
  const wheel = (parent: Object3D, p: Piece, open = 0.8) => shop.add(parent, p, { open });
  const pinionHome = axis(2.03);
  const pinion = shop.group(pinionHome);
  wheel(pinion, new Piece().add(gear(cut(SLEW.pinion, SLEW.module, SLEW.shift), SLEW.pinion, -0.05, 0.055, 0.001), GROUND).add(turned([[0.055, 0], [0.055, 0.058], [0.56, 0.058], [0.56, 0]], 32), STEEL));
  // The housing, cut open on the side that faces the platform.
  await rest();
  const [from, to] = [1.285 * Math.PI, 2.445 * Math.PI];
  const shell: Point[][] = [
    [[0.18, 0.062], [0.18, 0.17], [0.215, 0.17], [0.215, 0.12], [0.56, 0.12], [0.56, 0.062]],
    [[0.56, 0.158], [0.56, 0.185], [0.86, 0.185], [0.86, 0.155], [0.835, 0.155], [0.835, 0.158]],
    [[0.86, 0.05], [0.86, 0.185], [0.885, 0.185], [0.9, 0.11], [0.9, 0.05]],
  ];
  const housing = new Piece();
  for (const o of shell) housing.add(turned(o, 48, from, to), CAST).add(cutFaces(o, from, to), { colour: "#b23a24", rough: 0.55, metal: 0 });
  wheel(axis(2.03), housing);
  await rest();
  const motor = new Piece().add(turned([[0.9, 0], [0.9, 0.085], [0.93, 0.085], [0.94, 0.075], [1.08, 0.075], [1.1, 0.06], [1.12, 0]], 36), DARK);
  motor.put(box(0.05, 0.1, 0.1, 0.01), CAST, 1.13, 0, 0);
  for (const s of [1, -1]) motor.add(pipe([V(1.0, -0.05, s * 0.045), V(1.01, -0.15, s * 0.05), V(0.94, -0.25, s * 0.055), V(0.66, -0.29, s * 0.06)], 0.019, 10), HOSE);
  wheel(axis(2.03), motor, 1);
  await rest();
  // A stage in one turn took about 50 ms at phone size with the processor slowed four times, so its ring, its sun and
  // its carrier each get a turn.
  const stage = async (s: (typeof STAGES)[number]) => {
    const home = axis(s.y);
    const half = s.wide / 2;
    const tooth = (n: number, internal = false) => cut(n, s.module, 0, { internal });
    const outer = (s.module * s.ring) / 2 + 0.016;
    wheel(home, new Piece().add(toothed(tooth(s.ring, true), s.ring, -half, half, Math.min(0.158, outer)), STEEL), 0.6);
    await rest();
    const [sun, carrier] = [shop.group(home), shop.group(home)];
    wheel(sun, new Piece().add(gear(tooth(s.sun), s.sun, -half, half, 0.0005), GROUND).add(bar(half, half + 0.05, s.module * s.sun * 0.38, 24), STEEL));
    await rest();
    const far = (s.module * (s.sun + s.planet)) / 2;
    const arms = new Piece().add(plate(circle(far + 0.024, 48), -half - 0.022, -half - 0.006), ALLOY).add(bar(-half - 0.05, -half - 0.01, 0.034, 24), STEEL);
    const planets = [0, 1, 2].map((i) => {
      const a = (i / 3) * TAU;
      arms.add(bar(-half - 0.02, half + 0.006, s.module * s.planet * 0.17, 20), GROUND, place(0, far * Math.sin(a), far * Math.cos(a)));
      const g = shop.group(carrier, 0, far * Math.sin(a), far * Math.cos(a));
      wheel(g, new Piece().add(gear(tooth(s.planet), s.planet, -half + 0.001, half - 0.001, s.module * s.planet * 0.18), GROUND));
      return g;
    });
    wheel(carrier, arms);
    return { ...s, sunGroup: sun, carrier, planets };
  };
  const stages: Awaited<ReturnType<typeof stage>>[] = [];
  for (const s of STAGES) {
    stages.push(await stage(s));
    await rest();
  }
  return {
    drive,
    /** Everything follows from where the pinion must be for its teeth to sit in the ring's gaps. */
    pose(turn: number) {
      const toward = DRIVE - turn;
      const walks = toward * (1 - SLEW.ring / SLEW.pinion) + turn;
      const step = (a: number, teeth: number) => a - Math.round((a / TAU) * teeth) * (TAU / teeth);
      pinion.rotation.x = -step(walks, SLEW.pinion);
      let carrier = walks;
      for (let i = stages.length - 1; i >= 0; i--) {
        const s = stages[i]!;
        const c = carrier % TAU;
        s.carrier.rotation.x = -c;
        s.planets.forEach((g, k) => {
          // A planet rolls inside the fixed ring. Its own angle is told from the arm that carries it.
          const at = c + (k / 3) * TAU;
          g.rotation.x = -(at * (1 - s.ring / s.planet) - c);
        });
        const sun = carrier * (1 + s.ring / s.sun) + (s.planet % 2 ? 0 : Math.PI / s.sun);
        s.sunGroup.rotation.x = -step(sun, s.sun);
        carrier = carrier * (1 + s.ring / s.sun);
      }
    },
  };
}

/** What puts the finished pieces into a scene. */
export type Shop = Pick<Workshop, "add" | "group" | "fade">;
export interface LoaderKit {
  shop: Shop;
  scene: Object3D;
  cut: Cutter;
  rest?: () => Promise<void>;
  /** For a view from the air: the share of the sides each shape keeps. The insides are left out. */
  far?: number;
}
export type Loader = Awaited<ReturnType<typeof loader>>;

/** A pipe driven into the clay beside the pile so that the logs cannot roll away. It stands on y = 0. */
export function stake(high: number, half: number, sides = 20) {
  const p = new Piece();
  const upright = place(0, 0, 0, 0, 0, UP);
  p.add(turned([[-0.3, 0], [-0.3, half], [high - 0.012, half], [high, half - 0.012], [high, half - 0.02], [high - 0.25, half - 0.02]], sides), paint("#2c3133"), upright);
  p.add(ring(high - 0.22, high - 0.1, half + 0.002, half - 0.01, sides), paint("#e2b11c"), upright);
  return p;
}

export async function loader({ shop, scene, cut, rest: wait, far = 1 }: LoaderKit) {
  const inside = far === 1;
  const rest = async () => {
    seenFrom();
    await wait?.();
    seenFrom(far);
  };
  seenFrom(far);
  const root = shop.group(scene);
  const base = new Piece();
  await stand(base, rest);
  shop.add(root, base, { coat: "ghost" });
  await rest();
  // Each leg and its ram get a turn of their own: the four in one go took over 250 ms at phone size with the
  // processor slowed four times.
  for (const x of [2.02, -2.02])
    for (const s of [1, -1]) {
      await stabilizer(shop, root, x, s, !inside, rest);
      await rest();
    }

  /* The bearing: the ring with teeth stays with the stand, and the outer race turns. */
  const lower = shop.group(root, 0, 0, 0);
  const race = new Piece();
  if (inside) {
    race.add(toothed(cut(SLEW.ring, SLEW.module, SLEW.shift, { internal: true }), SLEW.ring, 1.99, 2.075, 0.585), GROUND, upright(0, 0, 0));
    // Cutting the ring's teeth out of its plate takes over 30 ms at phone size with the processor slowed four times.
    await rest();
  }
  race.add(turned([[1.985, 0.56], [1.985, 0.6], [2.1, 0.6], [2.1, 0.56]], 72), STEEL, upright(0, 0, 0));
  for (let i = 0; i < 40; i++) race.add(bolt(0.01), STEEL, place(0.562 * Math.cos((i / 40) * TAU), 2.075, 0.562 * Math.sin((i / 40) * TAU), 0, 0, UP));
  shop.add(lower, race, { open: 0.7 });
  // The race and the upper works together took about 180 ms at phone size with the processor slowed four times.
  await rest();

  const turning = shop.group(root);
  const [solid, body, glass] = [new Piece(), new Piece(), new Piece()];
  await upper(solid, body, glass, rest);
  solid.add(turned([[2.03, 0.605], [2.03, 0.668], [2.13, 0.668], [2.13, 0.605]], 72), CAST, upright(0, 0, 0));
  await rest();
  shop.add(turning, solid, { coat: "ghost", order: 20 });
  await rest();
  shop.add(turning, body, { coat: "ghost", order: 21 });
  await rest();
  shop.add(turning, glass, { coat: "glass", order: 23 });
  await rest();

  const swing = inside ? await swingDrive(shop, cut, turning, rest) : null;
  await rest();

  /* Boom, stick and their cylinders. */
  const arm = shop.group(turning, FOOT[0], FOOT[1], 0);
  const armPiece = new Piece();
  boom(armPiece);
  shop.add(arm, armPiece);
  await rest();
  const reach = shop.group(arm, BOOM, 0, 0);
  const reachPiece = new Piece();
  stick(reachPiece);
  shop.add(reach, reachPiece);
  await rest();
  const hoist = await ram(shop, turning, { bore: 0.165, rod: 0.09, closed: 1.57, stroke: 1.15, eye: 0.07 }, DARK, true, !inside, rest);
  await rest();
  const crowd = await ram(shop, arm, { bore: 0.14, rod: 0.08, closed: 1.75, stroke: 1.2, eye: 0.06 }, DARK, true, !inside, rest);
  await rest();

  /* The grapple. */
  const hanger = shop.group(reach, STICK, 0, 0);
  const link = new Piece();
  link.add(ring(-0.055, 0.055, 0.075, 0.04, 28), DARK, across(0, 0)).put(box(0.09, HANGER - 0.09, 0.1, 0.02), DARK, 0, -HANGER / 2, 0).add(ring(-0.05, 0.05, 0.075, 0.04, 28), DARK, place(0, -HANGER, 0));
  shop.add(hanger, link);
  const head = shop.group(hanger, 0, -HANGER, 0);
  const knuckle = new Piece();
  for (const s of [1, -1]) knuckle.add(plate([[-0.11, -0.16], [0.11, -0.16], [0.085, 0.05], [0.04, 0.085], [-0.04, 0.085], [-0.085, 0.05]], s * 0.09 - 0.02, s * 0.09 + 0.02), DARK);
  knuckle.add(bar(-0.13, 0.13, 0.038, 24), GROUND).add(turned([[-ROTATOR + 0.005, 0], [-ROTATOR + 0.005, 0.29], [-ROTATOR + 0.055, 0.29], [-ROTATOR + 0.06, 0.2], [-0.16, 0.17], [-0.15, 0]], 48), DARK, upright(0, 0, 0));
  // The rotator's motor and its guard.
  knuckle.add(turned([[-0.3, 0], [-0.3, 0.06], [-0.14, 0.06], [-0.12, 0.045], [-0.12, 0]], 28), CAST, upright(0.2, 0, 0.02));
  for (const s of [1, -1]) knuckle.add(side([[-0.2, -0.32], [0.22, -0.32], [0.26, -0.24], [0.24, -0.12], [-0.16, -0.12]], s * 0.2 - 0.004, s * 0.2 + 0.004), ALLOY);
  for (let i = 0; i < 20; i++) knuckle.add(bolt(0.009), STEEL, place(0.25 * Math.cos((i / 20) * TAU), -ROTATOR + 0.055, 0.25 * Math.sin((i / 20) * TAU), 0, 0, UP));
  shop.add(head, knuckle);
  await rest();
  const spin = shop.group(head, 0, -ROTATOR - HINGE, 0);
  const bodyPiece = new Piece();
  grappleBody(bodyPiece);
  shop.add(spin, bodyPiece);
  await rest();
  const jaws: { mirror: Group; g: Group; ram: Awaited<ReturnType<typeof ram>> }[] = [];
  for (const [i, z] of TINES.entries()) {
    const mirror = shop.group(spin);
    if (i) mirror.rotation.y = Math.PI;
    const g = shop.group(mirror);
    const p = new Piece();
    jaw(p, z, i ? 0.034 : 0.045);
    shop.add(g, p);
    jaws.push({ mirror, g, ram: await ram(shop, mirror, { bore: 0.09, rod: 0.05, closed: 0.6, stroke: 0.38, eye: 0.034 }, DARK, true, !inside, rest) });
    if (!i) await rest();
  }
  await rest();

  /* Hoses: across the elbow, and from the stick's nose down to the rotator. */
  seenFrom();
  const POINTS = 15;
  const loops = [
    { hang: arm, count: inside ? 5 : 2, r: 0.014, from: V(4.32, 0.4, 0), fromWay: V(1, 0.5, 0), wide: 0.045 },
    { hang: reach, count: inside ? 4 : 1, r: 0.013, from: V(4.0, 0.47, 0), fromWay: V(1, 0.08, 0), wide: 0.04 },
  ].map((o) => {
    const points = POINTS;
    const lines = Array.from({ length: o.count }, () => {
      const g = pipe(Array.from({ length: points }, (_, i) => V(i * 0.1, 0, 0)), o.r, 8, false);
      const made = shop.add(o.hang, new Piece().add(g, HOSE));
      made.mesh.frustumCulled = false;
      return made;
    });
    return { ...o, lines, points };
  });
  /** Bends a hose: moves each ring of corners of a straight pipe onto a curve between two points that leaves along two ways.
   *  It runs for every hose on every frame, so each corner is worked out once, on vectors made once, and copied to the
   *  triangles that share it. The sums are the same, in the same order, so the corners are the same to the bit. */
  const SEG = 8;
  const SHARE = [[0, 0], [0, 1], [1, 1], [0, 0], [1, 1], [1, 0]] as const;
  const line = Array.from({ length: POINTS }, () => V(0, 0, 0));
  const outs = Array.from({ length: POINTS }, () => V(0, 0, 0));
  const [way, d, q, z] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 1)];
  const corners = new Float64Array(POINTS * (SEG + 1) * 6);
  const bend = (made: Made, r: number, points: number, a: Vector3, wa: Vector3, b: Vector3, wb: Vector3) => {
    const pos = made.mesh.geometry.getAttribute("position");
    const nor = made.mesh.geometry.getAttribute("normal");
    const [p, n] = [pos.array as Float32Array, nor.array as Int8Array | Float32Array];
    const unit = n instanceof Int8Array ? 127 : 1;
    for (let i = 0; i < points; i++) {
      const t = i / (points - 1);
      const [t2, t3] = [t * t, t * t * t];
      const [h0, h1, h2, h3] = [2 * t3 - 3 * t2 + 1, t3 - 2 * t2 + t, -2 * t3 + 3 * t2, t3 - t2];
      line[i]!.copy(a).multiplyScalar(h0).addScaledVector(wa, h1).addScaledVector(b, h2).addScaledVector(wb, h3);
    }
    for (let i = 0; i < points; i++) {
      way.copy(line[Math.min(points - 1, i + 1)]!).sub(line[Math.max(0, i - 1)]!).normalize();
      outs[i]!.set(0, 0, 1).cross(way).normalize();
    }
    for (let i = 0; i < points; i++)
      for (let s = 0; s <= SEG; s++) {
        const w = (s / SEG) * TAU;
        d.copy(outs[i]!).multiplyScalar(Math.cos(w)).addScaledVector(z, Math.sin(w));
        q.copy(line[i]!).addScaledVector(d, r);
        const c = (i * (SEG + 1) + s) * 6;
        corners[c] = q.x;
        corners[c + 1] = q.y;
        corners[c + 2] = q.z;
        corners[c + 3] = unit > 1 ? Math.round(d.x * unit) : d.x;
        corners[c + 4] = unit > 1 ? Math.round(d.y * unit) : d.y;
        corners[c + 5] = unit > 1 ? Math.round(d.z * unit) : d.z;
      }
    let k = 0;
    for (let i = 0; i < points - 1; i++)
      for (let s = 0; s < SEG; s++)
        for (const [di, ds] of SHARE) {
          const c = ((i + di) * (SEG + 1) + s + ds) * 6;
          for (let j = 0; j < 3; j++) {
            p[k * 3 + j] = corners[c + j]!;
            n[k * 3 + j] = corners[c + 3 + j]!;
          }
          k++;
        }
    pos.needsUpdate = nor.needsUpdate = true;
  };

  /** The stick and hanger angles the hoses were last bent for. */
  const bent = [NaN, NaN];
  const turnPoint = ([x, y]: Point, a: number): Point => [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
  let shown = -1;
  return {
    root,
    /** Everything that turns on the bearing. */
    turning,
    /** The hinge both jaws turn on. */
    grip: spin,
    /** Shows the insides of the cylinders. */
    reveal(on: boolean) {
      for (const r of [hoist, crowd, ...jaws.map((j) => j.ram)]) r.reveal(on);
    },
    /** Makes the upper works and the stand clear, down to the swing drive. */
    fade(share: number) {
      const clear = share > 0.02;
      if (clear !== shown > 0) {
        shown = clear ? 1 : 0;
        if (swing) swing.drive.visible = clear;
      }
      shop.fade(share);
    },
    pose(read: Read) {
      const [turn, up, fold] = [read("turn"), read("boom"), read("stick")];
      turning.rotation.y = turn;
      arm.rotation.z = up;
      reach.rotation.z = fold;
      const pinned = turnPoint(HOIST_HIGH, up);
      hoist.set(HOIST_LOW, [FOOT[0] + pinned[0], FOOT[1] + pinned[1]], [read("hoist"), read("hoistBack")]);
      const far = turnPoint(STICK_HIGH, fold);
      crowd.set(STICK_LOW, [BOOM + far[0], far[1]], [read("crowd"), read("crowdBack")]);
      hanger.rotation.z = read("hanger");
      head.rotation.x = read("head");
      spin.rotation.y = read("rotator");
      jaws.forEach((j, i) => {
        const shut = read(i ? "jaw1" : "jaw0");
        j.g.rotation.z = -shut;
        j.ram.set(JAW_HIGH, turnPoint(JAW_LOW, -shut), [read("grab"), read("grabBack")]);
      });

      if (shown > 0) swing?.pose(turn);

      const [elbow, nose] = [loops[0]!, loops[1]!];
      // A hose takes its shape from one joint, so it is bent again only when that joint has moved.
      if (fold !== bent[0]) {
        bent[0] = fold;
        const end = turnPoint([0.74, 0.42], fold);
        const way = turnPoint([1, 0.1], fold);
        const slack = 1.5 + 0.25 * Math.sin(-fold / 2);
        elbow.lines.forEach((m, i) => bend(m, elbow.r, elbow.points, V(4.3, 0.385 + 0.0, -0.09 + i * elbow.wide), V(slack, 0.55 * slack, 0), V(BOOM + end[0], end[1], -0.09 + i * 0.045), V(way[0] * slack, way[1] * slack, 0)));
      }
      const hangs = read("hanger");
      if (hangs !== bent[1]) {
        bent[1] = hangs;
        const down = turnPoint([0.0, -HANGER - 0.12], hangs);
        nose.lines.forEach((m, i) => bend(m, nose.r, nose.points, V(4.0, 0.468, -0.07 + i * nose.wide), V(1.35, 0.25, 0), V(STICK + down[0] + 0.12, down[1], -0.05 + i * 0.032), V(-0.55, -0.75, 0)));
      }
    },
  };
}
