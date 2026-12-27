/**
 * The log truck as a fleet sees it: the same cab, hood, chassis and trailer as the truck you can open up, without the
 * parts too small to see from the air. Every tractor, trailer and wheel is one shape drawn many times.
 */
import { pace } from "../figures/lib";
import { HALF_TRACK, TIRE } from "./axles";
import { box, BLACK, CAST, CHROME, circle, paint, Piece, place, plate, RUBBER, turned } from "./parts";
import { cab, DECK, frameRails, HITCH, hood, LOGS_AT, logMesh, outfitting, POLISHED, stack, STEER_X, trailering, TRAILER } from "./truck";

/** Bodywork in this colour takes the colour of its own truck. */
export const LIVERY = "#ff00ff";
/** From the middle of the drives to the front bumper and to the end of the trailer. */
export const FRONT = 6.55;
export const REAR = 11.95;
export { HITCH, STEER_X };

export function tractor() {
  const p = new Piece();
  for (const _ of tractoring(p));
  return p;
}
/** `tractor` a part at a time: it yields after the frame, each side's fittings and the rest of them, the cab and the hood. */
export function* tractoring(p: Piece) {
  frameRails(p, p, p, false);
  yield;
  yield* outfitting(p, false);
  yield;
  cab(p, p, p, paint(LIVERY));
  yield;
  hood(p, p, paint(LIVERY));
  yield;
  // The engine and transmission, as much as shows from below and behind.
  p.put(box(1.5, 0.85, 0.62, 0.08), CAST, 5.35, 1.2, 0).put(box(0.9, 0.5, 0.46, 0.08), CAST, 4.0, 0.92, 0);
  for (const x of [0.66, -0.66]) p.put(box(0.42, 0.42, 0.42, 0.14), CAST, x, TIRE, 0).put(box(0.13, 0.13, 1.5, 0.02), CAST, x, TIRE, 0);
  p.put(box(0.11, 0.09, 1.6, 0.02), CAST, STEER_X, TIRE - 0.06, 0);
}
/** Measured from its kingpin. */
export function trailer() {
  const p = new Piece();
  for (const _ of trailing(p));
  return p;
}
/** `trailer` a part at a time, as `trailering` makes its body. */
export function* trailing(p: Piece) {
  yield* trailering(p);
  for (const x of TRAILER) p.put(box(0.13, 0.13, 1.5, 0.02), CAST, x, TIRE, 0);
}
const tire = (p: Piece, x: number, sides: number) =>
  p.add(turned([[x - 0.105, 0.314], [x - 0.128, 0.345], [x - 0.1405, 0.43], [x - 0.124, 0.51], [x - 0.104, 0.552], [x + 0.104, 0.552], [x + 0.124, 0.51], [x + 0.1405, 0.43], [x + 0.128, 0.345], [x + 0.105, 0.314]], sides), RUBBER);
/** A wheel about x with its outside toward +x: one tire on the steer axle, two on the others. */
export function wheel(dual: boolean, sides: number) {
  const p = new Piece();
  const [m, disc] = dual ? [0.165, -0.142] : [0, 0.055];
  const d = m + disc;
  tire(p, m, sides);
  if (dual) tire(p, -0.165, sides);
  p.add(turned([[m - 0.118, 0.33], [m - 0.1, 0.314], [m, 0.305], [m + 0.1, 0.314], [m + 0.118, 0.33], [m + 0.106, 0.302], [m, 0.293], [m - 0.106, 0.302]], sides), POLISHED);
  const hand = Array.from({ length: 10 }, (_, i) => circle(0.03, 6, 0.226 * Math.cos((i / 10) * Math.PI * 2), 0.226 * Math.sin((i / 10) * Math.PI * 2)));
  p.add(plate(circle(0.292, sides), d - 0.011, d + 0.011, hand), POLISHED);
  p.add(plate(circle(0.29, 12), d - 0.09, d - 0.08), BLACK);
  p.add(turned([[d, 0], [d, 0.19], [d + 0.045, 0.185], [d + 0.045, 0.11], [d + 0.13, 0.085], [d + 0.15, 0.06], [d + 0.15, 0]], 10), CHROME);
  return p;
}
/** Where each wheel stands: along the truck, out to the side, whether it is a dual, steers, and belongs to the trailer. */
export const WHEELS = [
  ...[1, -1].map((s) => ({ x: STEER_X, z: s * 1.03, s, dual: false, steers: true, towed: false })),
  ...[0.66, -0.66].flatMap((x) => [1, -1].map((s) => ({ x, z: s * HALF_TRACK, s, dual: true, steers: false, towed: false }))),
  ...TRAILER.flatMap((x) => [1, -1].map((s) => ({ x, z: s * HALF_TRACK, s, dual: true, steers: false, towed: true }))),
];
export { TIRE };

/** Thickness of the butts for each product, in metres of radius: the thinnest, and how much thicker they run. */
export const SIZES = { saw: [0.165, 0.05], chip: [0.115, 0.035], pulp: [0.082, 0.03] } as const;
/** A load of one product, settled between the standards. Placed from the kingpin. */
export async function load(kind: keyof typeof SIZES, dice: () => number) {
  const [thin, spread] = SIZES[kind];
  const logs = await pace(stack(24500, dice, thin, spread), 12);
  const { g } = logMesh(logs, kind === "pulp" ? 7 : 10, kind === "pulp" ? 2 : 4);
  g.applyMatrix4(place(LOGS_AT, DECK, 0));
  return g;
}
