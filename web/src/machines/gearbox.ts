/**
 * The ten-speed gearbox, cut open on the right-hand side. Two countershafts share the load, as they do in the boxes log
 * trucks use. Every gear has the tooth count, profile shift and centre distance the Rust gearbox drives through, and a
 * gear only carries torque when its collar has slid over and its 28 teeth sit in the gear's own.
 */
import type { Object3D } from "three";
import { CRANK_Y, type Read } from "./engine";
import type { Workshop } from "./metal";
import { ALLOY, BRASS, CAST, CUT, GROUND, Piece, STEEL, arc, band, bar, bolt, box, circle, gear, paint, place, plate, ring, turned, type Cutter, type Point } from "./parts";

const TAU = Math.PI * 2;
const M = 0.004;
const APART = 0.16;
/** Tooth counts, from the front of the box to the back. The Rust gearbox has the same table. */
const HEAD: [number, number] = [34, 46];
const SPEEDS: [number, number][] = [[56, 23], [52, 28], [46, 34], [40, 40]];
const LOW: [[number, number], [number, number]] = [[28, 52], [56, 23]];
/** Where the middle of each gear and collar stands along the truck. */
const AT = { head: 4.155, speeds: [3.902, 3.94, 4.03, 4.065], back: 3.76, low: 3.668, collars: [4.11, 3.985, 3.857, 3.715] };
const [FRONT, WALL, REAR] = [4.207, 3.815, 3.62];
const HALF = 0.013;
const TRAVEL = 0.02;
export const OUTPUT_X = 3.5;

export async function gearbox(shop: Workshop, parent: Object3D, cut: Cutter, shifts: (a: number, b: number) => ArrayLike<number>, rest?: () => Promise<void>) {
  const home = shop.group(parent, 0, CRANK_Y, 0);
  const inside = shop.group(home);
  const add = (p: Piece, open = 0.6, to: Object3D = inside) => shop.add(to, p, { open, casts: false }).mesh;
  const tooth = (n: number, mate: number) => cut(n, M, shifts(n, mate)[0]!);
  const dogs = cut(28, 0.003, 0, { steps: 3 });
  /** The gaps in a gear that a collar's teeth slide into, on the side the collar comes from. */
  const pocket: Point[] = (() => {
    const gap = cut(28, 0.003, 0, { internal: true, steps: 3 });
    return Array.from({ length: 28 }, (_, k) => {
      const [c, s] = [Math.cos((k / 28) * TAU), Math.sin((k / 28) * TAU)];
      return gap.map(([x, y]): Point => [x * c - y * s, x * s + y * c]);
    }).flat();
  })();
  /** A gear on the main shaft, hollowed on one side to take a collar. */
  const hollow = (p: Piece, x: number, teeth: number, mate: number, side: number) => {
    const from = tooth(teeth, mate);
    const mid = x - side * 0.002;
    const [a, b] = side > 0 ? [mid, x + HALF] : [x - HALF, mid];
    const [c, d] = side > 0 ? [x - HALF, mid] : [mid, x + HALF];
    p.add(gear(from, teeth, c, d, 0.0262), STEEL).add(gear(from, teeth, a, b, 0.0492), STEEL);
    p.add(plate(circle(0.0494, 56), a, b, [pocket]), GROUND);
  };
  const bearing = (p: Piece, x: number, r: number) => {
    p.add(ring(x - 0.01, x + 0.01, r + 0.022, r + 0.016, 36), GROUND).add(ring(x - 0.01, x + 0.01, r + 0.006, r, 32), GROUND);
    for (let i = 0; i < 14; i++) p.put(bar(-0.008, 0.008, 0.0048, 10, 0.0006), GROUND, x, (r + 0.011) * Math.sin((i / 14) * TAU), (r + 0.011) * Math.cos((i / 14) * TAU));
  };

  /* Input shaft with the gear that drives both countershafts. */
  const input = new Piece();
  input.add(bar(4.142, 4.45, 0.0235, 24), GROUND);
  hollow(input, AT.head, HEAD[0], HEAD[1], -1);
  bearing(input, 4.196, 0.0235);
  const inputMesh = add(input);
  // Some of the box's turns took 100 to 185 ms at phone size with the processor slowed four times.
  await rest?.();

  /* A countershaft: every gear on it is fixed, and the second one is the same part turned half way round. */
  const counter = new Piece();
  counter.add(turned([[3.8, 0], [3.8, 0.02], [3.83, 0.02], [3.835, 0.027], [4.17, 0.027], [4.175, 0.02], [4.206, 0.02], [4.206, 0]], 28), GROUND);
  counter.add(gear(tooth(HEAD[1], HEAD[0]), HEAD[1], AT.head - 0.014, AT.head + 0.014, 0.026), STEEL);
  SPEEDS.forEach(([main, own], i) => counter.add(gear(tooth(own, main), own, AT.speeds[i]! - 0.0135, AT.speeds[i]! + 0.0135, 0.026), STEEL));
  bearing(counter, 4.196, 0.02);
  bearing(counter, WALL, 0.02);
  const counterShape = counter.build();
  const counters = [1, -1].map((side) => {
    const mesh = shop.add(inside, counterShape, { open: 0.6, casts: false }).mesh;
    mesh.position.z = side * APART;
    return mesh;
  });

  await rest?.();
  /* Main shaft, splined for the collars, with the gear that feeds the back half. */
  const main = new Piece();
  const spline = cut(28, 0.0017, 0, { steps: 3 });
  main.add(bar(3.735, 4.136, 0.0225, 28), GROUND);
  for (const x of AT.collars.slice(0, 3)) main.add(gear(spline, 28, x - 0.024, x + 0.024, 0.02), GROUND);
  hollow(main, AT.back, LOW[0][0], LOW[0][1], -1);
  bearing(main, WALL, 0.0225);
  const mainMesh = add(main);
  await rest?.();

  /* First to fourth ride loose on the main shaft until a collar takes one. */
  const loose: ReturnType<typeof add>[] = [];
  for (const [i, [teeth, mate]] of SPEEDS.entries()) {
    const p = new Piece();
    const [c, way] = [[2, -1], [1, 1], [1, -1], [0, 1]][i] as [number, number];
    void c;
    // A collar that slides back comes from in front of the gear.
    hollow(p, AT.speeds[i]!, teeth, mate, way);
    p.add(ring(AT.speeds[i]! - HALF, AT.speeds[i]! + HALF, 0.0262, 0.0228, 28, 0.0002), BRASS);
    loose.push(add(p));
    if (i === 1) await rest?.();
  }

  await rest?.();
  /* Back half: two more countershafts, the low gear, and the output shaft. */
  const behind = new Piece();
  behind.add(turned([[3.6, 0], [3.6, 0.02], [3.64, 0.02], [3.645, 0.027], [3.79, 0.027], [3.795, 0.0175], [3.8, 0.0175], [3.8, 0]], 28), GROUND);
  behind.add(gear(tooth(LOW[0][1], LOW[0][0]), LOW[0][1], AT.back - 0.0135, AT.back + 0.0135, 0.026), STEEL);
  behind.add(gear(tooth(LOW[1][1], LOW[1][0]), LOW[1][1], AT.low - 0.0145, AT.low + 0.0145, 0.026), STEEL);
  bearing(behind, REAR, 0.02);
  const behindShape = behind.build();
  const behinds = [1, -1].map((side) => {
    const mesh = shop.add(inside, behindShape, { open: 0.6, casts: false }).mesh;
    mesh.position.z = side * APART;
    return mesh;
  });
  await rest?.();
  const low = new Piece();
  hollow(low, AT.low, LOW[1][0], LOW[1][1], 1);
  const lowMesh = add(low);
  const output = new Piece();
  output.add(bar(OUTPUT_X + 0.02, 3.742, 0.0225, 28), GROUND).add(gear(spline, 28, AT.collars[3]! - 0.024, AT.collars[3]! + 0.024, 0.02), GROUND);
  bearing(output, REAR, 0.0225);
  const outputMesh = add(output);
  await rest?.();

  /* Collars, the forks that push them, and the rails the forks ride on. */
  const collar = new Piece();
  collar.add(gear(dogs, 28, -0.022, 0.022, 0.0252), GROUND);
  for (const s of [-1, 1]) collar.add(ring(s * 0.0085 - 0.0025, s * 0.0085 + 0.0025, 0.062, 0.04, 40), GROUND);
  const collarShape = collar.build();
  const fork = new Piece();
  fork.add(plate([...arc(0.0665, Math.PI * 0.08, Math.PI * 0.92, 20), ...arc(0.05, Math.PI * 0.92, Math.PI * 0.08, 20)], -0.0052, 0.0052), paint("#b8862f"));
  fork.add(plate([[-0.011, 0.062], [0.011, 0.062], [0.009, 0.135], [-0.009, 0.135]], -0.0052, 0.0052), paint("#b8862f"));
  fork.add(ring(-0.016, 0.016, 0.017, 0.0092, 24).translate(0, 0.146, 0), paint("#b8862f"));
  const forkShape = fork.build();
  const collars = AT.collars.map((x) => {
    const g = shop.group(inside, x);
    shop.add(g, forkShape, { open: 0.6, casts: false });
    return { g, x, mesh: shop.add(g, collarShape, { open: 0.6, casts: false }).mesh };
  });

  await rest?.();
  /* The left half of the case, and the walls that carry the bearings. */
  const shell = new Piece(0);
  const half: Point[] = [[0, 0.195], [-0.13, 0.195], [-0.265, 0.12], [-0.285, 0.05], [-0.285, -0.07], [-0.25, -0.15], [-0.15, -0.2], [0, -0.205]];
  shell.add(plate(band(half, 0.012), 3.61, 4.215), ALLOY);
  const outline: Point[] = [...half, [0, -0.045], ...arc(0.045, -Math.PI / 2, -Math.PI * 1.5, 14), [0, 0.045]];
  for (const x of [FRONT, WALL, REAR]) shell.add(plate(outline, x - 0.0095, x + 0.0095, [circle(0.0425, 28, -APART, 0)]), ALLOY);
  for (const y of [0.146]) shell.add(bar(3.63, 4.2, 0.009, 16).translate(0, y, 0), GROUND);
  // Ribs, a sump plug and the bolts round the joint.
  for (let i = 0; i < 7; i++) shell.add(plate([[-0.284, 0.05], [-0.296, 0.05], [-0.296, -0.07], [-0.26, -0.155], [-0.25, -0.15], [-0.284, -0.07]], 3.68 + i * 0.075, 3.688 + i * 0.075), ALLOY);
  const shellMesh = add(shell, 0.8);
  void shellMesh;
  await rest?.();

  const closed = new Piece();
  const other = half.map(([z, y]): Point => [-z, y]);
  closed.add(plate(band(other, 0.012), 3.61, 4.215), ALLOY);
  for (const x of [4.209, 3.616]) closed.add(plate([[0, -0.2], ...other, [0, 0.19]], x - 0.006, x + 0.006), ALLOY);
  for (let i = 0; i < 7; i++) closed.add(plate(other.slice(2, 6).flatMap(([z, y], k, a): Point[] => (k ? [] : [...a, ...a.map(([u, w]): Point => [u + 0.011, w]).reverse()])), 3.68 + i * 0.075, 3.688 + i * 0.075), ALLOY);
  closed.add(box(0.24, 0.05, 0.16, 0.012).translate(3.99, 0.215, 0), CAST);
  for (let i = 0; i < 5; i++) for (const z of [-0.065, 0.065]) closed.add(bolt(0.007).applyMatrix4(place(3.89 + i * 0.05, 0.24, z, 0, 0, Math.PI / 2)), STEEL);
  void CUT;
  shop.add(home, closed, { coat: "ghost" });

  return {
    inside,
    pose(read: Read) {
      inputMesh.rotation.x = -read("input");
      mainMesh.rotation.x = -read("main");
      outputMesh.rotation.x = -read("output");
      lowMesh.rotation.x = -read("low");
      counters.forEach((m, i) => (m.rotation.x = -(read("counter") + i * Math.PI)));
      behinds.forEach((m, i) => (m.rotation.x = -(read("behind") + i * Math.PI)));
      loose.forEach((m, i) => (m.rotation.x = -read(`loose${i}`)));
      collars.forEach(({ g, x, mesh }, i) => {
        g.position.x = x - read(`collar${i}`) * TRAVEL;
        mesh.rotation.x = -read(i < 3 ? "main" : "output");
      });
    },
  };
}
