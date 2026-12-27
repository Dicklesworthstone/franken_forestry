/**
 * The log truck on its road. Rust steps the whole machine four thousand times a second: gas in six cylinders, a clutch,
 * the gears, shafts, tires and springs, and a driver who holds a speed. This file puts what it says on the screen.
 */
import { PerspectiveCamera, Scene, Vector3, Vector4 } from "three";
import type { Lift } from "../machines/engine";
import { Workshop } from "../machines/metal";
import type { Cutter, Point } from "../machines/parts";
import { truck } from "../machines/truck";
import { Forest, ROW } from "../nature/forest";
import { Studio } from "../nature/light";
import { machines } from "../nature/machines";
import { AHEAD, BEHIND, CLEARING, GAP, LANE, Road } from "../nature/road";
import { wind } from "../nature/wind";
import { breathe, clamp, fit, loop, mix, narrow, pace, pixels, reduced, rng, settle } from "./lib";
import { rendererFor } from "./renderer";

export type Look = "truck" | "engine" | "gearbox" | "axles" | "load";
export interface Asked {
  /** Kilograms of logs, rise over run, and metres a second. */
  logs: number;
  grade: number;
  speed: number;
}
export interface Drive {
  ask(a: Asked): void;
  look(at: Look): void;
  open(on: boolean): void;
  /** Stops the truck and lets the driver pull away again. */
  again(): void;
}
export type Tell = (read: (name: string) => number, rate: number) => void;

const DAY = {
  sun: new Vector3(0.5, 0.95, 0.72),
  sunlight: new Vector3(13.5, 11.9, 9.5),
  skylight: new Vector3(0.66, 0.84, 1.1),
  earthlight: new Vector3(0.3, 0.29, 0.19),
  mist: 0.0034,
  mistHigh: 34,
  exposure: 0.62,
  hilly: 0,
  canopy: 19,
  heights: [0.02, 0.5, 1.2, 2.2, 3.8, 7, 12, 18],
  blur: 0.05,
};
/** Rust's own step, in seconds. */
const DT = 1 / 4000;
/** The most logs the trailer is drawn with, in kilograms: 28 short tons. */
export const FULL = 25_400;

interface View {
  at: [number, number, number];
  /** Degrees round from straight ahead toward the truck's right, degrees up, and metres away. */
  yaw: number;
  pitch: number;
  far: number;
  near: number;
  fov: number;
  /** Where to stand on a narrow screen, and how much further back at most. */
  tall?: number;
  back: number;
  /** Seconds of the truck's time for each second watched. */
  rate: number;
  /** How clear the bodywork is, the work lamp, and half the width of the sun's map. */
  ghost: number;
  lamp?: [number, number, number, number];
  sun: number;
}
const VIEWS: Record<Look, View> = {
  truck: { at: [-1.2, 1.75, 0], yaw: 34, tall: 22, back: 1.45, pitch: 9, far: 17.5, near: 9, fov: 32, rate: 1, ghost: 0, sun: 21 },
  engine: { at: [5.12, 1.22, 0], yaw: 62, back: 1.5, pitch: 17, far: 3.5, near: 1.6, fov: 32, rate: 1 / 25, ghost: 1, lamp: [5.9, 2.4, 2.2, 1], sun: 5 },
  gearbox: { at: [3.98, 0.9, 0], yaw: 64, back: 1.5, pitch: 20, far: 2.3, near: 1.1, fov: 32, rate: 1 / 10, ghost: 1, lamp: [4.5, 2.1, 1.7, 0.9], sun: 5 },
  axles: { at: [0.45, 0.55, 0], yaw: 15, back: 1, pitch: 34, far: 1.62, near: 0.7, fov: 42, rate: 1 / 12, ghost: 1, lamp: [1.6, 2.1, 1.6, 0.9], sun: 5 },
  load: { at: [-5.2, 2.3, 0], yaw: 146, tall: 155, back: 1.6, pitch: 14, far: 12.5, near: 6, fov: 34, rate: 1, ghost: 0, sun: 16 },
};
const RAD = Math.PI / 180;
/** The road rolls and the axles bounce, so these readings are averaged over so many of the truck's seconds. */
const MEANT: Record<string, number> = { flow: 12, along: 12, power: 1, load0: 3, load1: 3, load2: 3, load3: 3, load4: 3 };

export async function drive(root: HTMLElement, canvas: HTMLCanvasElement, first: Asked, tell: Tell): Promise<Drive | undefined> {
  const small = innerWidth < 1000;
  const renderer = await rendererFor(canvas, false, false);
  if (!renderer) return;
  renderer.autoClear = false;
  const m = await machines();
  const scene = new Scene();
  const camera = new PerspectiveCamera(32, 1, 0.1, 420);
  const map = small ? 2048 : 4096;
  const studio = new Studio(renderer, DAY, small ? { shade: map, steps: 8, share: 0.4 } : { shade: map, steps: 14, share: 0.5 });
  scene.add(studio.sky());
  const shop = new Workshop(studio, 0.24, LANE, CLEARING);
  shop.shared.dusty!.value = 0.32;

  /* The machine. Teeth and cams are cut from the shapes Rust checks. */
  const cut: Cutter = (teeth, module, shift, o = {}) => {
    const steps = small ? Math.min(3, o.steps ?? 3) : (o.steps ?? 6);
    const f = m.tooth(teeth, module, o.pressure ?? 20, shift, o.internal ? 0 : 5e-5, o.internal ?? false, steps);
    return Array.from({ length: f.length / 2 }, (_, i) => [f[i * 2]!, f[i * 2 + 1]!] as Point);
  };
  const lift: Lift = (inlet, at) => m.lift(inlet, at);
  const make = (a: Asked) => new m.Rig(a.logs, a.speed, a.grade, 1);
  let rig = make(first);
  const names = new Map(rig.names().split(",").map((n, i) => [n, i]));
  let now = new Float32Array(names.size);
  const read = (n: string) => {
    const i = names.get(n);
    if (n === "along") return now[names.get("speed")!]!;
    if (i === undefined) throw Error(`The truck has no ${n}`);
    return now[i]!;
  };
  const mean: Record<string, number> = {};
  const weight: Record<string, number> = {};
  const step = (dt: number) => {
    const at = rig.step(dt);
    now = new Float32Array(m.memory.buffer, at, names.size).slice();
    for (const n in MEANT) {
      const old = Math.exp(-dt / MEANT[n]!);
      mean[n] = (mean[n] ?? 0) * old + read(n) * (1 - old);
      weight[n] = (weight[n] ?? 0) * old + 1 - old;
    }
  };
  const settleIn = (seconds: number) => {
    for (let t = 0; t < seconds; t += 0.05) step(0.05);
  };
  // Half a minute of driving before anyone looks, with the page getting a turn every few milliseconds.
  await pace(
    (function* () {
      for (let i = 0; i < 610; i++) {
        step(0.05);
        yield;
      }
    })(),
    12,
  );
  const lorry = await truck({ shop, scene, renderer, cut, lift, shifts: m.shifts, dice: rng(7), rest: breathe, full: FULL, bark: small ? 512 : 1024 });
  lorry.pile(first.logs);

  /* The land. */
  await breathe();
  const road = await Road.make(renderer, studio, scene, small ? 1600 : 5200, small ? 512 : 1024, breathe);
  await breathe();
  const u = rng(23);
  const ring = BEHIND + AHEAD - 24;
  const [rows, gap] = small ? [3, 4.4] : [5, 3.7];
  // Uneven young pines fill in behind, so that no sky shows under the crowns.
  const deep = CLEARING + rows * 3.4 + 2;
  const pines: { s: number; q: number; h: number; dbh: number; crown: number; row: number; seed: number }[] = [];
  for (const side of [-1, 1])
    for (let row = -1; row < rows; row++)
      for (let s = 0; s < ring - gap / 2; s += row < 0 ? gap * 3 : gap) {
        // Seedlings from the stand fill the edge, where there is light for them.
        const young = row < 0;
        const h = young ? 1.6 + 4 * u() * u() : 17.5 + 4 * u();
        const q = young ? CLEARING - 2 + 1.6 * u() : CLEARING + row * 3.4 + 0.7 * (u() - 0.5);
        pines.push({ s: s + (u() - 0.5) * gap * 0.55, q: side * q, h, dbh: h / 70, crown: young ? 0.92 : row === 0 ? 0.6 : 0.42, row, seed: u() });
      }
  for (const side of [-1, 1])
    for (let s = 0; s < ring - 2; s += small ? 7 : 4.6) pines.push({ s, q: side * (deep + 7 * u()), h: 8 + 7 * u(), dbh: 0.15, crown: 0.93, row: rows, seed: u() });
  const wide = (h: number, dbh: number) => Math.min(0.35 + 8 * dbh, 0.24 * h);
  const of = (from: number, to: number) => pines.map((_, i) => i).filter((i) => pines[i]!.row >= from && pines[i]!.row < to);
  const forest = await pace(
    Forest.grow(
      renderer,
      studio,
      scene,
      pines.length,
      small
        ? [
            { shapes: 3, grade: 0, sides: 7, rings: 8, trees: of(0, rows + 1) },
            { shapes: 2, grade: 0, sides: 5, rings: 6, trees: of(-1, 0), young: true },
          ]
        : [
            { shapes: 4, grade: 1, sides: 12, rings: 16, trees: of(0, 1) },
            { shapes: 5, grade: 0, sides: 6, rings: 7, trees: of(1, rows + 1) },
            { shapes: 5, grade: 1, sides: 8, rings: 10, trees: of(-1, 0), young: true },
          ],
      { needles: small ? 256 : 512, bark: 512 },
    ),
    12,
  );
  await breathe();
  pines.forEach((p, i) => {
    forest.put(i, ROW.size, p.dbh, p.crown, wide(p.h, p.dbh) * (p.row < 0 || p.row === rows ? 1.6 : 1.1), p.seed);
    forest.put(i, ROW.state, 0, 0, 1, 0);
  });
  const air = await wind(pines.map((p) => [p.s, p.q]), 0.42, { speed: 3, toward: 0.6, top: 19, seed: 5 });
  const sizes = Float32Array.from(pines.flatMap((p) => [p.h, p.dbh]));
  await air.ready(sizes);
  const bends = air.grow(sizes);
  pines.forEach((_, i) => {
    forest.cells.set(bends.subarray(i * 8, i * 8 + 4), (ROW.bend1 * pines.length + i) * 4);
    forest.cells.set(bends.subarray(i * 8 + 4, i * 8 + 8), (ROW.bend2 * pines.length + i) * 4);
  });

  /* What is asked for, and how it is looked at. */
  let want = { ...first };
  let grade = first.grade;
  let name: Look = "truck";
  let bare = false;
  let rate = 1;
  /** Seconds of driving still to run through at once, so that a slowed view shows where a change leads. */
  let ahead = 0;
  let owed = 0;
  let time = 0;
  /** Seconds of driving the shutter stays open for: half of each frame. */
  let shutter = 0;
  const eye = { at: new Vector3(...VIEWS.truck.at), yaw: VIEWS.truck.yaw, pitch: VIEWS.truck.pitch, far: 24, fov: 32, ghost: 0, sun: VIEWS.truck.sun, lamp: new Vector4(5, 2.4, 2, 0) };
  const goal = { yaw: eye.yaw, pitch: eye.pitch, far: VIEWS.truck.far };
  const middle = new Vector3();
  const spot: [number, number, number] = [0, 0, 0];
  let aspect = 1.6;

  const aimSun = () => {
    const v = VIEWS[name];
    eye.sun = v.sun;
    middle.set(v.at[0] - (name === "truck" ? 1.4 : 0), v.at[1], 0);
    studio.aim(middle, v.sun, 44);
    (shop.shared.sharpStep!.value as { set(x: number, y: number): void }).set(1.4 / map, (2.8 * v.sun) / map);
  };
  aimSun();

  const facing = (v: View) => (aspect < 1.2 ? (v.tall ?? v.yaw) : v.yaw);
  // A narrow screen needs a longer look to take in the same machine, and the verge ends where the trees begin.
  const reach = (a: number) => {
    const far = eye.far * clamp((name === "truck" || name === "load" ? 1.55 : 1.25) / a, 1, VIEWS[name].back);
    const side = Math.sin(eye.yaw * RAD) * Math.cos(eye.pitch * RAD);
    const room = side > 0 ? CLEARING - 2.6 - LANE : CLEARING - 2.6 + LANE;
    return Math.abs(side) > 1e-3 ? Math.min(far, room / Math.abs(side)) : far;
  };
  let start: ReturnType<typeof settle> | undefined;
  const place = (dt: number) => {
    const v = VIEWS[name];
    const k = dt < 0 ? 1 : 1 - Math.exp(-dt * 3.4);
    const turn = dt < 0 ? 1 : 1 - Math.exp(-dt * 9);
    eye.at.lerp(middle.set(...v.at), k);
    eye.yaw = mix(eye.yaw, goal.yaw, turn);
    eye.pitch = mix(eye.pitch, goal.pitch, turn);
    eye.far = mix(eye.far, goal.far, k);
    eye.fov = mix(eye.fov, v.fov, k);
    eye.ghost = mix(eye.ghost, bare ? 1 : v.ghost, k);
    if (Math.abs(eye.ghost - (bare ? 1 : v.ghost)) < 0.01) eye.ghost = bare ? 1 : v.ghost;
    const lamp = v.lamp ?? (bare ? [5, 2.9, 2.4, 1.1] : [eye.lamp.x, eye.lamp.y, eye.lamp.z, 0]);
    eye.lamp.lerp(new Vector4(...(lamp as [number, number, number, number])), k);
    // A low hill carries the truck up with it.
    const slope = read("grade");
    const far = reach(aspect) * (start?.k ?? 1);
    const [cy, cp] = [eye.yaw * RAD, eye.pitch * RAD];
    const side = Math.sin(cy) * Math.cos(cp);
    camera.position.set(eye.at.x + far * Math.cos(cy) * Math.cos(cp), eye.at.y + slope * eye.at.x + far * Math.sin(cp), eye.at.z + far * side);
    const floor = slope * camera.position.x + 0.35;
    camera.position.y = Math.max(camera.position.y + slope * (camera.position.x - eye.at.x) * 0.6, floor);
    camera.fov = narrow(eye.fov, start?.z ?? 1);
    camera.near = v.near * 0.1;
    camera.updateProjectionMatrix();
    camera.lookAt(eye.at.x, eye.at.y + slope * eye.at.x, eye.at.z);
    camera.updateMatrixWorld();
  };
  const land = (dt: number) => {
    shutter = Math.min(dt, 1 / 60) * rate * 0.5;
    const at = read("at");
    const slope = read("grade");
    const speed = read("speed");
    road.follow(rig.way(BEHIND, AHEAD, GAP), at, slope, speed * shutter, clamp(speed / 26, 0, 1.2), time);
    studio.uniforms.slope!.value = slope;
    // The stems in the chrome repeat after 64 of them.
    shop.shared.past!.value = at % (64 * 3.7);
    for (let i = 0; i < pines.length; i++) {
      const p = pines[i]!;
      const s = ((((p.s - at) % ring) + ring) % ring) - BEHIND + 10;
      road.spot(s, p.q, spot);
      forest.put(i, ROW.place, spot[0], spot[1] - 0.06, spot[2], p.h);
    }
    forest.state.needsUpdate = true;
  };
  const blow = (dt: number) => {
    const { sway, limbs } = air.step(dt);
    forest.swayCells.set(sway);
    for (let i = 0; i < 64; i++) {
      const long = limbs[i * 4 + 3]!;
      for (let k = 0; k < 3; k++) forest.twigCells[i * 4 + k] = limbs[i * 4 + k]! / long;
    }
    forest.sway.needsUpdate = forest.twig.needsUpdate = true;
  };
  const picture = () => {
    (shop.shared.lampAt!.value as Vector4).copy(eye.lamp);
    lorry.fade(eye.ghost);
    lorry.pose(read, read("grade"), shutter);
    scene.updateMatrixWorld(true);
    studio.cast(shop.casters, forest.casters);
    studio.render(scene, camera);
  };

  /* Fewer pixels, never fewer parts, on a machine that cannot keep up; never fewer than 0.6 to a pixel of the page. */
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

  const steady = (n: string) => weight[n] ? mean[n]! / weight[n]! : read(n);
  let said = 0;
  const frame = (dt: number) => {
    keepUp(dt);
    const v = VIEWS[name];
    // Time winds down on the way in, so the parts can be seen turning.
    rate = Math.exp(mix(Math.log(rate), Math.log(v.rate), 1 - Math.exp(-dt * 2.6)));
    if (Math.abs(grade - want.grade) > 1e-5) {
      grade += clamp(want.grade - grade, -0.02 * (dt + (ahead ? 0.6 : 0)), 0.02 * (dt + (ahead ? 0.6 : 0)));
      rig.set(want.logs, want.speed, grade);
    }
    owed += dt * rate;
    if (ahead > 0) {
      const jump = Math.min(ahead, 0.6);
      ahead -= jump;
      owed += jump;
    }
    const steps = Math.floor(owed / DT);
    if (steps) {
      step(steps * DT);
      owed -= steps * DT;
    }
    time += dt * rate;
    blow(dt * rate);
    land(dt);
    start?.step(dt);
    place(dt);
    picture();
    if ((said += dt) > 0.12) {
      said = 0;
      tell(steady, rate);
    }
  };
  const still = () => {
    land(0);
    place(-1);
    picture();
    tell(steady, 1);
  };

  /* Drag to walk round it. */
  const hand = { used: false, down: false, drag: false, x: 0, y: 0 };
  canvas.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" && e.button) return;
    Object.assign(hand, { down: true, drag: false, x: e.clientX, y: e.clientY });
  });
  const swing = (yaw: number, pitch: number) => {
    hand.used = true;
    goal.yaw = goal.yaw + yaw;
    goal.pitch = clamp(goal.pitch + pitch, 2, 62);
    if (!ticker.running) {
      place(-1);
      picture();
    }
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

  land(0);
  place(-1);
  blow(0);
  lorry.fade(1);
  await studio.warm(scene, camera, shop.casters, forest.casters);
  lorry.fade(0);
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
      // canvas is shown.
      if (start) still();
    },
    small ? 1.75 : 1.5,
    true,
  );
  start = settle(canvas.parentElement!, aspect, reach);
  still();
  root.dataset.live = "";
  const ticker = loop(canvas, frame, !reduced);

  return {
    ask(a) {
      want = { ...a };
      lorry.pile(a.logs);
      rig.set(want.logs, want.speed, grade);
      if (reduced) {
        grade = want.grade;
        rig.set(want.logs, want.speed, grade);
        settleIn(40);
        still();
      } else if (VIEWS[name].rate < 1) ahead = 30;
    },
    look(at) {
      name = at;
      const v = VIEWS[at];
      Object.assign(goal, { yaw: facing(v), pitch: v.pitch, far: v.far });
      // Take the short way round.
      eye.yaw = goal.yaw + ((((eye.yaw - goal.yaw + 180) % 360) + 360) % 360) - 180;
      aimSun();
      if (reduced) still();
    },
    open(on) {
      bare = on;
      if (reduced) still();
    },
    again() {
      const old = rig;
      rig = make({ ...want, speed: 0, grade });
      rig.set(want.logs, want.speed, grade);
      old.free();
      step(DT);
      ahead = 0;
      if (reduced) {
        settleIn(40);
        still();
      }
    },
  };
}
