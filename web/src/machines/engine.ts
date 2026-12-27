/**
 * A 15-litre in-line six and its twin-plate clutch, cut open along the middle on the right-hand side.
 *
 * Bore, stroke and rod are the ones the Rust engine burns fuel in (137, 169 and 262 mm). The crank turns two camshafts
 * at half speed through a train of gears whose teeth come from FrankenSim, and each cam lobe is the exact shape that
 * lifts a flat follower the way the valves open in the engine model, so nothing slides through anything.
 */
import type { BufferGeometry, Object3D } from "three";
import type { Workshop } from "./metal";
import { ALLOY, BLACK, BLOCK, BRASS, CAST, CHROME, CUT, GROUND, LINING, Piece, STEEL, V, arc, band, bar, bolt, box, circle, coil, cutFaces, gear, paint, pipe, place, plate, ring, turned, type Cutter, type Point } from "./parts";

const TAU = Math.PI * 2;
/** The crank's height above the road, and how far forward of the drive axles each cylinder stands. */
export const CRANK_Y = 0.9;
export const cylinder = (i: number) => 5.56 - 0.166 * i;
const THROW = 0.0845;
const ROD = 0.262;
const DECK = 0.4335;
/** When each cylinder fires, in thirds of a turn: 1-5-3-6-2-4. */
const FIRES = [0, 4, 2, 5, 1, 3];
/** Valves lean out by ten degrees. A cam sits at the end of each stem and pushes on a flat bucket. */
const LEAN = (10 * Math.PI) / 180;
const SEAT = 0.034;
const TO_CAM = 0.219;
const CAM_BASE = 0.042;
const LIFT = 0.011;
const CAM_Z = SEAT + TO_CAM * Math.sin(LEAN);
const CAM_Y = DECK + TO_CAM * Math.cos(LEAN);

/** The angle of the second gear of a pair whose first stands at `a`. Its teeth sit in the first one's gaps. */
export const follow = (a: number, first: number, second: number, toward: number) => toward + Math.PI + Math.PI / second - ((a - toward) * first) / second;
const toward = ([z, y]: Point, [w, u]: Point) => Math.atan2(u - y, w - z);

export type Read = (name: string) => number;
/** How far open a valve is, 0 to 1, at an angle past the top of its cylinder's firing stroke. From the Rust engine. */
export type Lift = (inlet: boolean, at: number) => number;

/* ---------- Timing gears ---------- */
const M = 0.004;
const [CRANK_T, BIG_T, SMALL_T, HIGH_T, CAM_T] = [36, 72, 36, 74, 36];
const cams: [Point, Point] = [[-CAM_Z, CAM_Y], [CAM_Z, CAM_Y]];
const first: Point = [-0.0375, Math.sqrt((((CRANK_T + BIG_T) * M) / 2) ** 2 - 0.0375 ** 2)];
const second: Point = (() => {
  const d = ((SMALL_T + HIGH_T) * M) / 2;
  const [dz, dy] = [cams[0][0] - first[0], cams[0][1] - first[1]];
  const half = Math.hypot(dz, dy) / 2;
  const off = Math.sqrt(Math.max(0, d * d - half * half));
  return [first[0] + dz / 2 - (dy / half / 2) * off, first[1] + dy / 2 + (dz / half / 2) * off];
})();
/** Every gear in the train for an angle of the crank, which may run on to two turns. */
function train(crank: number) {
  const one = follow(crank, CRANK_T, BIG_T, toward([0, 0], first));
  const two = follow(one, SMALL_T, HIGH_T, toward(first, second));
  const out = follow(two, HIGH_T, CAM_T, toward(second, cams[0]));
  return { one, two, out, into: follow(out, CAM_T, CAM_T, 0) };
}

/** The outline of a cam that lifts a flat follower by exactly `rise` at each angle. */
function lobe(rise: (angle: number) => number, n = 120): Point[] {
  const h = (a: number) => CAM_BASE + rise(a);
  return Array.from({ length: n }, (_, i) => {
    const a = (i / n) * TAU;
    const slope = (h(a + 1e-3) - h(a - 1e-3)) / 2e-3;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    return [h(a) * c - slope * s, h(a) * s + slope * c];
  });
}

export async function engine(shop: Workshop, parent: Object3D, cut: Cutter, lift: Lift, rest?: () => Promise<void>) {
  const home = shop.group(parent, 0, CRANK_Y, 0);
  const inside = shop.group(home);
  const [front, back] = [5.66, 4.638];
  const add = (p: Piece | BufferGeometry, to: Object3D = inside, open = 0.55) => shop.add(to, p, { open, casts: false });

  /* Crankshaft, flywheel and the half of the clutch that turns with them. */
  const crank = new Piece();
  const web: Point[] = [...arc(0.06, -0.45, Math.PI + 0.45, 18, 0, THROW), ...arc(0.121, Math.PI + 0.62, TAU - 0.62, 16)];
  for (let i = 0; i < 6; i++) {
    crank.frame(place(cylinder(i), 0, 0, (FIRES[i]! * TAU) / 3));
    crank.put(bar(-0.03, 0.03, 0.045, 28), GROUND, 0, THROW, 0);
    for (const s of [-1, 1]) crank.add(plate(web, s * 0.0415 - 0.0125, s * 0.0415 + 0.0125), STEEL);
  }
  crank.frame();
  for (let i = 0; i < 7; i++) crank.put(bar(-0.0295, 0.0295, 0.054, 30), GROUND, cylinder(i) + 0.083, 0, 0);
  crank.add(bar(5.67, 5.86, 0.034), GROUND);
  crank.add(gear(cut(CRANK_T, M, 0), CRANK_T, 5.677, 5.703, 0.03), STEEL);
  crank.add(turned([[5.775, 0.03], [5.775, 0.118], [5.79, 0.125], [5.808, 0.125], [5.808, 0.09], [5.823, 0.085], [5.823, 0.1], [5.856, 0.1], [5.856, 0.03]], 44), BLACK);
  crank.add(turned([[4.627, 0.03], [4.627, 0.212], [4.6, 0.212], [4.596, 0.2], [4.592, 0.2], [4.592, 0.06], [4.61, 0.03]], 60), CAST);
  crank.add(gear(cut(118, 0.0037, 0, { steps: 3 }), 118, 4.602, 4.624, 0.2), STEEL);
  for (let i = 0; i < 8; i++) crank.put(bolt(0.008), STEEL, 4.6, 0.045 * Math.sin((i / 8) * TAU), 0.045 * Math.cos((i / 8) * TAU), 0, Math.PI);
  crank.add(ring(4.553, 4.565, 0.199, 0.105, 48), CAST);
  crank.add(ring(4.467, 4.473, 0.196, 0.09, 48), STEEL);
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * TAU + 0.2;
    crank.put(box(0.13, 0.05, 0.007), STEEL, 4.533, 0.203 * Math.sin(a), 0.203 * Math.cos(a), Math.PI / 2 - a + Math.PI / 2);
    crank.put(bar(4.585, 4.462, 0.007, 8, 0.001), STEEL, 0, 0.187 * Math.sin(a + 0.3), 0.187 * Math.cos(a + 0.3));
  }
  const crankMesh = add(crank).mesh;
  await rest?.();

  const pressure = new Piece();
  pressure.add(ring(4.513, 4.527, 0.197, 0.105, 48), CAST);
  for (let i = 0; i < 12; i++) {
    const a = (i / 12) * TAU;
    pressure.put(box(0.006, 0.1, 0.016), STEEL, 4.488, 0.105 * Math.sin(a), 0.105 * Math.cos(a), Math.PI / 2 - a);
  }
  const pressureMesh = add(pressure).mesh;
  const release = new Piece();
  release.add(ring(4.44, 4.475, 0.06, 0.034, 32), GROUND).add(ring(4.425, 4.445, 0.048, 0.034, 32), CAST);
  const releaseMesh = add(release).mesh;
  await rest?.();

  /* The half of the clutch that turns with the gearbox. */
  const discs = new Piece();
  for (const x of [4.578, 4.54]) {
    discs.add(ring(x - 0.0015, x + 0.0015, 0.19, 0.03, 40), STEEL);
    for (let i = 0; i < 6; i++) {
      const from = (i / 6) * TAU;
      const pad: Point[] = [...arc(0.197, from, from + 0.62, 8), ...arc(0.127, from + 0.62, from, 8)];
      discs.add(plate(pad, x - 0.009, x + 0.009), i % 2 ? LINING : BRASS);
      discs.frame(place(x, 0.078 * Math.sin(from + 0.3), 0.078 * Math.cos(from + 0.3), -(from + 0.3)));
      discs.put(coil(0.011, 0.003, 0.04, 6, 10), STEEL, 0, -0.02, 0);
      discs.frame();
    }
    discs.add(ring(x - 0.018, x + 0.018, 0.05, 0.025, 28), STEEL);
  }
  discs.add(gear(cut(20, 0.0025, 0), 20, 4.43, 4.61, 0.012), GROUND);
  const discMesh = add(discs).mesh;

  await rest?.();
  /* Pistons and rods. All six share one shape. */
  const R = 0.0682;
  const piston = new Piece().frame(place(0, 0, 0, 0, 0, Math.PI / 2));
  const groove = (h: number, w: number): Point[] => [[h, R], [h, R - 0.005], [h - w, R - 0.005], [h - w, R]];
  piston.add(
    turned([[0.066, 0], [0.065, 0.018], [0.061, 0.032], [0.066, 0.044], [0.083, 0.047], [0.083, R - 0.001], [0.082, R], ...groove(0.074, 0.004), ...groove(0.063, 0.003), ...groove(0.053, 0.005), [-0.043, R], [-0.045, R - 0.002], [-0.045, R - 0.009], [0.03, R - 0.01], [0.036, 0.02], [0.036, 0]], 48),
    ALLOY,
  );
  for (const [h, w] of [[0.074, 0.004], [0.063, 0.003], [0.053, 0.005]] as const) piston.add(ring(h - w + 0.0004, h - 0.0004, R + 0.0004, R - 0.0045, 48, 0.0004), CHROME);
  piston.frame().add(bar(-0.052, 0.052, 0.0265, 24), GROUND);
  const pistonShape = piston.build();
  const rod = new Piece();
  rod.add(ring(-0.0265, 0.0265, 0.064, 0.0468, 36), STEEL).add(ring(-0.0265, 0.0265, 0.0468, 0.0452, 36, 0.0002), BRASS);
  rod.put(ring(-0.021, 0.021, 0.038, 0.0268, 28), STEEL, 0, ROD, 0);
  rod.add(plate([[-0.03, 0.045], [0.03, 0.045], [0.019, 0.236], [-0.019, 0.236]], -0.005, 0.005), STEEL);
  for (const s of [-1, 1]) {
    rod.add(plate([[s * 0.036, 0.05], [s * 0.028, 0.055], [s * 0.017, 0.236], [s * 0.024, 0.236]], -0.0155, 0.0155), STEEL);
    rod.put(box(0.05, 0.05, 0.02, 0.004), STEEL, 0, -0.004, s * 0.062);
    for (const x of [-0.014, 0.014]) rod.add(pipe([V(x, -0.037, s * 0.062), V(x, 0.034, s * 0.062)], 0.0065, 6), BLACK);
  }
  const rodShape = rod.build();
  const flame = new Piece().frame(place(0, 0, 0, 0, 0, Math.PI / 2));
  flame.add(bar(0, 1, 0.066, 24, 0.0001), { ...BLACK, metal: 0 });
  const flameShape = flame.build();
  const each = FIRES.map((_, i) => {
    const pistonMesh = add(pistonShape).mesh;
    const rodMesh = add(rodShape).mesh;
    const gas = add(flameShape);
    pistonMesh.position.x = rodMesh.position.x = gas.mesh.position.x = cylinder(i);
    return { piston: pistonMesh, rod: rodMesh, gas };
  });

  await rest?.();
  /* The block, cut along the middle: its left half, with a third taken out of each liner. */
  const block = new Piece(0);
  const wall: Point[] = [[-0.137, DECK - 0.002], [-0.137, 0.17], [-0.205, 0.06], [-0.205, -0.1]];
  block.add(plate(band(wall, 0.014), back, front), BLOCK);
  for (let i = 0; i < 7; i++) {
    const x = cylinder(i) + 0.083;
    block.add(plate([[0, 0.14], [0, DECK - 0.002], [-0.135, DECK - 0.002], [-0.135, 0.14]], x - 0.0055, x + 0.0055), BLOCK);
    block.add(plate([[0, 0.16], ...arc(0.0565, Math.PI / 2, (Math.PI * 3) / 2, 14), [0, -0.085], [-0.09, -0.085], [-0.1, -0.03], [-0.2, -0.06], [-0.2, 0.06], [-0.135, 0.17]], x - 0.013, x + 0.013), BLOCK);
    block.put(turned([[-0.013, 0.0545], [-0.013, 0.0566], [0.013, 0.0566], [0.013, 0.0545]], 24, Math.PI / 2, (Math.PI * 3) / 2), BRASS, x, 0, 0);
  }
  const deck: Point[] = [[0, -front], [-0.14, -front], [-0.14, -back], [0, -back]];
  for (let i = 5; i >= 0; i--) deck.push(...arc(0.0832, -Math.PI / 2, -Math.PI * 1.5, 14, 0, -cylinder(i)));
  block.frame(place(0, 0, 0, 0, 0, Math.PI / 2)).add(plate(deck, DECK - 0.024, DECK - 0.002), BLOCK).frame();
  const liner: Point[] = [[0.135, 0.0688], [0.135, 0.0765], [0.392, 0.0765], [0.392, 0.0825], [DECK - 0.002, 0.0825], [DECK - 0.002, 0.0688]];
  for (let i = 0; i < 6; i++) {
    block.frame(place(cylinder(i), 0, 0, 0, 0, Math.PI / 2));
    block.add(turned(liner, 40, 0.98, TAU - 0.98), CAST).add(cutFaces(liner, 0.98, TAU - 0.98), CUT);
  }
  block.frame();
  const sump: Point[] = [[-0.2, -0.1], [-0.195, -0.2], [-0.17, -0.235], [0, -0.24]];
  block.add(plate(band(sump, 0.006), back + 0.02, front), BLACK);
  for (const x of [back + 0.024, front - 0.004]) block.add(plate([[0, -0.1], [-0.2, -0.1], ...sump.slice(1)], x - 0.004, x + 0.004), BLACK);
  // The head and its cover.
  block.add(plate([[0, DECK], [-0.142, DECK], [-0.142, 0.53], [-0.128, 0.545], [0, 0.545]], back + 0.01, front), CAST);
  const cover: Point[] = [[-0.132, 0.545], [-0.14, 0.69], [-0.12, 0.72], [0, 0.728]];
  block.add(plate(band(cover, 0.006), back + 0.012, front - 0.004), ALLOY);
  for (let i = 0; i < 7; i++) {
    const x = cylinder(i) + 0.083;
    for (const s of [-1, 1])
      block.add(plate([[s * 0.05, 0.545], [s * 0.094, 0.545], [s * 0.1, CAM_Y + 0.02], [s * 0.044, CAM_Y + 0.02]], x - 0.007, x + 0.007, [circle(0.0172, 16, s * CAM_Z, CAM_Y)]), ALLOY);
  }
  for (let i = 0; i < 6; i++) block.frame(place(cylinder(i), 0, 0, 0, 0, Math.PI / 2)).add(turned([[0.44, 0], [0.44, 0.006], [0.5, 0.012], [0.68, 0.014], [0.68, 0]], 16), BRASS);
  block.frame();
  add(block, inside, 0.75);

  await rest?.();
  /* The left-hand side, whole: exhaust manifold, turbocharger, starter and oil filters. */
  const left = new Piece();
  for (let i = 0; i < 6; i++) {
    const x = cylinder(i);
    left.add(pipe([V(x, 0.49, -0.14), V(x, 0.49, -0.2), V(x + (5.145 - x) * 0.12, 0.475, -0.235)], 0.026, 12), { ...CAST, colour: "#6a4a38" });
    left.put(box(0.07, 0.075, 0.012), CAST, x, 0.49, -0.147);
  }
  left.add(pipe([V(5.58, 0.475, -0.24), V(4.7, 0.475, -0.24)], 0.036, 14), { ...CAST, colour: "#6a4a38" });
  left.put(box(0.1, 0.1, 0.1, 0.02), { ...CAST, colour: "#6a4a38" }, 5.145, 0.54, -0.26);
  const snail = (x: number, r: number, wide: number, f = CAST) =>
    left.add(pipe(Array.from({ length: 25 }, (_, i) => V(x, 0.66 + r * Math.sin((i / 24) * 5.6), -0.28 + r * Math.cos((i / 24) * 5.6))), (t) => wide * (0.45 + 0.55 * t), 12), f);
  snail(5.2, 0.075, 0.045, { ...CAST, colour: "#6a4a38" });
  snail(5.04, 0.085, 0.045, ALLOY);
  left.put(bar(5.03, 5.21, 0.04, 20), CAST, 0, 0.66, -0.28);
  left.put(ring(4.96, 5.03, 0.055, 0.045, 24), ALLOY, 0, 0.66, -0.28);
  left.put(bar(4.66, 4.93, 0.055, 24), BLACK, 0, 0.0, -0.265).put(bar(4.7, 4.86, 0.026, 16), STEEL, 0, 0.075, -0.265);
  for (const x of [5.12, 5.26]) left.frame(place(x, 0, -0.27, 0, 0, Math.PI / 2)).add(turned([[-0.12, 0], [-0.12, 0.045], [-0.105, 0.05], [0.1, 0.05], [0.12, 0.035], [0.12, 0]], 24), paint("#d8d4c8"));
  left.frame().put(box(0.32, 0.06, 0.12, 0.015), CAST, 5.19, 0.14, -0.26);
  add(left, home, 0.8);

  await rest?.();
  /* Valves, springs and buckets, a pair at a time. */
  const valve = new Piece().frame(place(0, 0, 0, 0, 0, Math.PI / 2));
  valve.add(turned([[0.0005, 0], [0.0005, 0.0205], [0.004, 0.0215], [0.007, 0.0205], [0.016, 0.0085], [0.03, 0.0046], [0.158, 0.0046], [0.158, 0]], 24), GROUND);
  valve.add(turned([[0.148, 0.005], [0.148, 0.0165], [0.152, 0.0165], [0.156, 0.005]], 20), STEEL);
  valve.add(turned([[0.152, 0.0175], [0.152, 0.0195], [0.1765, 0.0195], [0.177, 0.019], [0.177, 0], [0.172, 0], [0.172, 0.0175]], 28), GROUND);
  const valveShape = valve.build();
  const [SPRING, FOOT] = [0.088, 0.06];
  const spring = new Piece().add(coil(0.0135, 0.0019, SPRING, 7), paint("#3f6f8a")).build();
  const valves = [true, false].flatMap((inlet) =>
    FIRES.flatMap((_, i) =>
      [-0.036, 0.036].map((dx) => {
        const s = inlet ? 1 : -1;
        const g = shop.group(inside, cylinder(i) + dx, DECK, s * SEAT);
        g.rotation.x = s * LEAN;
        const stem = add(valveShape, g).mesh;
        const coilMesh = add(spring, g).mesh;
        coilMesh.position.y = FOOT;
        return { name: `${inlet ? "intake" : "exhaust"}${i}`, stem, coil: coilMesh };
      }),
    ),
  );

  await rest?.();
  /* Camshafts. A lobe at angle t on the shaft meets its follower when the shaft has brought it round to face down. */
  const start = train(0);
  const camshaft = async (inlet: boolean) => {
    const way = inlet ? 1 : -1;
    const down = Math.atan2(-Math.cos(LEAN), inlet ? -Math.sin(LEAN) : Math.sin(LEAN));
    const zero = inlet ? start.into : start.out;
    const p = new Piece();
    p.add(bar(back + 0.02, 5.742, 0.0168, 20), GROUND);
    for (let i = 0; i < 6; i++) {
      const outline = lobe((t) => LIFT * lift(inlet, (((2 * way * (down - zero - t) - (FIRES[i]! * TAU) / 3) % (2 * TAU)) + 2 * TAU) % (2 * TAU)));
      for (const dx of [-0.036, 0.036]) p.add(plate(outline, cylinder(i) + dx - 0.0095, cylinder(i) + dx + 0.0095), GROUND);
      if (i === 2) await rest?.();
    }
    p.add(gear(cut(CAM_T, M, 0), CAM_T, 5.713, 5.737, 0.016), STEEL);
    const mesh = add(p).mesh;
    mesh.position.set(0, CAM_Y, way * CAM_Z);
    return mesh;
  };
  // Half a camshaft a turn: both, with the idlers, took 55 to 176 ms in one at phone size with the processor slowed four
  // times.
  const into = await camshaft(true);
  await rest?.();
  const out = await camshaft(false);
  await rest?.();
  const idler = (p: Piece, [z, y]: Point) => {
    const mesh = add(p).mesh;
    mesh.position.set(0, y, z);
    return mesh;
  };
  const one = idler(
    new Piece()
      .add(gear(cut(BIG_T, M, 0), BIG_T, 5.678, 5.702, 0.118), STEEL)
      .add(ring(5.685, 5.695, 0.12, 0.03, 44), STEEL)
      .add(gear(cut(SMALL_T, M, 0), SMALL_T, 5.713, 5.737, 0.026), STEEL)
      .add(ring(5.67, 5.742, 0.04, 0.022, 28), GROUND),
    first,
  );
  const two = idler(new Piece().add(gear(cut(HIGH_T, M, 0), HIGH_T, 5.713, 5.737, 0.12), STEEL).add(ring(5.72, 5.73, 0.122, 0.03, 44), STEEL).add(ring(5.705, 5.744, 0.04, 0.022, 28), GROUND), second);

  await rest?.();
  /* Fan and belt. The fan turns with the crank through equal pulleys. */
  const FAN_Y = 0.36;
  const fan = new Piece();
  fan.add(turned([[5.83, 0], [5.83, 0.1], [5.858, 0.1], [5.858, 0.06], [5.9, 0.07], [5.96, 0.08], [5.97, 0.03], [5.97, 0]], 32), ALLOY);
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * TAU;
    fan.frame(place(5.935, 0, 0, a).multiply(place(0, 0.08, 0, 0, 0.62)));
    fan.add(plate([[-0.035, 0], [0.035, 0], [0.075, 0.15], [0.07, 0.29], [-0.045, 0.29], [-0.06, 0.15]], -0.0025, 0.0025), BLACK);
  }
  const fanMesh = add(fan, home).mesh;
  fanMesh.position.y = FAN_Y;
  const belt = new Piece();
  belt.add(plate(band([...arc(0.103, Math.PI, TAU, 20), ...arc(0.103, 0, Math.PI, 20, 0, FAN_Y), [-0.103, 0]], 0.006), 5.827, 5.852), BLACK);
  add(belt, home);

  await rest?.();
  /* The bell housing's left half, and the covers that close the engine when nobody is looking inside. */
  const bell = new Piece(0);
  const shell: Point[] = [[4.638, 0.236], [4.638, 0.262], [4.618, 0.262], [4.612, 0.25], [4.5, 0.248], [4.34, 0.2], [4.215, 0.19], [4.215, 0.176], [4.34, 0.186], [4.495, 0.234], [4.62, 0.236]];
  bell.add(turned(shell, 24, Math.PI / 2, (Math.PI * 3) / 2), ALLOY).add(cutFaces(shell, Math.PI / 2, (Math.PI * 3) / 2), CUT);
  add(bell, inside, 0.8);

  const closed = new Piece();
  const right = (p: Point[]): Point[] => p.map(([z, y]) => [-z, y]);
  closed.add(plate(right(band(wall, 0.014)), back, front), BLOCK).add(plate(right(band(sump, 0.006)), back + 0.02, front), BLACK).add(plate(right(band(cover, 0.006)), back + 0.012, front), ALLOY);
  closed.add(plate([[0, DECK], [0.142, DECK], [0.142, 0.53], [0.128, 0.545], [0, 0.545]], back + 0.01, front), CAST);
  closed.add(turned(shell, 24, -Math.PI / 2, Math.PI / 2), ALLOY);
  const lid: Point[] = [[-0.19, -0.16], [0.19, -0.16], [0.2, 0.05], [0.16, 0.3], [0.15, 0.7], [0.1, 0.74], [-0.1, 0.74], [-0.15, 0.7], [-0.2, 0.3], [-0.2, 0.05]];
  closed.add(plate(lid, 5.746, 5.764), ALLOY).add(plate(band([...lid, lid[0]!], 0.012), 5.66, 5.75), ALLOY);
  closed.add(pipe([V(5.6, 0.6, 0.19), V(4.72, 0.6, 0.19)], 0.05, 14), ALLOY);
  for (let i = 0; i < 6; i++) closed.add(pipe([V(cylinder(i), 0.49, 0.14), V(cylinder(i), 0.52, 0.18), V(cylinder(i), 0.58, 0.19)], 0.028, 10), ALLOY);
  shop.add(home, closed, { coat: "ghost" });

  return {
    inside,
    pose(read: Read) {
      // The half-speed shaft tells one turn of the crank from the next.
      const angle = 2 * read("cam");
      crankMesh.rotation.x = -angle;
      pressureMesh.rotation.x = releaseMesh.rotation.x = -angle;
      const up = 1 - read("clutch");
      pressureMesh.position.x = -0.0016 * up;
      releaseMesh.position.x = -0.012 * up;
      discMesh.rotation.x = -read("input");
      fanMesh.rotation.x = -angle;
      each.forEach(({ piston, rod, gas }, i) => {
        const pin = angle - (FIRES[i]! * TAU) / 3;
        const high = read(`piston${i}`);
        const [y, z] = [THROW * Math.cos(pin), -THROW * Math.sin(pin)];
        piston.position.y = high;
        rod.position.set(cylinder(i), y, z);
        rod.rotation.x = Math.atan2(-z, high - y);
        const past = ((pin % (2 * TAU)) + 2 * TAU) % (2 * TAU);
        const lit = past < 1.6 ? Math.min(1, Math.max(0, (read(`gas${i}`) - 2.2e6) / 9e6)) : 0;
        gas.mesh.visible = lit > 0.02;
        gas.mesh.position.y = high + 0.0835;
        gas.mesh.scale.y = Math.max(0.001, DECK - high - 0.0835);
        gas.uniforms.heat.value = lit * 5;
      });
      for (const v of valves) {
        const down = LIFT * read(v.name);
        v.stem.position.y = -down;
        v.coil.scale.y = (SPRING - down) / SPRING;
      }
      const g = train(angle);
      one.rotation.x = -g.one;
      two.rotation.x = -g.two;
      out.rotation.x = -g.out;
      into.rotation.x = -g.into;
    },
  };
}
