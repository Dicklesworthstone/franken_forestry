/**
 * A grapple skidder and the pickups parked at the mills, as the dispatch scene sees them.
 *
 * The skidder is 7.4 m long on a 3.55 m wheelbase and rides on 30.5L-32 tires, 1.83 m tall. It steers by bending in the
 * middle, so its two frames are separate pieces that meet at the joint. x points forward from the joint, y up from the
 * ground and z to the right.
 */
import { BLACK, band, bar, box, CAST, CHROME, circle, GROUND, paint, Piece, pipe, place, plate, ring, rounded, RUBBER, skin, STEEL, turned, V, type Finish, type Point } from "./parts";
import { LIVERY } from "./fleet";

const UP = Math.PI / 2;
const TAU = Math.PI * 2;
const BODY = paint("#c98509");
const DARK = paint("#23272a");
const GLASS: Finish = { colour: "#141b1e", rough: 0.06, metal: 0 };
const LAMP: Finish = { colour: "#f4eeda", rough: 0.15, metal: 0, glow: 0.15 };

/** The front and rear axles from the joint, the wheels' distance from the middle, and their radius. */
export const FORE = 1.7;
export const AFT = 1.85;
export const TRACK = 1.2;
export const TYRE = 0.915;

/**
 * The arch leans on two cylinders and the boom on two more, so the grapple can reach back and down for a bunch and carry it
 * high and close. These are the pins, from the joint: the arch's hinge and the foot of its cylinders on the frame.
 */
export const HINGE: Point = [-1, 1.58];
export const FOOT: Point = [-2.25, 1.45];
/** Hinge to hinge along the arch, and from there along the boom to the grapple's pin. */
export const ARCH = 1.46;
export const BOOM = 2.12;
/** Pins on the arch, measured along it: the boom cylinders' foot and the arch cylinders' head. */
export const KNEE = 0.35;
export const NECK = 0.95;
/** The boom cylinders' head, along the boom and below it. */
export const LUG: Point = [0.9, 0.1];
/** Where the grapple's pin goes: over the ground for a bunch, with a bunch, and with nothing. */
export const REACH: Point = [-3.75, 1.63];
export const CARRY: Point = [-3.45, 2.16];
export const EMPTY: Point = [-3.4, 2.5];
/** The steering cylinders' pins, on the rear frame and on the front one: forward, up and out. */
export const STEER = [[-0.98, 1.05, 0.56], [0.34, 1.05, 0.6]] as const;
/** Each tong's hinge, out and up from the grapple's pin, and the ear on the tong that its cylinders push. */
export const TONG: Point = [0.4, -0.7];
export const EAR: Point = [0.12, 0.24];
/** How far a tong swings from shut to wide open. */
export const GAPE = 0.85;

/** The angles of the arch and the boom that put the grapple's pin at a point. */
export function linkage([x, y]: Point): [arch: number, boom: number] {
  const [dx, dy] = [x - HINGE[0], y - HINGE[1]];
  const d = Math.hypot(dx, dy);
  const arch = Math.atan2(dy, dx) - Math.acos((ARCH * ARCH + d * d - BOOM * BOOM) / (2 * ARCH * d));
  return [arch, Math.atan2(y - HINGE[1] - ARCH * Math.sin(arch), x - HINGE[0] - ARCH * Math.cos(arch))];
}

/** A plate in the plane of travel, from one z to another. Its outline is [x, y]. */
const side = (o: Point[], z0: number, z1: number, holes: Point[][] = []) => plate(o, -z1, -z0, holes).applyMatrix4(place(0, 0, 0, 0, UP));
const across = (x: number, y: number, z = 0) => place(x, y, z, 0, UP);
const loops = (rows: [x: number, w: number, y0: number, y1: number, r: number][]) => skin(rows.map(([x, w, y0, y1, r]) => ({ x, loop: rounded(w, y1 - y0, r, 0, (y0 + y1) / 2, 2) })));

/** Engine, cab and blade. */
export function front() {
  const p = new Piece();
  p.add(loops([[-0.1, 0.5, 0.75, 1.35, 0.05], [0.5, 1.05, 0.62, 1.42, 0.08], [2.75, 1.05, 0.62, 1.42, 0.08], [2.95, 0.9, 0.75, 1.36, 0.08]]), DARK);
  // The hood slopes so the operator can see the blade. Screens on its sides, the cooler's grille in front.
  p.add(loops([[1.02, 1.3, 1.4, 2.2, 0.1], [1.7, 1.3, 1.4, 2.12, 0.12], [2.86, 1.2, 1.4, 1.92, 0.12], [2.98, 1.1, 1.45, 1.85, 0.12]]), BODY);
  for (const s of [1, -1]) {
    p.put(box(1.0, 0.42, 0.02, 0.004), DARK, 1.95, 1.7, s * 0.655);
    for (let i = 0; i < 6; i++) p.put(box(0.96, 0.02, 0.02, 0.004), STEEL, 1.95, 1.54 + i * 0.065, s * 0.668);
    // Fenders over the front tires, and steps to the cab.
    p.add(plate(band([[0.86, 1.95], [1.2, 2.02], [1.62, 2.02]].map(([z, y]): Point => [s * z!, y!]), 0.03), 0.95, 2.4), BODY);
    for (const y of [0.72, 1.05, 1.38]) p.put(box(0.42, 0.04, 0.26, 0.01), STEEL, 0.42, y, s * 0.72);
    p.add(pipe([V(0.12, 0.75, s * 0.8), V(0.12, 2.3, s * 0.72)], 0.022, 6), BLACK);
    // The pivoting front axle's ends.
    p.add(bar(0.3, 0.86, 0.2, 14), CAST, place(FORE, TYRE, 0, 0, -s * UP));
  }
  p.put(box(0.03, 0.4, 0.86, 0.01), BLACK, 2.99, 1.65, 0);
  for (let i = 0; i < 9; i++) p.put(box(0.03, 0.38, 0.02, 0.004), STEEL, 3.005, 1.65, -0.4 + i * 0.1);
  p.put(box(0.34, 0.34, 2.0, 0.08), CAST, FORE, TYRE, 0);
  p.add(turned([[2.1, 0], [2.1, 0.07], [2.35, 0.075], [2.35, 0.055], [2.95, 0.055], [2.95, 0.045], [2.95, 0]], 14), STEEL, place(1.35, 0, 0.4, 0, 0, UP));
  p.add(turned([[2.1, 0], [2.1, 0.13], [2.36, 0.15], [2.4, 0]], 16), BLACK, place(1.35, 0, -0.38, 0, 0, UP));
  // The cab: four posts and a roof strong enough for a falling limb, glass behind steel mesh.
  const [x0, x1, w] = [-0.28, 0.98, 1.42];
  p.put(box(x1 - x0, 0.5, w, 0.03), BODY, (x0 + x1) / 2, 1.64, 0);
  for (const s of [1, -1]) for (const x of [x0 + 0.05, x1 - 0.05]) p.put(box(0.1, 1.3, 0.1, 0.015), BODY, x, 2.5, s * (w / 2 - 0.05));
  p.put(box(x1 - x0 + 0.16, 0.12, w + 0.16, 0.04), BODY, (x0 + x1) / 2, 3.16, 0).put(box(x1 - x0 + 0.02, 0.05, w + 0.04, 0.02), DARK, (x0 + x1) / 2, 3.25, 0);
  p.put(box(x1 - x0 - 0.1, 1.2, w - 0.08, 0.02), GLASS, (x0 + x1) / 2, 2.48, 0);
  for (let i = 1; i < 7; i++) {
    const x = x0 + ((x1 - x0) * i) / 7;
    for (const s of [1, -1]) p.put(box(0.015, 1.2, 0.015, 0.003), DARK, x, 2.48, s * (w / 2 - 0.02));
    for (const e of [x0 + 0.02, x1 - 0.02]) p.put(box(0.015, 1.2, 0.015, 0.003), DARK, e, 2.48, -w / 2 + (w * i) / 7);
  }
  for (const s of [1, -1]) for (const x of [x0 - 0.02, x1 + 0.03]) p.put(box(0.08, 0.13, 0.2, 0.02), BLACK, x, 3.32, s * 0.5).put(box(0.02, 0.1, 0.16, 0.005), LAMP, x + (x > 0.5 ? 0.045 : -0.045), 3.32, s * 0.5);
  // The blade on its two arms, with a cylinder to each.
  for (const s of [1, -1]) {
    p.add(side(band([[2.35, 0.86], [3.1, 0.72], [3.62, 0.55]], 0.16), s * 0.62 - 0.04, s * 0.62 + 0.04), DARK);
    p.add(bar(0, 0.52, 0.055, 12), DARK, place(2.75, 1.3, s * 0.42, 0, 0, -0.75)).add(bar(0.5, 0.92, 0.03, 10), CHROME, place(2.75, 1.3, s * 0.42, 0, 0, -0.75));
  }
  p.add(side(band([[3.76, 0.22], [3.64, 0.45], [3.63, 0.75], [3.74, 1.02]], 0.035), -1.28, 1.28), BODY).add(side(band([[3.79, 0.1], [3.75, 0.26]], 0.03), -1.28, 1.28), STEEL);
  for (const s of [1, -1]) {
    for (const y of [-0.075, 0.075]) p.put(box(0.2, 0.03, 0.3, 0.01), DARK, STEER[1][0], STEER[1][1] + y, s * 0.53);
    p.add(bar(-0.1, 0.1, 0.03, 10), GROUND, place(STEER[1][0], STEER[1][1], s * STEER[1][2], 0, 0, UP));
  }
  // The joint's upper and lower ears.
  for (const y of [0.78, 1.32]) p.add(ring(y - 0.05, y + 0.05, 0.2, 0.07, 18), CAST, place(0, 0, 0, 0, 0, UP));
  return p;
}

/** The rear frame with its axle and winch. */
export function rear() {
  const p = new Piece();
  p.add(loops([[-2.6, 1.0, 0.68, 1.5, 0.07], [-0.55, 1.0, 0.68, 1.42, 0.07], [-0.05, 0.42, 0.82, 1.26, 0.04]]), DARK);
  p.put(box(0.34, 0.34, 2.0, 0.08), CAST, -AFT, TYRE, 0);
  for (const s of [1, -1]) {
    p.add(bar(0.3, 0.86, 0.2, 14), CAST, place(-AFT, TYRE, 0, 0, -s * UP));
    p.add(plate(band([[0.8, 1.95], [1.2, 2.03], [1.62, 2.03]].map(([z, y]): Point => [s * z!, y!]), 0.03), -2.45, -1.25), BODY);
    // Ears for the arch's hinge, and brackets for the steering cylinders.
    for (const z of [0.375, 0.545]) p.add(side([[-1.2, 1.38], [-0.8, 1.38], [HINGE[0] + 0.1, HINGE[1] + 0.06], [HINGE[0], HINGE[1] + 0.11], [HINGE[0] - 0.1, HINGE[1] + 0.06]], s * z - 0.02, s * z + 0.02), DARK);
    for (const y of [-0.075, 0.075]) p.put(box(0.2, 0.03, 0.2, 0.01), DARK, STEER[0][0], STEER[0][1] + y, s * 0.55);
    p.add(bar(-0.1, 0.1, 0.03, 10), GROUND, place(STEER[0][0], STEER[0][1], s * STEER[0][2], 0, 0, UP));
  }
  p.add(bar(-0.6, 0.6, 0.045, 14), GROUND, across(...HINGE)).add(bar(-0.68, 0.68, 0.045, 14), GROUND, across(...FOOT));
  // The winch behind the cab.
  p.add(bar(-0.34, 0.34, 0.2, 20), STEEL, across(-0.72, 1.64)).add(ring(-0.38, -0.34, 0.27, 0.1, 20), DARK, across(-0.72, 1.64)).add(ring(0.34, 0.38, 0.27, 0.1, 20), DARK, across(-0.72, 1.64));
  p.put(box(0.05, 0.9, 2.1, 0.02), DARK, -2.64, 1.1, 0);
  for (const s of [1, -1]) p.put(box(0.04, 0.1, 0.14, 0.01), { colour: "#a01c12", rough: 0.2, metal: 0, glow: 0.2 }, -2.68, 1.4, s * 0.85);
  return p;
}
/** The arch: two legs and a crossbar. Its hinge is the origin and the boom's hinge is ARCH along x. */
export function arch() {
  const p = new Piece();
  for (const s of [1, -1]) {
    p.add(side([[-0.1, 0], [-0.07, -0.09], [0.7, -0.14], [ARCH, -0.12], [ARCH + 0.12, 0], [ARCH + 0.04, 0.12], [NECK + 0.12, 0.13], [NECK - 0.12, 0.13], [0.2, 0.1], [-0.05, 0.09]], s * 0.46 - 0.04, s * 0.46 + 0.04), BODY);
    p.add(bar(0.4, 0.68, 0.045, 14), GROUND, place(NECK, 0, 0, 0, -s * UP));
  }
  p.put(box(0.24, 0.16, 0.9, 0.03), BODY, 1.2, -0.16, 0);
  return p.add(bar(-0.52, 0.52, 0.05, 16), GROUND, across(ARCH, 0)).add(bar(-0.5, 0.5, 0.04, 14), GROUND, across(KNEE, 0));
}
/** The boom: two arms from the arch to the grapple's pin, which is BOOM along x. Its underside faces +y. */
export function boom() {
  const p = new Piece();
  for (const s of [1, -1]) p.add(side([[-0.1, 0], [-0.06, -0.09], [0.9, -0.15], [2, -0.1], [BOOM + 0.1, 0], [BOOM, 0.1], [1.15, 0.15], [LUG[0], 0.18], [0.65, 0.14], [-0.06, 0.09]], s * 0.33 - 0.035, s * 0.33 + 0.035), BODY);
  p.put(box(0.2, 0.18, 0.62, 0.03), BODY, 1.7, -0.02, 0).put(box(0.16, 0.12, 0.62, 0.03), BODY, 0.42, -0.06, 0);
  return p.add(bar(-0.4, 0.4, 0.055, 16), GROUND, across(BOOM, 0)).add(bar(-0.4, 0.4, 0.04, 14), GROUND, across(...LUG));
}
/**
 * The two halves of a cylinder, each with its eye at the origin and the other eye out along +x. The rod runs on inside the
 * barrel as far as its piston, so the pair can close to `long` and a little, and open to nearly twice that.
 */
export function barrel(long: number, r: number) {
  const p = new Piece();
  p.add(turned([[0.04, 0], [0.04, r * 0.7], [0.08, r], [long - 0.09, r], [long - 0.08, r * 1.16], [long, r * 1.16], [long, r * 0.6], [long - 0.05, r * 0.55], [long - 0.05, 0]], 16), DARK);
  return p.add(ring(-r * 0.7, r * 0.7, r, r * 0.55, 14), CAST, place(0, 0, 0, 0, UP));
}
export function rod(long: number, r: number) {
  const p = new Piece();
  return p.add(bar(0.04, long, r * 0.56, 14), CHROME).add(ring(-r * 0.7, r * 0.7, r, r * 0.55, 14), CAST, place(0, 0, 0, 0, UP));
}
/** Eye to end of barrel, and its radius: the six on the machine, and the two across the grapple. */
export const RAM = [0.84, 0.07] as const;
export const GRIP = [0.565, 0.048] as const;

/** What hangs from the boom: the rotator and the box the tongs turn on. Its origin is the boom's pin. */
export function grapple() {
  const p = new Piece();
  p.put(box(0.14, 0.34, 0.16, 0.03), DARK, 0, -0.17, 0).add(turned([[-0.52, 0], [-0.52, 0.2], [-0.36, 0.2], [-0.33, 0.12], [-0.33, 0]], 20), DARK, place(0, 0, 0, 0, 0, UP));
  p.put(box(0.24, 0.24, 0.95, 0.04), BODY, 0, -0.64, 0);
  for (const s of [1, -1]) p.add(bar(-0.38, 0.38, 0.05, 14), GROUND, place(0, TONG[1], s * TONG[0]));
  return p;
}
/** One tong, curved round the bunch. Its hinge is the origin and it reaches out toward +z. The cylinders push its ears. */
export function tong() {
  const p = new Piece();
  const curve: Point[] = Array.from({ length: 11 }, (_, i) => {
    const a = 1.75 - i * 0.29;
    return [0.62 * Math.cos(a) * 1.1 + 0.05, -0.5 + 0.62 * Math.sin(a)];
  });
  for (const x of [-0.18, 0.18]) p.add(plate(band([[0, 0], [0.12, 0.1], ...curve.slice(2)], 0.17), x - 0.025, x + 0.025), BODY);
  for (const x of [-0.235, 0.235]) p.add(plate([[-0.09, -0.02], [0, -0.1], [0.12, -0.04], [EAR[0] + 0.075, EAR[1] - 0.01], [EAR[0] + 0.04, EAR[1] + 0.07], [EAR[0] - 0.05, EAR[1] + 0.06]], x - 0.02, x + 0.02), BODY);
  for (const s of [1, -1]) p.add(bar(0.2, 0.37, 0.026, 10), GROUND, place(0, EAR[1], EAR[0], 0, s > 0 ? 0 : Math.PI));
  p.add(turned([[-0.25, 0.05], [-0.25, 0.085], [0.25, 0.085], [0.25, 0.05]], 14), CAST);
  p.add(plate(band(curve.slice(2), 0.03), -0.18, 0.18), BODY);
  return p;
}
/** A tire with its tractor lugs and a dished rim. Its axle is x, and its outside faces +x. */
export function bigWheel(steps: number) {
  const p = new Piece();
  const w = 0.375;
  p.add(turned([[-w * 0.8, 0.42], [-w, 0.55], [-w * 0.98, 0.76], [-w * 0.82, 0.862], [w * 0.82, 0.862], [w * 0.98, 0.76], [w, 0.55], [w * 0.8, 0.42]], steps), RUBBER);
  // Lugs run in from both shoulders at 45 degrees and stop short of the middle, alternating sides.
  const n = 22;
  for (let i = 0; i < n; i++)
    for (const s of [1, -1]) {
      const a = ((i + (s > 0 ? 0 : 0.5)) / n) * TAU;
      const lug = box(0.36, 0.06, 0.062, 0.012).applyMatrix4(place(s * 0.17, 0, 0, 0, s * 0.62)).applyMatrix4(place(0, TYRE - 0.027, 0));
      p.add(lug, RUBBER, place(0, 0, 0, a));
    }
  p.add(turned([[-0.3, 0.41], [-0.3, 0.44], [0.3, 0.44], [0.3, 0.41], [0.06, 0.38], [0.02, 0.2], [0.1, 0.16], [0.1, 0], [-0.02, 0], [-0.02, 0.38]], steps), BODY);
  for (let i = 0; i < 8; i++) p.add(bar(0.02, 0.09, 0.022, 6), STEEL, place(0, 0.27 * Math.sin((i / 8) * TAU), 0.27 * Math.cos((i / 8) * TAU)));
  return p;
}

/* ---------- Pickups ---------- */
/** A crew-cab pickup, 5.9 m long. It faces +x and stands on y = 0, with its paint left for the livery. */
export function pickup() {
  const p = new Piece();
  const coat = paint(LIVERY);
  const [f, r, R] = [1.86, -1.82, 0.46];
  const arch = (x: number): Point[] => Array.from({ length: 9 }, (_, i) => [x + R * Math.cos((i / 8) * Math.PI), 0.42 + R * Math.sin((i / 8) * Math.PI)]);
  // The flanks from bumper to tailgate with the wheel openings cut in.
  const flank: Point[] = [[2.72, 0.42], ...arch(f), ...arch(r), [-2.86, 0.5], [-2.88, 1.2], [1.0, 1.22], [2.5, 1.12], [2.76, 0.95]];
  for (const s of [1, -1]) p.add(side(flank, s * 0.93 - 0.05, s * 0.93 + 0.05), coat);
  p.add(skin([[1.02, 1.2, 1.88], [1.9, 1.19, 1.84], [2.55, 1.12, 1.74], [2.76, 0.96, 1.6]].map(([x, y, w]) => ({ x: x!, loop: rounded(w!, 0.14, 0.05, 0, y! - 0.02, 2) }))), coat);
  p.put(box(0.1, 0.5, 1.62, 0.04), BLACK, 2.74, 0.82, 0).put(box(0.16, 0.2, 1.94, 0.05), CHROME, 2.86, 0.52, 0).put(box(0.12, 0.18, 1.9, 0.04), CHROME, -2.92, 0.56, 0);
  for (let i = 0; i < 4; i++) p.put(box(0.03, 0.03, 1.2, 0.008), CHROME, 2.8, 0.72 + i * 0.09, 0);
  for (const s of [1, -1]) p.put(box(0.08, 0.2, 0.26, 0.03), LAMP, 2.77, 0.88, s * 0.75).put(box(0.05, 0.34, 0.12, 0.02), { colour: "#8c1710", rough: 0.15, metal: 0, glow: 0.12 }, -2.9, 0.98, s * 0.86);
  // Cab: glass leaning in under a painted roof, with the posts between the windows.
  const house = (x: number, y: number, w: number): [number, number, number] => [x, y, w];
  const rows = [house(1.12, 1.2, 1.84), house(0.32, 1.88, 1.46), house(-1.08, 1.9, 1.46), house(-1.28, 1.2, 1.84)];
  const [a, b, c, d] = rows as [[number, number, number], [number, number, number], [number, number, number], [number, number, number]];
  p.add(
    plate([[-0.92, 1.18], [0.92, 1.18], [0.73, 1.86], [-0.73, 1.86]], -1.12, 0.36),
    GLASS,
  );
  p.add(side([[a[0], a[1]], [b[0], b[1]], [b[0] - 0.1, b[1]], [a[0] - 0.4, a[1]]], -0.7, 0.7), GLASS);
  p.add(skin([[-1.14, 1.4], [-0.95, 1.47], [0.2, 1.47], [0.42, 1.38]].map(([x, w]) => ({ x: x!, loop: rounded(w!, 0.08, 0.035, 0, 1.9, 2) }))), coat);
  for (const s of [1, -1]) {
    const post = (x0: number, x1: number) => p.add(pipe([V(x0, 1.2, s * 0.925), V(x1, 1.89, s * 0.725)], 0.035, 5), coat);
    post(a[0], b[0]);
    post(-0.1, -0.16);
    post(d[0], c[0]);
    p.put(box(0.12, 0.18, 0.24, 0.03), BLACK, 0.86, 1.32, s * 1.08);
    for (const x of [0.1, -0.86]) p.put(box(0.16, 0.03, 0.03, 0.01), CHROME, x, 1.08, s * 0.985);
    p.put(box(1.9, 0.06, 0.16, 0.02), BLACK, 0.02, 0.4, s * 0.93);
  }
  // The bed is open, with its wheel wells inside.
  p.put(box(1.66, 0.05, 1.78, 0.01), DARK, -2.04, 0.78, 0).put(box(0.05, 0.62, 1.8, 0.01), coat, -1.3, 0.92, 0).put(box(0.06, 0.6, 1.8, 0.02), coat, -2.84, 0.9, 0);
  for (const s of [1, -1]) p.put(box(0.9, 0.28, 0.22, 0.04), DARK, r, 0.92, s * 0.78);
  p.put(box(4.9, 0.24, 0.9, 0.04), BLACK, 0, 0.5, 0);
  for (const x of [f, r]) {
    p.add(bar(-0.8, 0.8, 0.05, 8), CAST, across(x, 0.41));
    for (const s of [1, -1])
      p.add(turned([[-0.13, 0.25], [-0.14, 0.38], [-0.11, 0.41], [0.11, 0.41], [0.14, 0.38], [0.13, 0.25]], 22), RUBBER, place(x, 0.41, s * 0.86, 0, -s * UP)).add(
        plate(circle(0.25, 18), 0.06, 0.09, Array.from({ length: 6 }, (_, i) => circle(0.05, 6, 0.15 * Math.cos((i / 6) * TAU), 0.15 * Math.sin((i / 6) * TAU)))),
        CHROME,
        place(x, 0.41, s * 0.86, 0, -s * UP),
      );
  }
  return p;
}
