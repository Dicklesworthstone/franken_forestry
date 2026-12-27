/**
 * The two drive axles and the shafts that feed them. The front one takes the prop shaft in high, splits the drive with a
 * second differential, and sends half back over its own ring gear to the axle behind. Pinion and ring are 11 and 41
 * spiral bevel teeth, cut as the involute gears their back cones unroll to (Tredgold). The universal joints are solved
 * from their crosses, so each shaft speeds up and slows down twice a turn as a real one does.
 */
import { Group, Matrix4, Vector3, type BufferGeometry, type Object3D } from "three";
import { follow, type Read } from "./engine";
import type { Made, Workshop } from "./metal";
import { ALLOY, BLACK, BRASS, CAST, FRAME, GROUND, Piece, STEEL, bar, bevel, bolt, box, gear, pipe, place, ring, turned, V, type Cutter, type Point } from "./parts";

const TAU = Math.PI * 2;
export const TIRE = 0.518;
export const HALF_TRACK = 0.92;
const DUAL = 0.165;

/* ---------- Bevel gears ---------- */
const [P, R, M] = [11, 41, 0.0105];
const PINION_CONE = Math.atan(P / R);
const RING_CONE = Math.PI / 2 - PINION_CONE;
const CONE = (M * Math.hypot(P, R)) / 2;
const FACE = 0.062;
const SPIRAL = (32 * Math.PI) / 180;
/** Side gears and the four pinions between them. */
const [SIDE, SPIDER, SMALL] = [20, 11, 0.0062];
const SPIDER_CONE = Math.atan(SPIDER / SIDE);
const DIFF = (SMALL * Math.hypot(SIDE, SPIDER)) / 2;

/** Moves a tooth cut for a whole number of teeth onto the exact back cone it belongs to. */
const onCone = (tooth: Point[], teeth: number, module: number, flat: number): Point[] => {
  const pitch = (teeth * module) / 2;
  return tooth.map(([x, y]) => {
    const [r, a] = [Math.hypot(x, y) + flat - pitch, (Math.atan2(y, x) * pitch) / flat];
    return [r * Math.cos(a), r * Math.sin(a)];
  });
};
function bevels(cut: Cutter) {
  // The two axles have the same gears, and each differential has its spiders and side gears in alike pairs: each gear
  // is cut once and copied, since a piece moves the shape it is given.
  const made = new Map<string, BufferGeometry>();
  const make = (count: number, cone: number, module: number, outer: number, face: number, bore: number, shift: number, spiral: number, way: number, layers: number, steps: number) => {
    const key = [count, cone, module, outer, face, bore, shift, spiral, way, layers, steps].join();
    let g = made.get(key);
    if (!g) {
      const flat = outer * Math.tan(cone);
      const near = Math.round(count / Math.cos(cone));
      g = bevel(onCone(cut(near, module, shift, { steps }), near, module, flat), count, cone, module, outer, face, bore, spiral, way, layers);
      made.set(key, g);
    }
    return g.clone();
  };
  return {
    pinion: () => make(P, PINION_CONE, M, CONE, FACE, 0.02, 0.35, SPIRAL, -1, 10, 6),
    ring: () => make(R, RING_CONE, M, CONE, FACE, 0.15, -0.35, SPIRAL, 1, 10, 3),
    side: (way: number) => make(SIDE, Math.PI / 2 - SPIDER_CONE, SMALL, DIFF, 0.026, 0.02, -0.25, 0, way, 2, 4),
    spider: () => make(SPIDER, SPIDER_CONE, SMALL, DIFF, 0.026, 0.0115, 0.25, 0, -1, 2, 5),
  };
}

/* ---------- One axle ---------- */
/** How far the pinion's nose points up, and where the shafts join, from the middle of the axle. */
const TILT = [(4 * Math.PI) / 180, (6 * Math.PI) / 180];
const DROP = 38;
const RISE = 0.19;
const JOINS = [V(0.5, RISE, 0), V(-0.3, RISE, 0), V(0.4, 0, 0)] as const;

async function axle(shop: Workshop, home: Object3D, cut: Cutter, kit: ReturnType<typeof bevels>, forward: boolean, rest?: () => Promise<void>) {
  const tilt = shop.group(home);
  tilt.rotation.z = TILT[forward ? 0 : 1]!;
  const inside = shop.group(tilt);
  const add = (p: Piece, to: Object3D = inside, open = 0.6) => shop.add(to, p, { open, casts: false }).mesh;
  const tapered = (p: Piece, x: number, r: number, way = 1) => {
    p.add(turned([[x, r], [x, r + 0.012], [x + way * 0.03, r + 0.018], [x + way * 0.03, r]], 32), GROUND);
    p.add(turned([[x, r + 0.024], [x, r + 0.036], [x + way * 0.03, r + 0.036], [x + way * 0.03, r + 0.03]], 32), GROUND);
    for (let i = 0; i < 16; i++) p.put(bar(x + 0.002, x + 0.028, 0.006, 8, 0.0008), GROUND, 0, (r + 0.021) * Math.sin((i / 16) * TAU), (r + 0.021) * Math.cos((i / 16) * TAU));
  };

  /* Pinion, and in front of it either the drop gear or the yoke's shaft. */
  const pinion = new Piece();
  pinion.put(kit.pinion(), STEEL, CONE * Math.cos(PINION_CONE), 0, 0);
  const nose = CONE * Math.cos(PINION_CONE);
  pinion.add(bar(0.12, nose + 0.01, 0.0205, 20), GROUND).add(bar(nose - 0.002, forward ? 0.37 : 0.38, 0.0295, 28), GROUND).add(bar(0.105, 0.155, 0.017, 16), GROUND);
  tapered(pinion, 0.235, 0.0295);
  if (forward) pinion.add(gear(cut(DROP, 0.005, 0), DROP, 0.297, 0.337, 0.029), STEEL).add(ring(0.337, 0.35, 0.045, 0.029, 6), STEEL);
  else tapered(pinion, 0.33, 0.0295, -1);
  const pinionMesh = add(pinion);
  await rest?.();

  /* Everything that turns with the ring gear. Seen from here the axle runs along x. */
  const across = shop.group(inside);
  across.rotation.y = ((forward ? 1 : -1) * Math.PI) / 2;
  const carrier = shop.group(across);
  const big = CONE * Math.cos(RING_CONE);
  const case_ = new Piece();
  case_.put(kit.ring(), STEEL, -big, 0, 0);
  case_.add(turned([[-big - 0.002, 0.212], [-big - 0.002, 0.15], [-0.092, 0.15], [-0.092, 0.202], [-0.088, 0.212]], 64), STEEL);
  case_.add(ring(-0.104, -0.09, 0.19, 0.036, 48), CAST).add(ring(-0.135, -0.1, 0.055, 0.036, 32), CAST).add(ring(0.048, 0.062, 0.095, 0.036, 40), CAST).add(ring(0.06, 0.095, 0.055, 0.036, 32), CAST);
  for (let i = 0; i < 12; i++) case_.put(bolt(0.008).rotateY(Math.PI), STEEL, -0.104, 0.172 * Math.sin((i / 12) * TAU), 0.172 * Math.cos((i / 12) * TAU));
  for (let i = 0; i < 4; i++) {
    const a = (i / 4) * TAU;
    case_.frame(place(0, 0, 0, -a));
    case_.put(bar(0, 0.094, 0.0112, 16), GROUND, 0, 0, 0, 0, -Math.PI / 2);
    // Straps from one side of the case to the other, over the end of each arm.
    case_.put(box(0.15, 0.03, 0.013, 0.003), CAST, -0.024, 0, 0.0885);
    case_.put(ring(-0.0065, 0.0065, 0.02, 0.0112, 20), CAST, 0, 0, 0.085, 0, Math.PI / 2);
  }
  case_.frame();
  const gone = add(case_, carrier);
  void gone;
  // The case with its ring gear, the spiders and the rest took 91 to 118 ms together at phone size with the processor
  // slowed four times.
  await rest?.();
  const spiders: ReturnType<typeof add>[] = [];
  for (const k of [0, 1, 2, 3]) {
    const g = new Group();
    const out = new Vector3(0, Math.sin((k * Math.PI) / 2), Math.cos((k * Math.PI) / 2));
    const z = new Vector3(1, 0, 0);
    g.matrixAutoUpdate = false;
    g.matrix.makeBasis(out, z.clone().cross(out), z);
    carrier.add(g);
    const p = new Piece();
    p.put(kit.spider(), STEEL, DIFF * Math.cos(SPIDER_CONE), 0, 0);
    p.add(ring(DIFF * Math.cos(SPIDER_CONE) + 0.008, DIFF * Math.cos(SPIDER_CONE) + 0.0095, 0.024, 0.012, 24, 0.0002), BRASS);
    spiders.push(add(p, g));
  }
  await rest?.();
  const sideAt = DIFF * Math.sin(SPIDER_CONE);
  const sides = [1, -1].map((s) => {
    const p = new Piece();
    p.put(kit.side(-s), STEEL, s * sideAt, 0, 0);
    p.add(s > 0 ? bar(sideAt, 0.72, 0.026, 24) : bar(-0.72, -sideAt, 0.026, 24), GROUND).add(s > 0 ? ring(sideAt, 0.075, 0.034, 0.02, 28) : ring(-0.075, -sideAt, 0.034, 0.02, 28), STEEL);
    return add(p, carrier);
  });
  await rest?.();
  for (const x of [-0.128, 0.068]) {
    const p = new Piece();
    p.add(turned([[x, 0.08], [x, 0.09], [x + 0.026, 0.09], [x + 0.026, 0.075]], 40), GROUND);
    for (let i = 0; i < 18; i++) p.put(bar(x + 0.002, x + 0.024, 0.0085, 8, 0.001), GROUND, 0, 0.066 * Math.sin((i / 18) * TAU), 0.066 * Math.cos((i / 18) * TAU));
    add(p, across);
  }
  await rest?.();

  /* The high shaft on the front axle: yoke, the differential that shares the drive, drop gear, and out at the back. */
  const high = forward ? shop.group(inside, 0, RISE, 0) : undefined;
  let highMesh: Object3D | undefined;
  if (high) {
    const p = new Piece();
    p.add(bar(-0.21, 0.48, 0.021, 24), GROUND).add(gear(cut(DROP, 0.005, 0), DROP, 0.297, 0.337, 0.021), STEEL);
    tapered(p, -0.215, 0.021);
    tapered(p, 0.455, 0.021, -1);
    const at = 0.386;
    const small = 0.72;
    const shrink = new Matrix4().makeScale(small, small, small).setPosition(at, 0, 0);
    for (const s of [1, -1]) p.add(kit.side(-s).applyMatrix4(place(s * sideAt, 0, 0)).applyMatrix4(shrink), STEEL);
    await rest?.();
    for (const k of [0, 1, 2, 3]) {
      const out = new Vector3(0, Math.sin((k * Math.PI) / 2), Math.cos((k * Math.PI) / 2));
      const z = new Vector3(1, 0, 0);
      p.add(kit.spider().applyMatrix4(place(DIFF * Math.cos(SPIDER_CONE), 0, 0)).applyMatrix4(new Matrix4().makeBasis(out, z.clone().cross(out), z)).applyMatrix4(shrink), STEEL);
      p.frame(place(at, 0, 0, (-k * Math.PI) / 2));
      p.put(box(0.074, 0.02, 0.01, 0.002), CAST, 0, 0, 0.066).put(bar(0, 0.068, 0.0078, 14), GROUND, 0, 0, 0, 0, -Math.PI / 2);
      p.frame();
    }
    for (const x of [at - 0.037, at + 0.031]) p.add(ring(x, x + 0.007, 0.07, 0.028, 36), CAST);
    highMesh = add(p, high);
    await rest?.();
  }

  /* The housing: a banjo with a nose, open to view when the bodywork fades. */
  const bowl = new Piece();
  bowl.frame(place(0, 0, 0, 0, Math.PI / 2));
  const round = (o: Point[]) => turned(o, 48);
  bowl.add(round([[-0.36, 0.068], [-0.3, 0.075], [-0.2, 0.15], [-0.14, 0.236], [-0.1, 0.25], [0.1, 0.25], [0.14, 0.236], [0.2, 0.15], [0.3, 0.075], [0.36, 0.068], [0.36, 0.05], [-0.36, 0.05]]), CAST);
  bowl.frame();
  const front = forward ? 0.44 : 0.36;
  bowl.add(turned([[0.15, 0.05], [0.15, 0.17], [0.24, 0.13], [front - 0.02, 0.082], [front, 0.075], [front, 0.05]], 36), CAST);
  if (forward) bowl.frame(place(0, RISE, 0)).add(turned([[-0.24, 0.04], [-0.24, 0.062], [0.1, 0.07], [0.27, 0.118], [0.345, 0.118], [0.36, 0.09], [0.43, 0.088], [0.445, 0.065], [0.445, 0.04]], 36), CAST).frame();
  shop.add(tilt, bowl, { coat: "ghost" });
  await rest?.();

  /* Tubes, spindles, brakes and the suspension's seats, which are always solid. */
  const beam = new Piece();
  for (const s of [1, -1]) {
    beam.frame(place(0, 0, 0, 0, (-s * Math.PI) / 2));
    beam.add(turned([[0.355, 0.05], [0.355, 0.069], [0.62, 0.069], [0.66, 0.056], [0.93, 0.05], [0.93, 0.04]], 32), CAST);
    beam.add(ring(0.655, 0.672, 0.19, 0.05, 40), BLACK);
    beam.frame().put(box(0.16, 0.05, 0.12, 0.01), CAST, 0, 0.08, s * 0.44);
    // Brake chamber and the arm it pushes.
    beam.frame(place(-0.2, 0.12, s * 0.5, 0, 0, 0.3)).add(turned([[-0.09, 0], [-0.09, 0.06], [-0.02, 0.078], [0.02, 0.078], [0.085, 0.06], [0.085, 0]], 28), BLACK).add(bar(0.08, 0.17, 0.008, 10), STEEL);
    beam.frame().add(pipe([V(-0.12, 0.14, s * 0.56), V(-0.05, 0.13, s * 0.6), V(-0.05, 0.02, s * 0.62)], 0.012, 8), STEEL);
  }
  shop.add(home, beam, { open: 0.7 });

  return {
    inside,
    tilt,
    /** `p` is the angle of the shaft coming in, `d` how far the right wheel has turned ahead of the middle. */
    pose(p: number, turn: number, d: number) {
      const s = (-d * SIDE) / SPIDER;
      let beta: number;
      if (forward) {
        highMesh!.rotation.x = -p;
        pinionMesh.rotation.x = -follow(p, DROP, DROP, -Math.PI / 2);
        beta = ((P * Math.PI) / DROP - Math.PI) / R - turn;
      } else {
        pinionMesh.rotation.x = -p;
        beta = turn + Math.PI - (12 * Math.PI) / R;
      }
      carrier.rotation.x = -beta;
      spiders.forEach((m) => (m.rotation.x = -s));
      sides[0]!.rotation.x = -(Math.PI / SIDE - (s * SPIDER) / SIDE);
      sides[1]!.rotation.x = -((s * SPIDER) / SIDE);
    },
  };
}

/* ---------- Shafts and universal joints ---------- */
const EAR = 0.052;
/** Half a joint: a hub at x = `hub` with two ears reaching to x = 0, holding the cross's arms along z. */
function yoke(p: Piece, hub: number, f = CAST) {
  const w = Math.sign(hub);
  p.add(w > 0 ? bar(hub - 0.012, hub + 0.03, 0.036, 28) : bar(hub - 0.03, hub + 0.012, 0.036, 28), f);
  for (const s of [1, -1]) {
    p.put(box(Math.abs(hub) + 0.012, 0.046, 0.017, 0.004), f, hub / 2 - w * 0.004, 0, s * (EAR + 0.002));
    p.put(ring(-0.0085, 0.0085, 0.0265, 0.015, 24), f, 0, 0, s * (EAR + 0.002), 0, Math.PI / 2);
    p.put(bar(-0.003, 0.003, 0.015, 20), GROUND, 0, 0, s * (EAR + 0.009), 0, Math.PI / 2);
  }
}
export async function shafts(shop: Workshop, root: Object3D, rest?: () => Promise<void>) {
  const cross = new Piece();
  cross.put(bar(-EAR - 0.006, EAR + 0.006, 0.0125, 20), GROUND, 0, 0, 0, 0, Math.PI / 2).put(bar(-EAR - 0.006, EAR + 0.006, 0.0125, 20), GROUND, 0, 0, 0, 0, 0, Math.PI / 2);
  cross.put(box(0.034, 0.034, 0.034, 0.006), STEEL, 0, 0, 0);
  const crossShape = cross.build();
  const end = (way: number) => {
    const p = new Piece();
    yoke(p, way * 0.075, STEEL);
    return p.build();
  };
  const [ahead, astern] = [end(1), end(-1)];
  const free = (m: Made) => {
    m.mesh.matrixAutoUpdate = false;
    return m.mesh;
  };
  /** One shaft from a yoke that drives to one that is driven, `long` metres apart at rest. */
  const shaft = (long: number, r: number) => {
    const front = new Piece();
    yoke(front, -0.075, STEEL);
    front.add(bar(-0.34, -0.09, r * 0.62, 24), GROUND).add(turned([[-0.24, r * 0.62], [-0.24, r * 0.85], [-0.12, r * 0.85], [-0.1, r * 0.62]], 28), BLACK);
    const rear = new Piece();
    yoke(rear, 0.075, STEEL);
    rear.add(turned([[0.095, 0.03], [0.095, 0.036], [0.13, r], [long - 0.3, r], [long - 0.265, r * 0.8], [long - 0.22, r * 0.8], [long - 0.22, r * 0.63], [0.12, 0.03]], 36), FRAME);
    return { first: free(shop.add(root, front, { open: 0.75 })), last: free(shop.add(root, rear, { open: 0.75 })), crosses: [0, 1].map(() => free(shop.add(root, crossShape, { open: 0.75, casts: false }))) };
  };
  const seats = [ahead, astern, ahead, astern].map((g) => free(shop.add(root, g, { open: 0.75, casts: false })));
  // A turn for the seats and one for each shaft: all of them took 93 ms in one at phone size with the processor slowed
  // four times.
  await rest?.();
  const first = shaft(2.36, 0.057);
  await rest?.();
  const long = [first, shaft(0.61, 0.045)];
  const X = [new Vector3(), new Vector3(), new Vector3()];
  const basis = (m: Matrix4, x: Vector3, z: Vector3, at: Vector3) => {
    const y = X[0]!.copy(z).cross(x).normalize();
    return m.makeBasis(x, y, X[1]!.copy(x).cross(y)).setPosition(at);
  };
  /** Joins the shaft that turns at angle `a` about `from`'s x axis to the one at angle `b` about `to`'s. */
  return (i: number, from: Matrix4, a: number, to: Matrix4, b: number) => {
    const s = long[i]!;
    const at = (m: Matrix4, turn: number) => {
      const spun = new Matrix4().makeRotationX(-turn).premultiply(m);
      const [x, y, z] = [new Vector3(), new Vector3(), new Vector3()];
      spun.extractBasis(x, y, z);
      return { spun, x, z, o: new Vector3().setFromMatrixPosition(m) };
    };
    const [p, q] = [at(from, a), at(to, b)];
    seats[i * 2]!.matrix.copy(p.spun);
    seats[i * 2 + 1]!.matrix.copy(q.spun);
    const along = p.o.clone().sub(q.o).normalize();
    // Each cross holds two arms at right angles, one in each yoke.
    const arm = p.z.clone().cross(along).normalize();
    const far = q.z.clone().cross(along).normalize();
    if (far.dot(arm) < 0) far.negate();
    basis(s.first.matrix, along, arm, p.o);
    basis(s.last.matrix, along, far, q.o);
    basis(s.crosses[0]!.matrix, X[2]!.copy(p.z).cross(arm).normalize(), arm, p.o);
    basis(s.crosses[1]!.matrix, X[2]!.copy(q.z).cross(far).normalize(), far, q.o);
    for (const m of [seats[i * 2]!, seats[i * 2 + 1]!, s.first, s.last, ...s.crosses]) m.matrixWorldNeedsUpdate = true;
  };
}

/** Both drive axles, for a parent whose origin is on the ground between them. */
export async function drives(shop: Workshop, root: Object3D, cut: Cutter, rest?: () => Promise<void>) {
  const homes = [0.66, -0.66].map((x) => shop.group(root, x, TIRE, 0));
  const both: Awaited<ReturnType<typeof axle>>[] = [];
  const kit = bevels(cut);
  // Each gear is cut in a turn of its own, and each axle is put together in a few: the first axle, cutting the gears
  // as it went, took over 330 ms in one go at phone size with the processor slowed four times.
  for (const first of [kit.pinion, kit.ring, () => kit.side(1), () => kit.side(-1), kit.spider]) {
    first().dispose();
    await rest?.();
  }
  for (const [i, h] of homes.entries()) {
    both.push(await axle(shop, h, cut, kit, i === 0, rest));
    await rest?.();
  }
  const join = await shafts(shop, root, rest);
  const m = [new Matrix4(), new Matrix4(), new Matrix4()];
  const wrap = (a: number, step: number) => a - step * Math.round(a / step);
  return {
    homes,
    insides: both.map((b) => b.inside),
    /** `gearbox` is where the gearbox's output yoke stands. */
    pose(read: Read, gearbox: Matrix4) {
      homes.forEach((h, i) => (h.position.y = TIRE + read(`axle${i + 1}`)));
      // Pinion angles are kept between nothing and one turn. The wheels' lead of each other is a small angle.
      const d = wrap(read("drive1") - read("drive0"), TAU) / 2;
      const [p, r] = [read("pinion"), read("ring")];
      both.forEach((b) => b.pose(p, r, d));
      JOINS.forEach((at, i) => {
        const [h, t] = i < 2 ? [homes[0]!, both[0]!.tilt] : [homes[1]!, both[1]!.tilt];
        h.updateMatrix();
        t.updateMatrix();
        m[i]!.makeTranslation(at).premultiply(t.matrix).premultiply(h.matrix);
      });
      join(0, gearbox, read("output"), m[0]!, p);
      join(1, m[1]!, p, m[2]!, p);
    },
  };
}
export const WHEELS = { dual: DUAL, alloy: ALLOY };
