/**
 * The crew on the tract. A knuckleboom loader works through the same Rust simulation as the close-up further up the
 * page: oil pushes its cylinders, the jaws hold loose logs, and an operator stacks them on a trailer. A skidder drags
 * stems out of the cut, and the tops trail behind it the way anything dragged on the ground does.
 */
import { DynamicDrawUsage, Group, InstancedMesh, Matrix4, Mesh, Quaternion, Vector3, type BufferGeometry, type Material, type Object3D, type Scene } from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { loader, stake, type Shop } from "../machines/loader";
import type { Cutter, Piece } from "../machines/parts";
import { AFT, arch, barrel, bigWheel, boom, CARRY, EAR, EMPTY, FOOT, FORE, front, GAPE, grapple, GRIP, HINGE, KNEE, linkage, LUG, NECK, RAM, REACH, rear, rod, ARCH, STEER, TONG, tong, TRACK, TYRE } from "../machines/skidder";
import { logMesh } from "../machines/truck";
import type { Machines } from "../nature/machines";
import { Kit, UP, V } from "./kit";
import { pace, rng } from "./lib";

export interface Site {
  scene: Scene;
  solid: Material;
  small: boolean;
  /** Height of the ground. */
  deck(x: number, z: number): number;
  rest(): Promise<void>;
}
const TAU = Math.PI * 2;

/* ---------- The loader ---------- */
/** The logs it handles: 12.2 m long, with butts this thick, stacked this far from the loader's middle. */
const LONG = 12.2;
/** An 18.11-inch butt, in metres of radius. The same numbers always give the same load, down to the last log. */
const BUTT = 18.11 * 0.0127;
export const OUT = 7.62;
/** What it stands at until the simulation has loaded. */
const STILL: Record<string, number> = { turn: 1.2, boom: 0.86, stick: -1.5, hanger: 0.64, jaw0: 0.2, jaw1: 0.2 };

/** Meshes that never move against each other become one. */
function weld(parent: Object3D, meshes: Mesh[]) {
  parent.updateMatrixWorld(true);
  const home = parent.matrixWorld.clone().invert();
  const all = meshes.map((m) => {
    m.removeFromParent();
    return m.geometry.applyMatrix4(home.clone().multiply(m.matrixWorld));
  });
  const one = new Mesh(mergeGeometries(all, false)!, meshes[0]!.material);
  all.forEach((g) => g.dispose());
  one.castShadow = one.receiveShadow = true;
  parent.add(one);
}

/** `at` is where the loader stands and `heading` which way its boom points over the trailer, as a turn about y. */
export async function logLoader({ scene, solid, small, rest }: Site, cut: Cutter, m: Machines | null, at: Vector3, heading: number) {
  const post = new Group();
  post.position.copy(at);
  post.rotation.y = heading;
  scene.add(post);
  const shop: Shop = {
    add(parent, from) {
      const k = new Kit();
      k.take(from as Piece);
      const mesh = new Mesh(k.build(), solid);
      mesh.castShadow = mesh.receiveShadow = true;
      parent.add(mesh);
      return { mesh, uniforms: {} } as never;
    },
    group(parent, x = 0, y = 0, z = 0) {
      const g = new Group();
      g.position.set(x, y, z);
      parent.add(g);
      return g;
    },
    fade() {},
  };
  const rig = await loader({ shop, scene: post, cut, rest, far: small ? 0.3 : 0.45 });
  const under: Mesh[] = [];
  rig.root.traverse((o) => {
    let moves = false;
    for (let p: Object3D | null = o; p; p = p.parent) moves ||= p === rig.turning;
    if (o instanceof Mesh && !moves) under.push(o);
  });
  // The two welds and what came after them took 60 to 90 ms in one turn at phone size with the processor slowed four
  // times.
  weld(rig.root, under);
  await rest();
  weld(rig.turning, rig.turning.children.filter((o): o is Mesh => o instanceof Mesh));
  await rest();

  /* One log drawn for all of them. Every log here has the same taper. */
  const kit = new Kit();
  kit.logs(logMesh([{ butt: 0.2, top: 0.12, ends: [[0, 0], [0, 0]], mass: 0, seed: 0.5 }], small ? 7 : 9, 2).g, new Matrix4().makeRotationY(Math.PI / 2));
  const MOST = 48;
  const logs = new InstancedMesh(kit.build(), solid, MOST);
  logs.instanceMatrix.setUsage(DynamicDrawUsage);
  logs.castShadow = logs.receiveShadow = true;
  logs.frustumCulled = false;
  logs.count = 0;
  scene.add(logs);

  const posts = [0, 1, 2, 3].map(() => {
    const at = shop.group(post);
    shop.add(at, stake(1.3, 0.06, 8));
    at.visible = false;
    return at;
  });

  type Job = InstanceType<Machines["Landing"]>;
  let job: Job | null = null;
  let names: string[] = [];
  let sizes = new Float32Array(0);
  let seed = 4;
  /** Each log's own shape, where it is in the world, and whether it lies on the trailer. */
  const shape = Array.from({ length: MOST }, () => new Matrix4());
  const where = Array.from({ length: MOST }, () => new Matrix4());
  const aboard = new Set<number>();
  const [pos, turn, one] = [new Vector3(), new Quaternion(), new Vector3(1, 1, 1)];
  let now = new Float32Array(0);
  const read = (n: string) => (now.length ? now[names.indexOf(n)]! : (STILL[n] ?? 0));
  const show = () => {
    rig.pose(read);
    if (!job) return;
    const n = Math.min(MOST, job.count());
    const from = job.logs();
    const f = new Float32Array(m!.memory.buffer, from, n * 8);
    for (let i = 0; i < n; i++) {
      const o = i * 8;
      if (f[o + 7] === 2) aboard.add(i);
      where[i]!.compose(pos.set(f[o]!, f[o + 1]!, f[o + 2]!), turn.set(f[o + 3]!, f[o + 4]!, f[o + 5]!, f[o + 6]!), one).premultiply(post.matrixWorld);
      logs.setMatrixAt(i, mat.multiplyMatrices(where[i]!, shape[i]!));
    }
    logs.count = n;
    logs.instanceMatrix.needsUpdate = true;
  };
  const mat = new Matrix4();
  /** A new pile and an empty trailer, or one with part of its load on. */
  const begin = (ahead: number) => {
    job?.free();
    job = m ? new m.Landing(LONG, BUTT, BUTT * 0.6, small ? 15 : 22, ahead, OUT, seed++) : null;
    aboard.clear();
    if (!job) return show();
    names = job.names().split(",");
    sizes = job.sizes() as Float32Array<ArrayBuffer>;
    const at = job.stakes();
    posts.forEach((p, i) => (p.position.set(at[i * 2]!, 0, at[i * 2 + 1]!), (p.visible = true)));
    for (let i = 0; i < Math.min(MOST, job.count()); i++) {
      const [a, b, r] = [sizes[i * 4]!, sizes[i * 4 + 1]!, sizes[i * 4 + 2]!];
      shape[i]!.makeTranslation(0, 0, (b - a) / 2).multiply(mat.makeScale(r / 0.2, r / 0.2, (a + b) / 12.8));
    }
    step(1 / 60);
  };
  const step = (dt: number) => {
    if (job) {
      // The step can make the memory grow, and that throws the old buffer away, so it is read afterwards.
      const at = job.step(dt);
      now = new Float32Array(m!.memory.buffer, at, names.length).slice();
    }
    show();
  };
  post.updateMatrixWorld(true);
  begin(0.7);
  // Let the pile settle and the first swing begin before anyone looks: seven seconds of the simulation, a hundredth of a
  // second at a time, with the page getting a turn every few milliseconds. Each call is a whole number of the
  // simulation's own steps, so the pile comes out as it would in one go. Nobody sees it until the end, so it is drawn then.
  // `begin` set the job, which TypeScript cannot see.
  const busy = job as Job | null;
  if (busy) {
    await pace(
      (function* () {
        for (let i = 0; i < (small ? 250 : 700); i++) {
          busy.step(0.01);
          yield;
        }
      })(),
      12,
    );
    step(0);
  }

  /* When the truck pulls out its load goes with it. */
  let ride: { by: Matrix4; logs: Map<number, Matrix4> } | null = null;
  return {
    get done() {
      return !!job && read("job") === 9;
    },
    get works() {
      return !!job;
    },
    step,
    begin,
    /** Ties the logs on the trailer to it. From then on `carry` moves them. */
    chain(trailer: Matrix4) {
      const back = trailer.clone().invert();
      ride = { by: trailer, logs: new Map([...aboard].map((i) => [i, back.clone().multiply(where[i]!)])) };
    },
    carry(gone = false) {
      if (!ride) return;
      for (const [i, m4] of ride.logs) logs.setMatrixAt(i, gone ? mat.makeScale(0, 0, 0) : mat.multiplyMatrices(ride.by, m4).multiply(shape[i]!));
      logs.instanceMatrix.needsUpdate = true;
      if (gone) ride = null;
    },
  };
}

/* ---------- The skidder ---------- */
/** Its round: out of the cut with a drag, along the front of the big deck, and back for the next one. */
export const trail: [number, number][] = [[-43, 84], [-39.5, 74], [-32, 66.8], [-23, 63.2], [-15, 62], [-10.6, 65.6], [-11, 73], [-16.5, 83], [-26, 91], [-36, 94.6], [-41.8, 91.5]];
/** Where it stops to pick up and to let go, as numbers of points on the trail. */
const [PICK, DROP] = [0, 4];
const DRAG = 14.5;

/** How far the butts of a bunch stick out past the grapple, and how high the middle of one is when it lies on the ground. */
const NOSE = 0.45;
const LIE = 0.43;
export async function skidder({ scene, solid, small, deck, rest }: Site, line: { x: number; z: number }[], dust: (x: number, y: number, z: number) => void) {
  const shape = (p: Piece) => {
    const k = new Kit();
    k.take(p);
    return k.build();
  };
  const make = (g: BufferGeometry, n = 1) => {
    const mesh = new InstancedMesh(g, solid, n);
    mesh.instanceMatrix.setUsage(DynamicDrawUsage);
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  };
  // A part or two a turn: in three turns the skidder took 60 to 97 ms each at phone size with the processor slowed four
  // times.
  const nose = make(shape(front()));
  await rest();
  const tail = make(shape(rear()));
  await rest();
  const wheels = make(shape(bigWheel(small ? 20 : 30)), 4);
  await rest();
  const [box, tongs] = [make(shape(grapple())), make(shape(tong()), 2)];
  await rest();
  const [legs, arms] = [make(shape(arch())), make(shape(boom()))];
  await rest();
  // Two cylinders under the arch, two under the boom, two that steer, and two across the grapple.
  const rams = [make(shape(barrel(...RAM)), 6), make(shape(rod(...RAM)), 6)] as const;
  const grips = [make(shape(barrel(...GRIP)), 2), make(shape(rod(...GRIP)), 2)] as const;
  await rest();

  /* Seven pines with their limbs knocked off, all but the tops. */
  const stems = await (async () => {
    const k = new Kit();
    const u = rng(41);
    const spots = [[0, 0], ...Array.from({ length: 6 }, (_, i) => [0.3 * Math.cos((i / 6) * TAU), 0.3 * Math.sin((i / 6) * TAU)])] as [number, number][];
    for (const [n, [z, y]] of spots.entries()) {
      const long = DRAG + 1.5 * (u() - 0.5);
      const [r, spread] = [0.15 + 0.03 * u(), 1.4 + u()];
      const stem = logMesh([{ butt: r, top: 0.035, ends: [[z, y], [z * spread * 1.6, y * 0.4 - 0.05]], mass: 0, seed: u() }], 7, 5).g;
      k.logs(stem, new Matrix4().makeTranslation(NOSE - long / 2, 0, 0).multiply(new Matrix4().makeScale(long / 12.8, 1, 1)));
      // Broken limbs and what is left of the crown.
      for (let j = 0; j < 26; j++) {
        const t = 0.62 + 0.36 * u();
        const a = u() * TAU;
        const reach = (1.5 - t) * (j % 3 ? 0.9 : 0.4);
        const from = V(NOSE - long * t, y + (y * 0.4 - 0.05 - y) * t, z + (z * spread * 1.6 - z) * t);
        const to = from.clone().add(V(-0.55 * reach, reach * 0.55 * Math.sin(a) + 0.1, reach * Math.cos(a)));
        k.tube(from, to, 0.014, "#4a3828", { seg: 3 });
        if (j % 3) for (let q = 0; q < 3; q++) k.tube(from.clone().lerp(to, 0.55 + q * 0.15), to.clone().add(V((u() - 0.7) * 0.4, (u() - 0.4) * 0.4, (u() - 0.5) * 0.5)), 0.03, u() < 0.7 ? "#3d5226" : "#5d6630", { seg: 3, rough: 1 });
      }
      // Two pines a turn.
      if (n % 2) await rest();
    }
    return make(k.build(), 2);
  })();
  await rest();

  /* The way round, half a metre at a time, and where along it the stops are. */
  const n = line.length - 1;
  const run = [0];
  for (let i = 1; i <= n; i++) run.push(run[i - 1]! + Math.hypot(line[i]!.x - line[i - 1]!.x, line[i]!.z - line[i - 1]!.z));
  const whole = run[n]!;
  const at = (s: number, out: Vector3) => {
    s = ((s % whole) + whole) % whole;
    let i = Math.min(n - 1, Math.floor((s / whole) * n));
    while (i > 0 && run[i]! > s) i--;
    while (i < n - 1 && run[i + 1]! < s) i++;
    const k = (s - run[i]!) / (run[i + 1]! - run[i]!);
    out.set(line[i]!.x + (line[i + 1]!.x - line[i]!.x) * k, 0, line[i]!.z + (line[i + 1]!.z - line[i]!.z) * k);
    out.y = deck(out.x, out.z) + 0.05;
    return out;
  };
  const stopAt = (p: [number, number]) => {
    let best = 0;
    line.forEach((q, i) => {
      if (Math.hypot(q.x - p[0], q.z - p[1]) < Math.hypot(line[best]!.x - p[0], line[best]!.z - p[1])) best = i;
    });
    return run[best]!;
  };
  const stops = [stopAt(trail[PICK]!), stopAt(trail[DROP]!)] as const;

  const [J, F, R, H, ax, ay, az] = Array.from({ length: 7 }, () => new Vector3()) as [Vector3, Vector3, Vector3, Vector3, Vector3, Vector3, Vector3];
  const [fore, aft, part, m] = [new Matrix4(), new Matrix4(), new Matrix4(), new Matrix4()];
  const aim = (to: Matrix4, from: Vector3, toward: Vector3, origin: Vector3) => {
    ax.copy(toward).sub(from).normalize();
    az.copy(ax).cross(UP).normalize();
    ay.copy(az).cross(ax);
    return to.makeBasis(ax, ay, az).setPosition(origin);
  };
  const s = { at: 0, v: 0, wait: 0, open: 0, state: 1 as 0 | 1 | 2 | 3, x: CARRY[0], y: CARRY[1], fall: 0, roll: 0, rolled: 0 };
  /** Both drags: the one it has or goes for, and the one it let go last. Each has its butts and its tops. */
  const drags = [0, 1].map(() => ({ butt: new Vector3(), top: new Vector3(), on: true }));
  const lie = (i: number) => {
    const d = drags[i]!;
    stems.setMatrixAt(i, d.on ? aim(m, d.top, d.butt, d.butt) : m.makeScale(0, 0, 0));
  };
  /** The middle of a bunch hangs this far under the grapple's pin. */
  const hook = (out: Vector3, x = s.x, y = s.y) => out.set(x, y - 1.2, 0).applyMatrix4(aft);
  /** Moves the pin from one place to another, starting and stopping gently. */
  const swing = (from: readonly [number, number], to: readonly [number, number], k: number) => {
    k = Math.max(0, Math.min(1, k));
    k = k * k * (3 - 2 * k);
    [s.x, s.y] = [from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k];
  };
  const stand = () => {
    at(s.at, J);
    at(s.at + FORE, F);
    at(s.at - AFT, R);
    aim(fore, J, F, J);
    aim(aft, R, J, J);
  };
  /** The tops stay where they are until the butts pull them, and then follow. */
  const pull = () => {
    const d = drags[0]!;
    hook(H);
    d.butt.copy(H);
    d.top.sub(d.butt).setLength(DRAG).add(d.butt);
    d.top.y = deck(d.top.x, d.top.z) + 0.2;
  };
  const waiting = () => {
    // The next bunch lies where the feller-buncher left it, with its butts to the trail and its tops toward the woods.
    const keep = s.at;
    s.at = stops[0];
    stand();
    hook(H, ...REACH);
    const d = drags[0]!;
    d.butt.set(H.x, deck(H.x, H.z) + LIE, H.z);
    d.top.set(H.x - 6.2, 0, H.z + 12.6);
    d.top.y = deck(d.top.x, d.top.z) + 0.25;
    s.at = keep;
    stand();
  };
  const steer = Array.from({ length: 4 }, () => new Vector3());
  const [P, Q, along, over, edge] = Array.from({ length: 5 }, () => new Vector3()) as [Vector3, Vector3, Vector3, Vector3, Vector3];
  /** Lays a cylinder between two pins. The barrel starts at one pin, the rod at the other, and `edge` runs along the pins. */
  const ram = ([shell, piston]: readonly [InstancedMesh, InstancedMesh], i: number, from: Vector3, to: Vector3) => {
    along.copy(to).sub(from).normalize();
    over.copy(edge).cross(along).normalize();
    az.copy(along).cross(over);
    shell.setMatrixAt(i, fore.makeBasis(along, over, az).setPosition(from));
    piston.setMatrixAt(i, fore.makeBasis(along.negate(), over, az.negate()).setPosition(to));
  };
  const draw = () => {
    stand();
    nose.setMatrixAt(0, fore);
    tail.setMatrixAt(0, aft);
    const spin = (s.rolled / TYRE) % TAU;
    for (let i = 0; i < 4; i++) {
      const side = i % 2 ? -1 : 1;
      m.copy(i < 2 ? fore : aft).multiply(part.makeRotationY(-side * (Math.PI / 2)).setPosition(i < 2 ? FORE : -AFT, TYRE, side * TRACK)).multiply(part.makeRotationX(-side * spin));
      wheels.setMatrixAt(i, m);
    }
    // The steering cylinders pull one side of the joint in and let the other out.
    edge.set(0, 1, 0);
    for (const i of [0, 1]) {
      const side = i ? -1 : 1;
      P.set(STEER[0][0], STEER[0][1], side * STEER[0][2]).applyMatrix4(aft);
      Q.set(STEER[1][0], STEER[1][1], side * STEER[1][2]).applyMatrix4(fore);
      steer[i]!.copy(P);
      steer[i + 2]!.copy(Q);
    }
    for (const i of [0, 1]) ram(rams, i, steer[i]!, steer[i + 2]!);
    // The arch and boom, and the cylinders that hold them there.
    const [lean, dip] = linkage([s.x, s.y]);
    const top = [HINGE[0] + ARCH * Math.cos(lean), HINGE[1] + ARCH * Math.sin(lean)] as const;
    legs.setMatrixAt(0, m.copy(aft).multiply(part.makeRotationZ(lean).setPosition(HINGE[0], HINGE[1], 0)));
    arms.setMatrixAt(0, m.copy(aft).multiply(part.makeRotationZ(dip).setPosition(top[0], top[1], 0)));
    edge.set(aft.elements[8]!, aft.elements[9]!, aft.elements[10]!);
    for (const i of [0, 1]) {
      const side = i ? -1 : 1;
      P.set(FOOT[0], FOOT[1], side * 0.6).applyMatrix4(aft);
      Q.set(HINGE[0] + NECK * Math.cos(lean), HINGE[1] + NECK * Math.sin(lean), side * 0.6).applyMatrix4(aft);
      ram(rams, 2 + i, P, Q);
      P.set(HINGE[0] + KNEE * Math.cos(lean), HINGE[1] + KNEE * Math.sin(lean), side * 0.2).applyMatrix4(aft);
      Q.set(top[0] + LUG[0] * Math.cos(dip) - LUG[1] * Math.sin(dip), top[1] + LUG[0] * Math.sin(dip) + LUG[1] * Math.cos(dip), side * 0.2).applyMatrix4(aft);
      ram(rams, 4 + i, P, Q);
    }
    // The grapple hangs from the boom and turns to face the pull of the drag.
    const d = drags[0]!;
    const e = aft.elements;
    const yaw = s.state === 1 ? Math.atan2(-(d.butt.z - d.top.z), d.butt.x - d.top.x) - Math.atan2(-e[2]!, e[0]!) : 0;
    m.copy(aft).multiply(part.makeRotationY(yaw).setPosition(s.x, s.y, 0));
    box.setMatrixAt(0, m);
    for (const i of [0, 1]) {
      const side = i ? -1 : 1;
      part.makeRotationY(i ? Math.PI : 0).setPosition(0, TONG[1], side * TONG[0]);
      tongs.setMatrixAt(i, fore.copy(m).multiply(part).multiply(part.makeRotationX(-GAPE * s.open)));
    }
    // Pushing the ears apart swings the tongs shut under the bunch.
    const [c, w] = [Math.cos(GAPE * s.open), Math.sin(GAPE * s.open)];
    const [out, high] = [TONG[0] + EAR[0] * c - EAR[1] * w, TONG[1] + EAR[1] * c + EAR[0] * w];
    edge.set(m.elements[0]!, m.elements[1]!, m.elements[2]!);
    for (const i of [0, 1]) {
      const side = i ? -1 : 1;
      P.set(side * 0.31, high, side * out).applyMatrix4(m);
      Q.set(side * 0.31, high, -side * out).applyMatrix4(m);
      ram(grips, i, P, Q);
    }
    lie(0);
    lie(1);
    for (const mesh of [nose, tail, wheels, box, tongs, stems, legs, arms, ...rams, ...grips]) mesh.instanceMatrix.needsUpdate = true;
  };
  // It starts with a drag behind it, on its way to the landing.
  s.at = stops[0] + 26;
  waiting();
  drags[1]!.on = false;
  for (let q = stops[0]; q < stops[0] + 26; q += 0.5) {
    s.at = q;
    stand();
    pull();
  }
  s.at = stops[0] + 26;
  draw();
  return (dt: number) => {
    if (dt <= 0) return;
    const goal = s.state === 1 ? stops[1] : stops[0] + (s.at > stops[0] + 1 ? whole : 0);
    const left = goal - s.at;
    if (s.state === 0 || s.state === 1) {
      const most = s.state === 1 ? 2.6 : 3.9;
      s.v = Math.max(0.12, Math.min(s.v + 0.8 * dt, most, Math.sqrt(2 * 0.9 * Math.max(0, left))));
      const go = Math.min(left, s.v * dt);
      s.at += go;
      s.rolled += go;
      if (left < 0.03) {
        s.v = s.wait = 0;
        s.state = s.state === 1 ? 2 : 3;
        // The round is closed, so its end is also its start.
        if (s.state === 3) s.at = stops[0];
      }
      s.roll += (dt * s.v) / 2.4;
      if (s.roll > 1 && !small) {
        s.roll = 0;
        dust(R.x, R.y + 0.4, R.z);
        if (s.state === 1) dust(drags[0]!.top.x, drags[0]!.top.y, drags[0]!.top.z);
      }
      stand();
      if (s.state === 1) pull();
    } else if (s.state === 2) {
      // Setting the bunch down, letting go of it, and lifting the open grapple clear.
      const before = s.wait;
      s.wait += dt;
      const d = drags[0]!;
      if (s.wait < 1.8) {
        swing(CARRY, REACH, s.wait / 1.8);
        pull();
      } else {
        if (before < 1.8) swing(CARRY, REACH, 1);
        s.open = Math.min(1, (s.wait - 1.8) / 1.5);
        if (s.open > 0.2) {
          s.fall += 9.81 * dt;
          d.butt.y = Math.max(deck(d.butt.x, d.butt.z) + LIE, d.butt.y - s.fall * dt);
        }
        if (s.wait > 3.3) swing(REACH, EMPTY, (s.wait - 3.3) / 2);
      }
      if (s.wait > 5.5) {
        Object.assign(drags[1]!, { on: true });
        drags[1]!.butt.copy(d.butt);
        drags[1]!.top.copy(d.top);
        waiting();
        [s.state, s.fall] = [0, 0];
      }
    } else {
      // Reaching down over the next one, closing under it, and lifting its butts off the ground.
      s.wait += dt;
      if (s.wait < 2.2) swing(EMPTY, REACH, s.wait / 2);
      s.open = Math.max(0, 1 - Math.max(0, s.wait - 2.2) / 1.8);
      if (s.wait > 4.2) {
        swing(REACH, CARRY, (s.wait - 4.2) / 1.8);
        pull();
      }
      if (s.wait > 6.2) {
        s.state = 1;
        drags[1]!.on = false;
      }
    }
    draw();
  };
}
