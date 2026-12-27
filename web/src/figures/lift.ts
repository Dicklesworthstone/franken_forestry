/**
 * A log loader filling the truck. Rust steps the whole job two thousand times a second: oil on both sides of every piston,
 * eight linked parts, a swing motor, and each log as a loose body that the jaws have to hold. An operator picks the logs
 * and works the valves. This file puts what it says on the screen.
 */
import { PerspectiveCamera, Scene, Vector3, Vector4 } from "three";
import type { Lift } from "../machines/engine";
import { BOOM, FOOT, loader, stake } from "../machines/loader";
import { Logs } from "../machines/logs";
import { Workshop } from "../machines/metal";
import type { Cutter, Point } from "../machines/parts";
import { truck } from "../machines/truck";
import { Forest, ROW } from "../nature/forest";
import { clearing, height, past, ROOM } from "../nature/landing";
import { Studio } from "../nature/light";
import { type Machines, machines } from "../nature/machines";
import { wind } from "../nature/wind";
import { DT, Job, type Order, type Report } from "./job";
import { breathe, clamp, fit, loop, mix, narrow, pace, pixels, reduced, rng, settle } from "./lib";
import { rendererFor } from "./renderer";
import type { Answer, Hire } from "./stepper";

export type Look = "job" | "rams" | "swing" | "grapple";
export interface Asked {
  /** Metres long, radius at the thick and thin ends, tons to load, and how far out the truck stands. */
  length: number;
  butt: number;
  top: number;
  tons: number;
  out: number;
}
export interface Yard {
  /** Starts the job again with these logs and this truck. */
  ask(a: Asked): void;
  look(at: Look): void;
  open(on: boolean): void;
  fast(on: boolean): void;
}
export type Tell = (read: (name: string) => number, rate: number) => void;

const DAY = {
  sun: new Vector3(-0.42, 0.92, -0.72),
  sunlight: new Vector3(13.5, 11.9, 9.5),
  skylight: new Vector3(0.66, 0.84, 1.1),
  earthlight: new Vector3(0.36, 0.27, 0.18),
  mist: 0.0038,
  mistHigh: 34,
  exposure: 0.62,
  hilly: 0,
  canopy: 19,
  heights: [0.02, 0.45, 1, 1.7, 2.6, 3.8, 5.6, 9],
  blur: 0.05,
};
/** The fewest milliseconds of each frame that may go into stepping. */
const BUDGET = 13;
/** The middle of the pile and the way its logs point, as in loader.rs: turned this far round, this far out, at this angle. */
const PILE = [1.92, 6.5, 1.72] as const;
/** The middle of the logs on the trailer, from the middle of the truck's drive axles. */
const LOAD_AT = 0.45 - 5.55;

interface View {
  /** What it looks at: a fixed place, a place on the upper works, or the grapple. */
  on: "ground" | "upper" | "grapple";
  at: [number, number, number];
  /** Degrees round from +x toward +z, degrees up, metres away. */
  yaw: number;
  pitch: number;
  far: number;
  near: number;
  fov: number;
  tall?: number;
  back: number;
  rate: number;
  ghost: number;
  open?: boolean;
  lamp?: [number, number, number, number];
  sun: number;
}
const VIEWS: Record<Look, View> = {
  job: { on: "ground", at: [2.6, 2.35, -0.6], yaw: 231, tall: 222, pitch: 13, far: 21, near: 6, fov: 34, back: 1.5, rate: 1, ghost: 0, sun: 19 },
  rams: { on: "upper", at: [2.3, 4.1, 0], yaw: -82, pitch: 4, far: 8.2, near: 3, fov: 34, back: 1.5, rate: 1, ghost: 0, open: true, sun: 11 },
  swing: { on: "upper", at: [-0.2, 2.36, -0.36], yaw: -112, pitch: 30, far: 2.05, near: 0.8, fov: 34, back: 1.3, rate: 1 / 6, ghost: 1, lamp: [-0.9, 3.6, -1.8, 1], sun: 5 },
  grapple: { on: "grapple", at: [0, 0.1, 0], yaw: 236, pitch: 12, far: 5.6, near: 1.6, fov: 34, back: 1.4, rate: 1, ghost: 0, sun: 9 },
};
const RAD = Math.PI / 180;

type Ask = (order: Order) => Promise<Report>;
/** The job steps in a worker of its own when one starts, so that the pile settles and the physics runs on another core
 *  while the page draws. Otherwise it steps here, in turns short enough for the page to draw between them. */
function hire(m: Machines): Ask {
  const here = (): Ask => {
    const job = new Job(m);
    return (order) => pace(job.work(order), 12);
  };
  const meta = document.querySelector<HTMLMetaElement>('meta[name="ff-machines"]');
  if (typeof Worker !== "function" || !meta?.dataset.worker) return here();
  const worker = new Worker(meta.dataset.worker, { type: "module", name: "loader" });
  const waiting: { order: Order; ok: (r: Report) => void; no: (e: Error) => void }[] = [];
  let answered = false;
  let instead: Ask | undefined;
  const fail = (why: string) => {
    if (instead) return;
    worker.terminate();
    if (answered) {
      // Too late to start again here: the job it had is gone.
      instead = () => Promise.reject(Error(why));
      for (const w of waiting.splice(0)) w.no(Error(why));
      return;
    }
    // Nothing has come back yet, so the page can take the job from the start.
    instead = here();
    for (const w of waiting.splice(0)) instead(w.order).then(w.ok, w.no);
  };
  worker.onmessage = ({ data }: MessageEvent<Answer>) => {
    if ("failed" in data) return fail(data.failed);
    answered = true;
    waiting.shift()?.ok(data);
  };
  worker.onerror = (e) => {
    e.preventDefault();
    fail(e.message || "The loader's worker stopped");
  };
  const send = (h: Hire) => worker.postMessage(h);
  send({ kind: "open", wasm: meta.content });
  return (order) =>
    instead
      ? instead(order)
      : new Promise((ok, no) => {
          waiting.push({ order, ok, no });
          send(order);
        });
}

export async function lift(root: HTMLElement, canvas: HTMLCanvasElement, first: Asked, tell: Tell): Promise<Yard | undefined> {
  const small = innerWidth < 1000;
  const renderer = await rendererFor(canvas, false, false);
  if (!renderer) return;
  renderer.autoClear = false;
  const m = await machines();
  // Making the graphics context took over 130 ms at phone size with the processor slowed four times, so the scene
  // and its machines start in another turn.
  await breathe();
  const scene = new Scene();
  const camera = new PerspectiveCamera(34, 1, 0.1, 420);
  const map = small ? 2048 : 4096;
  const studio = new Studio(renderer, DAY, small ? { shade: map, steps: 8, share: 0.4 } : { shade: map, steps: 14, share: 0.5 });
  scene.add(studio.sky());
  // The truck has a workshop of its own, so that it stays solid when the loader is seen through.
  const [shop, garage] = [new Workshop(studio, 0.24), new Workshop(studio, 0.24)];
  shop.shared.dusty!.value = 0.35;
  garage.shared.dusty!.value = 0.5;

  /* The job. */
  let want = { ...first };
  let seed = 5;
  const job = hire(m);
  let names = new Map<string, number>();
  let now: Float32Array = new Float32Array(0);
  let places: Float32Array = new Float32Array(0);
  const read = (n: string) => {
    const i = names.get(n);
    if (i === undefined) throw Error(`The loader has no ${n}`);
    return now[i]!;
  };
  const take = (r: Report) => {
    if (r.names) names = new Map(r.names.split(",").map((n, i) => [n, i]));
    now = r.now;
    places = r.logs;
  };
  // The logs drop into place before anyone looks, while the machines are made.
  const settled = job({ kind: "begin", want, seed, settle: true });

  /* The machines. Teeth are cut from the shapes Rust checks. */
  const cut: Cutter = (teeth, module, shift, o = {}) => {
    const steps = small ? Math.min(3, o.steps ?? 3) : (o.steps ?? 6);
    const f = m.tooth(teeth, module, o.pressure ?? 20, shift, o.internal ? 0 : 5e-5, o.internal ?? false, steps);
    return Array.from({ length: f.length / 2 }, (_, i) => [f[i * 2]!, f[i * 2 + 1]!] as Point);
  };
  const valves: Lift = (inlet, at) => m.lift(inlet, at);
  const rig = await loader({ shop, scene, cut, rest: breathe });
  await breathe();
  const lorry = await truck({ shop: garage, scene, renderer, cut, lift: valves, shifts: m.shifts, dice: rng(7), rest: breathe, full: 25_400, bark: 256 });
  lorry.pile(0);
  lorry.fade(0);
  lorry.root.rotation.y = -Math.PI / 2;
  // An empty truck with its engine off, standing on its springs.
  const parked = new m.Rig(0, 0, 0, 1);
  const parts = parked.names().split(",");
  const stood = parked.step(1 / 4000);
  const standing = new Float32Array(m.memory.buffer, stood, parts.length).slice();
  parked.free();
  const stands = (n: string) => {
    const i = parts.indexOf(n);
    if (i < 0) throw Error(`The truck has no ${n}`);
    // The load presses the springs down as far as Rust says it does.
    return standing[i]! + (n === "lift" ? read("sink") : 0);
  };
  // The logs and the clearing each bake textures, so each starts in a turn of its own.
  await breathe();
  const logs = new Logs(garage, scene, renderer, small ? 512 : 1024, small ? 14 : 24);
  const laid = await settled;
  take(laid);
  const [high, half] = laid.stakes!.slice(8) as unknown as [number, number];
  const posts = [0, 1, 2, 3].map(() => {
    const at = shop.group(scene);
    shop.add(at, stake(high, half));
    return at;
  });
  const lay = (r: Report, out: number) => {
    const at = r.stakes!;
    posts.forEach((p, i) => p.position.set(at[i * 2]!, 0, at[i * 2 + 1]!));
    logs.size(r.sizes!);
    lorry.root.position.set(out, 0, -LOAD_AT);
  };
  lay(laid, want.out);

  /* The land. */
  const heap: [number, number, number] = [PILE[1] * Math.cos(PILE[0]), -PILE[1] * Math.sin(PILE[0]), PILE[2]];
  await breathe();
  const land = await clearing(renderer, studio, scene, small ? 1500 : 5200, small ? 512 : 1024, want.out, heap, breathe);
  await breathe();
  const u = rng(23);
  const pines: { x: number; z: number; h: number; dbh: number; crown: number; wide: number; near: boolean }[] = [];
  const gap = small ? 4.4 : 3.6;
  const deep = small ? 15 : 21;
  for (let x = -ROOM.x - deep; x < ROOM.x + deep; x += gap)
    for (let z = -ROOM.z - deep; z < ROOM.z + deep; z += gap) {
      const [px, pz] = [ROOM.at[0] + x + (u() - 0.5) * gap * 0.6, ROOM.at[1] + z + (u() - 0.5) * gap * 0.6];
      const p = past(px, pz);
      if (p < 2.2 || p > deep) continue;
      const h = 17.5 + 4 * u();
      const dbh = h / 70;
      // Young pines close the view at the back, so that no sky shows under the crowns.
      const back = p > deep - 5;
      const tall = back ? 8 + 7 * u() : h;
      pines.push({ x: px, z: pz, h: tall, dbh: back ? 0.15 : dbh, crown: back ? 0.93 : p < 6 ? 0.58 : 0.42, wide: Math.min(0.35 + 8 * dbh, 0.24 * tall) * (back ? 1.6 : 1.1), near: p < 7 });
      // Seedlings along the edge, and a second storey of young trees under the old ones.
      if (p < 4.4 ? u() < 0.6 : u() < (small ? 0.3 : 0.55)) {
        const young = p < 4.4 ? 1.4 + 3.6 * u() * u() : 3 + 5 * u();
        pines.push({ x: px + (u() - 0.5) * 2.4, z: pz + (u() - 0.5) * 2.4, h: young, dbh: young / 70, crown: 0.92, wide: 0.38 * young, near: p < 4.4 });
      }
    }
  const of = (near: boolean) => pines.map((_, i) => i).filter((i) => pines[i]!.near === near);
  const forest = await pace(
    Forest.grow(
      renderer,
      studio,
      scene,
      pines.length,
      small
        ? [{ shapes: 3, grade: 0, sides: 7, rings: 8, trees: pines.map((_, i) => i) }]
        : [
            { shapes: 4, grade: 1, sides: 12, rings: 16, trees: of(true) },
            { shapes: 5, grade: 0, sides: 6, rings: 7, trees: of(false) },
          ],
      { needles: small ? 256 : 512, bark: 512 },
    ),
    12,
  );
  await breathe();
  pines.forEach((p, i) => {
    forest.put(i, ROW.place, p.x, height(p.x, p.z) - 0.06, p.z, p.h);
    forest.put(i, ROW.size, p.dbh, p.crown, p.wide, u());
    forest.put(i, ROW.state, 0, 0, 1, 0);
  });
  const air = await wind(pines.map((p) => [p.x, p.z]), 0.42, { speed: 3, toward: 0.6, top: 19, seed: 5 });
  const sizes = Float32Array.from(pines.flatMap((p) => [p.h, p.dbh]));
  await air.ready(sizes);
  const bends = air.grow(sizes);
  pines.forEach((_, i) => {
    forest.cells.set(bends.subarray(i * 8, i * 8 + 4), (ROW.bend1 * pines.length + i) * 4);
    forest.cells.set(bends.subarray(i * 8 + 4, i * 8 + 8), (ROW.bend2 * pines.length + i) * 4);
  });
  forest.state.needsUpdate = true;

  /* How it is looked at. */
  let name: Look = "job";
  let bare = false;
  let hurry = false;
  let rate = 1;
  let owed = 0;
  // Milliseconds one step takes here, and the share of the wanted speed this machine reaches.
  let cost = 0;
  let kept = 1;
  // How fast the upper works go round, in radians a second.
  let turning = 0;
  let time = 0;
  let rested = 0;
  const at = new Vector3(...VIEWS.job.at);
  const eye = { yaw: 0, pitch: 0, far: 26, fov: 34, ghost: 0, lamp: new Vector4(0, 4, -3, 0) };
  const goal = { yaw: VIEWS.job.yaw, pitch: VIEWS.job.pitch, far: VIEWS.job.far };
  Object.assign(eye, { yaw: goal.yaw, pitch: goal.pitch });
  const mark = new Vector3();
  const lamp = new Vector4();
  let aspect = 1.6;
  const upper = (x: number, z: number): [number, number] => {
    const [c, s] = [Math.cos(read("turn")), Math.sin(read("turn"))];
    return [x * c + z * s, -x * s + z * c];
  };
  /** Puts `mark` on what the view looks at. */
  const find = (v: View) => {
    if (v.on === "ground") return mark.set(...v.at);
    if (v.on === "grapple") return rig.grip.getWorldPosition(mark).add(new Vector3(...v.at));
    const [x, z] = upper(v.at[0], v.at[2]);
    if (name !== "rams") return mark.set(x, v.at[1], z);
    // Keeps both cylinders in the picture as the boom goes up and down.
    const high = FOOT[1] + 0.42 * BOOM * Math.sin(read("boom"));
    const far = FOOT[0] + 0.5 * BOOM * Math.cos(read("boom"));
    const [bx, bz] = upper(far, 0);
    return mark.set(bx, high, bz);
  };
  const facing = (v: View) => (aspect < 1.2 ? (v.tall ?? v.yaw) : v.yaw);

  const aimSun = () => {
    const v = VIEWS[name];
    find(v);
    if (v.on === "ground") mark.set(3, 1.5, -0.5);
    studio.aim(mark, v.sun, 44);
    for (const s of [shop, garage]) (s.shared.sharpStep!.value as { set(x: number, y: number): void }).set(1.4 / map, (2.8 * v.sun) / map);
  };
  // A narrow screen needs a longer look to take in the same machine.
  const reach = (a: number) => eye.far * clamp((VIEWS[name].on === "ground" ? 1.6 : 1.25) / a, 1, VIEWS[name].back);
  /** Puts the camera `far` from what it looks at, inside the clearing and off the ground, and says how far that is. */
  const stand = (far: number) => {
    const yaw = eye.yaw * RAD - (VIEWS[name].on === "upper" ? read("turn") : 0);
    const pitch = eye.pitch * RAD;
    camera.position.set(at.x + far * Math.cos(yaw) * Math.cos(pitch), at.y + far * Math.sin(pitch), at.z + far * Math.sin(yaw) * Math.cos(pitch));
    for (let i = 0; i < 12 && past(camera.position.x, camera.position.z) > -1.5; i++) camera.position.lerp(at, 0.06);
    camera.position.y = Math.max(camera.position.y, 0.5);
    return camera.position.distanceTo(at);
  };
  let start: ReturnType<typeof settle> | undefined;
  /** Set when a new job has put the machine somewhere else at once: the camera goes there with it. */
  let jumped = false;
  const place = (dt: number) => {
    const v = VIEWS[name];
    const k = dt < 0 ? 1 : 1 - Math.exp(-dt * 3.4);
    const turn = dt < 0 ? 1 : 1 - Math.exp(-dt * 9);
    // Something that moves is followed closely once the camera has reached it. Gliding after a machine that has just
    // been put back at the start would take the camera through its boom on the way.
    find(v);
    const close = jumped ? 1 : v.on === "ground" || at.distanceTo(mark) > 1.5 ? k : dt < 0 ? 1 : 1 - Math.exp(-dt * 7);
    jumped = false;
    at.lerp(mark, close);
    eye.yaw = mix(eye.yaw, goal.yaw, turn);
    eye.pitch = mix(eye.pitch, goal.pitch, turn);
    eye.far = mix(eye.far, goal.far, k);
    eye.fov = mix(eye.fov, v.fov, k);
    const clear = bare ? 1 : v.ghost;
    eye.ghost = Math.abs(eye.ghost - clear) < 0.01 ? clear : mix(eye.ghost, clear, k);
    rig.reveal(bare || !!v.open || name === "swing");
    const l = v.lamp ?? [0, 4, -3, 0];
    const [lx, lz] = upper(l[0], l[2]);
    eye.lamp.lerp(lamp.set(lx, l[1], lz, l[3]), k);
    stand(reach(aspect));
    // Where its still was taken, while the canvas fades in over it: along the same line, so still inside the clearing.
    if (start && start.k !== 1) {
      camera.position.sub(at).multiplyScalar(start.k).add(at);
      camera.position.y = Math.max(camera.position.y, 0.5);
    }
    camera.fov = narrow(eye.fov, start?.z ?? 1);
    camera.near = v.near * 0.1;
    camera.updateProjectionMatrix();
    camera.lookAt(at);
    camera.updateMatrixWorld();
  };
  const blow = (dt: number) => {
    const { sway, limbs } = air.step(dt);
    forest.swayCells.set(sway);
    for (let i = 0; i < 64; i++) {
      const long = limbs[i * 4 + 3]!;
      for (let k = 0; k < 3; k++) forest.twigCells[i * 4 + k] = limbs[i * 4 + k]! / long;
    }
    forest.sway.needsUpdate = forest.twig.needsUpdate = true;
    land.uniforms.time.value = time;
  };
  const pose = () => {
    rig.fade(eye.ghost);
    garage.fade(0);
    rig.pose(read);
    lorry.pose(stands, 0);
    logs.move(places);
    scene.updateMatrixWorld(true);
  };
  const picture = () => {
    (shop.shared.lampAt!.value as Vector4).copy(eye.lamp);
    studio.cast(shop.casters, garage.casters, forest.casters);
    studio.render(scene, camera);
  };

  /* Fewer pixels, never fewer parts, on a machine that cannot keep up. */
  let [full, share] = [1, 1];
  const size = () => {
    // Size and pixel ratio in one step: setting the ratio first made a buffer at the old size, thrown away at once.
    renderer.setDrawingBufferSize(canvas.clientWidth, canvas.clientHeight, full * share);
    studio.resize(canvas.width, canvas.height);
  };
  const keepUp = pixels(
    (less) => {
      if (less === share || full * less < 0.6) return;
      share = less;
      size();
    },
    { window: 40, step: 0.8, floor: 0.4 },
  );

  // While a new job is being laid out no steps go out, and the last one stays in the picture.
  let laying = 0;
  const restart = () => {
    seed = (seed * 7 + 3) % 1009;
    const out = want.out;
    laying++;
    void job({ kind: "begin", want, seed, settle: false }).then((r) => {
      take(r);
      lay(r, out);
      land.uniforms.tracks.value = [out, 0, 0, 0];
      [owed, rested] = [0, 0];
      jumped = true;
      laying--;
      if (!ticker.running) still();
    });
  };
  // One frame's steps are out at a time; the worker steps while the page draws, and the next frame shows them.
  let busy = false;
  let frameMs = 16;
  let said = 0;
  const frame = (dt: number) => {
    keepUp(dt);
    const v = VIEWS[name];
    // The swing gears are slowed down only while they turn, so nobody waits in front of gears that stand still.
    const slow = name === "swing" && turning < 0.03 ? 1 : v.rate;
    rate = Math.exp(mix(Math.log(rate), Math.log(slow * (hurry ? 4 : 1)), 1 - Math.exp(-dt * 4)));
    owed += Math.min(dt, 0.05) * rate;
    frameMs = mix(frameMs, dt * 1000, 0.1);
    const due = Math.floor(owed / DT);
    // The steps may take most of a frame, since they take it from another core, and no less than they could here.
    const steps = cost ? Math.min(due, Math.max(10, Math.floor(Math.max(BUDGET, 0.8 * frameMs) / cost))) : due;
    if (steps && !busy && !laying) {
      busy = true;
      void job({ kind: "step", steps }).then((r) => {
        const was = read("turn");
        take(r);
        turning = mix(turning, Math.abs(read("turn") - was) / (steps * DT), 1 - Math.exp(-dt * 12));
        cost = cost ? mix(cost, r.each, 0.08) : r.each;
        busy = false;
      });
      // What a slow machine cannot reach is dropped, so the picture runs slower and stays smooth.
      owed -= due * DT;
      kept = mix(kept, steps / due, 1 - Math.exp(-dt * 1.5));
    }
    // A full truck stands a while, and then the next one is there.
    if (read("job") === 9 && !laying && (rested += dt) > 9) restart();
    time += dt;
    blow(dt);
    pose();
    start?.step(dt);
    place(dt);
    if (v.on !== "ground") aimSun();
    picture();
    if ((said += dt) > 0.12) {
      said = 0;
      tell(read, rate * kept);
    }
  };
  const still = () => {
    pose();
    place(-1);
    aimSun();
    picture();
    tell(read, 1);
  };

  /* Drag to walk round it. */
  const hand = { used: false, down: false, drag: false, x: 0, y: 0 };
  canvas.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" && e.button) return;
    Object.assign(hand, { down: true, drag: false, x: e.clientX, y: e.clientY });
  });
  const swing = (yaw: number, pitch: number) => {
    hand.used = true;
    goal.yaw += yaw;
    goal.pitch = clamp(goal.pitch + pitch, 1, 70);
    if (!ticker.running) still();
  };
  canvas.addEventListener("pointermove", (e) => {
    if (!hand.down) return;
    const [dx, dy] = [e.clientX - hand.x, e.clientY - hand.y];
    if (!hand.drag && Math.hypot(dx, dy) < 5) return;
    if (!hand.drag) canvas.setPointerCapture(e.pointerId);
    Object.assign(hand, { drag: true, x: e.clientX, y: e.clientY });
    swing(dx * 0.3, dy * 0.22);
  });
  for (const type of ["pointerup", "pointercancel"] as const) canvas.addEventListener(type, () => (hand.down = false));
  canvas.addEventListener("keydown", (e) => {
    const way = { ArrowLeft: [-8, 0], ArrowRight: [8, 0], ArrowUp: [0, 6], ArrowDown: [0, -6] }[e.key];
    if (!way) return;
    e.preventDefault();
    swing(way[0]!, way[1]!);
  });

  blow(0);
  rig.reveal(true);
  eye.ghost = 1;
  pose();
  place(-1);
  aimSun();
  rig.fade(1);
  await studio.warm(scene, camera, shop.casters, garage.casters, forest.casters);
  eye.ghost = 0;
  fit(
    canvas,
    (w, h, ratio) => {
      full = ratio;
      if (w / h !== aspect) start?.drop();
      aspect = w / h;
      camera.aspect = aspect;
      if (!hand.used) goal.yaw = facing(VIEWS[name]);
      size();
      // Until `settle` the camera is not where the still was taken, and the picture drawn here when the figure opened
      // (about 85 ms at phone size with the processor slowed four times) was drawn again straight after it, before the
      // canvas is shown. With motion turned off the job is finished first, and the readings wait for it.
      if (start || reduced) still();
    },
    small ? 1.75 : 1.5,
    true,
  );
  // With motion turned off, the picture is of a job half done.
  if (reduced) {
    take(await job({ kind: "finish" }));
    still();
  }
  start = settle(canvas.parentElement!, aspect, (a) => stand(reach(a)));
  still();
  root.dataset.live = "";
  const ticker = loop(canvas, frame, !reduced);

  return {
    ask(a) {
      want = { ...a };
      restart();
    },
    look(to) {
      name = to;
      const v = VIEWS[to];
      Object.assign(goal, { yaw: facing(v), pitch: v.pitch, far: v.far });
      // Take the short way round.
      eye.yaw = goal.yaw + ((((eye.yaw - goal.yaw + 180) % 360) + 360) % 360) - 180;
      aimSun();
      if (!ticker.running) still();
    },
    open(on) {
      bare = on;
      if (!ticker.running) still();
    },
    fast(on) {
      hurry = on;
    },
  };
}
