/**
 * A real acre at dawn. The 56 pines on Forest Service plot 55 in Sabine County are grown by the engine in a worker, and
 * every tree drawn here is a copy of one of them: its height, its trunk, the year it dies and the year a crew takes it
 * are the engine's. Where it stands is drawn, since the Forest Service keeps the map to itself. How it sways and how it
 * comes down are solved in Rust from its own height and trunk (nature/wind.ts).
 */
import { DataTexture, DataUtils, HalfFloatType, LinearFilter, PerspectiveCamera, RGBAFormat, Scene, Vector2, Vector3, Vector4 } from "three";
import { latest, onWork, run, work } from "../engine/client";
import type { Growth } from "../engine/jobs";
import { AGE, ask, END, now as yearOf, read, START, tally, THIN, type Choice, type Role } from "../model/acre";
import { Forest, ROW } from "../nature/forest";
import { lay, rise as ground, strawReady } from "../nature/ground";
import { Studio } from "../nature/light";
import { wind, type Wind } from "../nature/wind";
import { $, breathe, clamp, fit, fmt, lens, loop, mix, pace, pixels, range, reduced, rng, seg, settle as fromStill, smooth, soon, spent } from "./lib";
import { patch } from "./patch";
import { rendererFor } from "./renderer";

const FT = 0.3048;
const HALF = 44;
const NEAR = 21;
const FAR = -67;
const POOL = 1300;
const EDGE = 340;
const ALL = POOL + EDGE;
/** Where the reader stands. */
const STAND = new Vector3(0, 2.15, 30.5);
/** Half past eight on an October morning. */
const DAY = {
  sun: new Vector3(0.3, 0.8, -1),
  sunlight: new Vector3(17, 12.6, 8),
  skylight: new Vector3(0.42, 0.52, 0.58),
  earthlight: new Vector3(0.26, 0.19, 0.115),
  mist: 0.007,
  mistHigh: 12,
  hilly: 1,
  exposure: 1,
};

/* ---------- The stand ---------- */
interface Tree {
  x: number;
  z: number;
  /** Which of the plot's trees this one copies, and its place among the copies: the first to go has the highest. */
  row: number;
  share: number;
  /** When in the year a crew reaches it, from the front of the stand to the back. */
  turn: number;
  seed: number;
}
/** Planted rows with a clear lane down the middle, where the light comes through. Where they stand depends only on how
 *  many trees an acre the plot opens with, so the scene can be built while the engine works; `copies` then gives each
 *  spot the tree it copies, from the engine's answer. */
function plant(opening: number) {
  const u = rng(11);
  const row = 3.7;
  const step = 4046.856 / opening / row;
  const spots: Omit<Tree, "row" | "share">[] = [];
  for (let x = -HALF + row / 2; x < HALF; x += row)
    for (let z = FAR + step / 2; z < NEAR; z += step)
      spots.push({
        x: x + (u() - 0.5) * row * 0.22,
        z: z + (u() - 0.5) * step * 0.5,
        turn: clamp(((NEAR - z) / (NEAR - FAR)) * 0.75 + u() * 0.25, 0, 1),
        seed: u(),
      });
  const used = spots.slice(0, POOL);
  const copies = (g: Growth): Tree[] => {
    // Each measured tree stands for a number of trees an acre, and gets that share of the spots.
    const rows: { row: number; share: number }[] = [];
    let owed = 0;
    for (let r = 0; r < g.count; r++) {
      const want = (g.each[r * 4 + 2]! / g.years[0]!.trees) * used.length + owed;
      const n = Math.round(want);
      owed = want - n;
      for (let k = 0; k < n; k++) rows.push({ row: r, share: (k + 0.5) / n });
    }
    for (let i = rows.length - 1; i > 0; i--) {
      const j = Math.floor(u() * (i + 1));
      [rows[i], rows[j]] = [rows[j]!, rows[i]!];
    }
    return used.map((t, i) => ({ ...t, ...(rows[i] ?? rows[0]!) }));
  };
  return { used, copies };
}
/** One of the plot's trees at one January, from the engine's answer. */
const cellOf = (g: Growth, year: number, row: number, k: number) => g.each[(clamp(year, 0, g.years.length - 1) * g.count + row) * 4 + k]!;

interface Stand extends Choice {
  /** Years, with the fraction: 2026.5 is midsummer. */
  clock: number;
  still: boolean;
}

/** The share of a pine's height that carries live branches. It shrinks as the stand closes up. */
const crownAt = (clock: number) => clamp(0.66 - (clock - START) * 0.011, 0.36, 0.66);
/** Crown radius of a pine grown in a stand, in metres. The sway model uses the same rule. */
const spread = (h: number, dbh: number) => Math.min(0.35 + 8 * dbh, 0.24 * h);

/** The wind near the ground over the stand, for the grass. */
function breezeOver(across: number, deep: number) {
  const step = 9;
  const [x, z] = [-((across - 1) * step) / 2, 36 - (deep - 1) * step];
  const cells = new Uint16Array(across * deep * 4);
  const map = new DataTexture(cells, across, deep, RGBAFormat, HalfFloatType);
  map.minFilter = map.magFilter = LinearFilter;
  map.needsUpdate = true;
  return {
    uniforms: { gusts: { value: map }, gustBox: { value: new Vector4(x - step / 2, z - step / 2, across * step, deep * step) } },
    read(w: Wind) {
      const gusts = w.air(x, z, step, across, deep);
      for (let i = 0; i < across * deep; i++) {
        cells[i * 4] = DataUtils.toHalfFloat(gusts[i * 2]!);
        cells[i * 4 + 1] = DataUtils.toHalfFloat(gusts[i * 2 + 1]!);
      }
      map.needsUpdate = true;
    },
  };
}

async function drawStand(root: HTMLElement, s: Stand, answer: Promise<{ value: Growth }>) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const small = innerWidth < 1000;
  const renderer = await rendererFor(canvas, false, false, soon);
  if (!renderer) {
    canvas.hidden = true;
    return;
  }
  renderer.autoClear = false;
  const scene = new Scene();
  const camera = new PerspectiveCamera(42, 1, 0.3, 320);
  const studio = new Studio(renderer, DAY, small ? { shade: 2048, steps: 18, share: 0.4 } : { shade: 4096, steps: 32, share: 0.5 });
  scene.add(studio.sky());
  studio.aim(new Vector3(0, 9, -14), 52, 95);

  // The build grew the same acre with the same engine, and says how many trees an acre it opens with.
  const planted = plant(Number(root.dataset.opening));
  /* A belt of uncut pines behind and beside the stand. It stays when the stand is cut. */
  const edge = rng(41);
  const belt = Array.from({ length: EDGE }, (_, i) => {
    const back = i < EDGE * 0.62;
    const x = back ? -78 + 156 * edge() : (edge() < 0.5 ? -1 : 1) * (HALF + 3 + 20 * edge());
    const z = back ? FAR - 4 - 26 * edge() : NEAR - 6 - 80 * edge();
    // Young pines fill in along the edge, where there is light for them.
    const young = i % 5 > 1;
    return { x, z: young && back ? FAR - 3 - 18 * edge() : z, h: young ? 2.5 + 5.5 * edge() : 19 + 7 * edge(), seed: edge() };
  });
  const spots = [...planted.used, ...Array.from({ length: POOL - planted.used.length }, () => ({ x: 0, z: 0 })), ...belt];
  const away = (i: number) => Math.hypot(spots[i]!.x - STAND.x, spots[i]!.z - STAND.z);
  const ids = Array.from({ length: ALL }, (_, i) => i)
    .filter((i) => i < planted.used.length || i >= POOL)
    .sort((a, b) => away(a) - away(b));
  const [close, middle] = small ? [15, 30] : [18, 44];
  const young = (i: number) => i >= POOL && belt[i - POOL]!.h < 10;
  const pick = (from: number, to: number) => ids.filter((i) => !young(i) && away(i) >= from && away(i) < to);
  await breathe();
  const forest = await pace(
    Forest.grow(
      renderer,
      studio,
      scene,
      ALL,
      [
        { shapes: 4, grade: 2, sides: small ? 14 : 22, rings: small ? 24 : 40, trees: pick(0, close!) },
        { shapes: 5, grade: 1, sides: 10, rings: 14, trees: pick(close!, middle!) },
        { shapes: 6, grade: 0, sides: 6, rings: 7, trees: pick(middle!, Infinity) },
        { shapes: small ? 3 : 5, grade: 0, sides: 5, rings: 6, trees: ids.filter(young), young: true },
      ],
      { needles: small ? 256 : 512, bark: small ? 512 : 1024 },
    ),
    12,
    soon,
  );
  await breathe();
  const breeze = breezeOver(12, 13);
  const u = rng(31);
  // Grass comes up in patches, where a gap overhead lets light down.
  const patches = Array.from({ length: 46 }, () => ({ x: (u() - 0.5) * 70, z: 30 - 62 * u() ** 1.4, wide: 0.6 + 2.6 * u() ** 2 }));
  const tufts = Array.from({ length: small ? 1700 : 4600 }, (): [number, number, number] => {
    const p = patches[Math.floor(u() * patches.length)]!;
    const [a, r] = [u() * Math.PI * 2, p.wide * u() ** 0.8];
    return [p.x + Math.cos(a) * r, Math.min(29.4, p.z + Math.sin(a) * r), (0.3 + 0.55 * u() ** 2) * (1.15 - 0.6 * (r / p.wide))];
  });
  await pace(strawReady(), 12, soon);
  const floor = lay(renderer, studio, scene, small ? 512 : 1024, tufts, breeze.uniforms);
  await breathe();

  belt.forEach((t, k) => {
    const i = POOL + k;
    const dbh = t.h / 74;
    forest.put(i, ROW.place, t.x, ground(t.x, t.z), t.z, t.h);
    forest.put(i, ROW.size, dbh, t.h < 10 ? 0.92 : 0.5, spread(t.h, dbh) * (t.h < 10 ? 1.7 : 1.2), t.seed);
    forest.put(i, ROW.state, 0, 0, 1, 0);
  });

  /** When each drawn tree dies or is cut, when it comes down, and whether a crew took it. */
  let ends: { at: number; fall: number; cut: boolean }[] = [];
  let first: Growth;
  let g: Growth;
  let trees: Tree[] = [];
  /** Reads a new answer from the engine: which copies die, which are cut, and when. */
  const take = (next: Growth) => {
    g = next;
    const thinned = g.years.slice(0, -1).findIndex((y) => y.cut.some((v) => v > 0));
    ends = trees.map((t) => {
      const floor = t.share * cellOf(g, 0, t.row, 2);
      const last = END + 0.1 + t.turn * 0.6;
      for (let y = 0; y < g.years.length - 1; y++) {
        const cut = cellOf(g, y, t.row, 3);
        if (cut && floor > cellOf(g, y, t.row, 2) - cut) {
          const at = START + y + 0.2 + t.turn * 0.45;
          return { at, fall: at, cut: true };
        }
        if (floor > cellOf(g, y + 1, t.row, 2)) {
          const at = START + y + 0.1 + t.seed * 0.7;
          // A dead pine stands bare for a few years, unless a crew comes through first.
          const crew = START + thinned + 0.2 + t.turn * 0.45;
          return { at, fall: Math.min(at + 2.2 + 3 * t.turn, thinned >= 0 && crew > at ? crew : Infinity, last), cut: false };
        }
      }
      return { at: last, fall: last, cut: true };
    });
  };

  let air: Wind | undefined;
  /** Seconds since each tree started to fall, or -1 while it stands. */
  const falling = new Float32Array(POOL).fill(-1);
  /** Falls worked out so far, one for each metre of height and each inch and a half of trunk. */
  const falls = new Map<string, Float32Array>();
  const fallOf = (h: number, dbh: number, crown: number) => {
    const key = `${Math.round(h)} ${Math.round(dbh * 25)}`;
    let path = falls.get(key);
    if (!path) falls.set(key, (path = air!.fell(h, dbh, crown, spread(h, dbh))));
    return path;
  };
  /** Seconds a tree lies where it fell, and takes to be cleared away. */
  const [LIE, CLEAR] = [0.9, 1.1];
  const sizes = new Float32Array(ALL * 2);
  belt.forEach((t, k) => sizes.set([t.h, t.h / 74], (POOL + k) * 2));
  let moving = 0;
  let stale = true;
  /** How much of the sun gets down between the crowns, and what the eye has got used to. */
  let sunny = 0;
  let eye = -1;

  /** Places every tree for one moment of the timeline. `jump` skips to the end of any fall. */
  const pose = (jump = false, dt = 0) => {
    const t = s.clock;
    const y = Math.floor(t) - START;
    const part = t - Math.floor(t);
    const stand = g.years[clamp(y, 0, g.years.length - 1)]!;
    const crown = crownAt(t);
    let leaves = 0;
    moving = 0;
    for (let i = 0; i < trees.length; i++) {
      const tree = trees[i]!;
      const { at, fall, cut } = ends[i]!;
      // A tree stops growing when it dies.
      const alive = Math.min(t, at);
      const [ay, ap] = alive < t ? [Math.floor(alive) - START, alive - Math.floor(alive)] : [y, part];
      const h = mix(cellOf(g, ay, tree.row, 1), cellOf(g, ay + 1, tree.row, 1), ap) * FT;
      const dbh = mix(cellOf(g, ay, tree.row, 0), cellOf(g, ay + 1, tree.row, 0), ap) * 0.0254;
      let lean = 0;
      let gone = 0;
      if (t < fall) falling[i] = -1;
      else if (jump || !air) {
        falling[i] = 99;
        gone = 1;
      } else {
        falling[i] = Math.max(0, falling[i]!) + dt;
        const path = fallOf(h, dbh, crown);
        lean = path[Math.min(path.length - 1, Math.floor(falling[i]! * 60))]!;
        gone = smooth((falling[i]! - path.length / 60 - LIE) / CLEAR);
        if (gone < 1) moving++;
      }
      const down = falling[i]! >= 0;
      if (!down) leaves += Math.PI * spread(h, dbh) ** 2 * crown * h;
      const needles = cut ? 1 : clamp(1 - (t - at) * 0.9, 0, 1);
      forest.put(i, ROW.place, tree.x, ground(tree.x, tree.z), tree.z, h);
      forest.put(i, ROW.size, dbh, crown, spread(h, dbh), tree.seed);
      // Crews lay trees the same way, give or take: away from the reader.
      forest.put(i, ROW.state, lean, -Math.PI / 2 + (tree.seed - 0.5) * 1.1, needles, gone);
      // A stump stays until it has rotted away.
      forest.stumpCells[i * 4] = down ? dbh * 0.56 * (1 - smooth((t - fall - 9) / 8)) : 0;
      forest.stumpCells[i * 4 + 1] = AGE + alive - START;
      sizes[i * 2] = down ? 0 : h;
      sizes[i * 2 + 1] = dbh;
    }
    // Light falls off through a canopy with the depth of leaves it has to cross (Monsi and Saeki, 1953).
    sunny = Math.exp((-0.28 * leaves) / (2 * HALF * (NEAR - FAR)));
    if (jump) eye = sunny;
    if (air) {
      const bends = air.grow(sizes);
      // A number at a time: a view on each tree's eight made 3,280 arrays every frame, a millisecond and more of it.
      const [one, two, cells] = [ROW.bend1 * ALL * 4, ROW.bend2 * ALL * 4, forest.cells];
      for (let i = 0; i < ALL; i++)
        for (let k = 0; k < 4; k++) {
          cells[one + i * 4 + k] = bends[i * 8 + k]!;
          cells[two + i * 4 + k] = bends[i * 8 + 4 + k]!;
        }
    }
    floor.uniforms.green.value = clamp(Math.max(0.16, ((120 - stand.basal) / 120) * 0.75, smooth((t - END) / 0.8)), 0, 1);
    forest.state.needsUpdate = true;
    forest.stumps.needsUpdate = true;
    stale = true;
  };

  /* Labels pinned to a tree each: one's top, another's trunk, and the ground beside a third. */
  const pins = Object.fromEntries(
    ["top", "trunk", "floor"].map((n) => {
      const el = $(root, `[data-pin="${n}"]`);
      return [n, { el, value: $(el, "b"), text: $(el, ".t"), at: new Vector3(), said: "" }];
    }),
  );
  /* Where there is room for each label, as shares of the picture: clear of the headline, the role card and each other. */
  const ROOM: Record<string, [number, number]> = small ? { top: [0.2, 0.42], trunk: [0.56, 0.72], floor: [0.12, 0.83] } : { top: [0.55, 0.2], trunk: [0.79, 0.6], floor: [0.56, 0.72] };
  let chosen: Record<string, number> = {};
  const settle = () => {
    const at = new Vector3();
    // From where the picture is taken: when the figure opens, this runs before the first `render` has put the camera there.
    stance();
    const pick = (n: string, up: (row: number) => number) => {
      const [x, y] = ROOM[n]!;
      let best = 0;
      let least = Infinity;
      trees.forEach((t, i) => {
        // The first copy of one of the bigger trees is the last to go.
        if (t.share > 0.3 || cellOf(first, 0, t.row, 0) < 7.4) return;
        at.set(t.x, ground(t.x, t.z) + up(t.row), t.z).project(camera);
        if (at.z > 1) return;
        const off = (at.x * 0.5 + 0.5 - x) ** 2 * 2 + (0.5 - at.y * 0.5 - y) ** 2;
        if (off < least) [least, best] = [off, i];
      });
      return best;
    };
    chosen = {
      top: pick("top", (row) => cellOf(first, 8, row, 1) * FT * 0.93),
      trunk: pick("trunk", () => 1.5),
      floor: pick("floor", () => 0.1),
    };
  };
  const spotted = new Vector3();
  const pinned = () => {
    const y = yearOf(g, s.clock);
    const at = clamp(Math.floor(s.clock) - START, 0, g.years.length - 1);
    const say = (n: string, up: (row: number) => number, text: string, value: (row: number) => string, on = true) => {
      const p = pins[n]!;
      const i = chosen[n]!;
      const t = trees[i]!;
      const shown = value(t.row);
      p.at.set(t.x, ground(t.x, t.z) + up(t.row), t.z);
      if (p.said !== text + shown) {
        p.said = text + shown;
        p.text.textContent = text;
        p.value.textContent = shown;
      }
      p.el.classList.toggle("off", !(on && (n === "floor" || ends[i]!.at > s.clock)));
    };
    say("top", (row) => cellOf(g, at, row, 1) * FT * 0.93, "This pine", (row) => `${cellOf(g, at, row, 1).toFixed(0)} ft`);
    say("trunk", () => 1.5, "This trunk", (row) => `${cellOf(g, at, row, 0).toFixed(1)} in`);
    say("floor", () => 0.1, y.over ? "Harvested" : "Trees an acre", () => (y.over ? String(END) : fmt(y.trees)));
  };
  // The canvas's size comes from `fit`: reading it here, after the slider has moved, would lay the page out each frame.
  const place = () => {
    const [w, tall] = [vw, vh];
    for (const p of Object.values(pins)) {
      spotted.copy(p.at).project(camera);
      const x = (spotted.x * 0.5 + 0.5) * w;
      // A label follows its treetop up as far as the menu.
      const y = Math.max(136, (0.5 - spotted.y * 0.5) * tall);
      p.el.style.transform = `translate(${(x - 11).toFixed(1)}px, ${(y - 54).toFixed(1)}px)`;
    }
  };

  let width = 1;
  /** The canvas's size in CSS pixels, and where its camera starts: the lens its still was taken with. */
  let [vw, vh] = [1, 1];
  let start: ReturnType<typeof fromStill> | undefined;
  let aim = 0;
  let nod = 0;
  let time = 0;
  let count = 0;
  const pointer = new Vector2();
  /* Shadows cost as much as the picture, and a swaying shadow at 30 a second looks the same as one at 60. */
  let castEvery = small ? 3 : 2;
  /** Where the camera stands and looks, drifting and following the pointer. */
  const stance = () => {
    const wide = width >= 1000;
    const drift = s.still ? 0 : time;
    const x = 0.9 * Math.sin(drift * 0.07) + aim * 1.5;
    camera.position.set(x, STAND.y + 0.14 * Math.sin(drift * 0.11) + nod * 0.4, STAND.z);
    camera.lookAt(x * 0.35 + 1.5, wide ? 7.4 : 8.4, -20);
    camera.updateMatrixWorld();
  };
  const render = () => {
    stance();
    // A camera stops down as a stand opens up, and the sun burns the mist off.
    const open = 1 - Math.exp(-9 * eye);
    studio.expose(mix(1.5, 0.36, open), mix(DAY.mist, DAY.mist * 0.28, open));
    if (stale || count++ % castEvery === 0) studio.cast(forest.casters);
    stale = false;
    studio.render(scene, camera);
    place();
  };
  const size = () => {
    // Size and pixel ratio in one step: setting the ratio first made a buffer at the old size, thrown away at once.
    renderer.setDrawingBufferSize(canvas.clientWidth, canvas.clientHeight, full * share);
    studio.resize(canvas.width, canvas.height);
  };
  /** On a wide screen the copy takes the left, so the lane between the rows runs right of the middle. Until the canvas
   *  has faded in over the still, the lens shows what the still shows; `own` is the camera's own lens. */
  const look = (own = false) => {
    const wide = width >= 1000;
    lens(camera, vw, vh, wide ? 40 : 50, wide ? -0.17 : 0, wide ? 0.05 : 0, own ? 1 : start?.k, own ? 1 : start?.z);
  };
  /* A phone or an old laptop that cannot keep up gets fewer pixels, never fewer trees. */
  let full = 1;
  let share = 1;
  // Once it is down to half the pixels, or fewer pixels did not help, the shadows are cast less often instead.
  const keepUp = pixels((less) => {
    if (less === share) castEvery = Math.min(6, castEvery + 1);
    else {
      share = less;
      size();
    }
  });
  const blow = (dt: number) => {
    if (!air) return;
    const { sway, limbs } = air.step(dt);
    forest.swayCells.set(sway);
    for (let i = 0; i < 64; i++) {
      const long = limbs[i * 4 + 3]!;
      for (let k = 0; k < 3; k++) forest.twigCells[i * 4 + k] = limbs[i * 4 + k]! / long;
    }
    breeze.read(air);
    forest.sway.needsUpdate = forest.twig.needsUpdate = true;
  };
  const frame = (dt: number) => {
    keepUp(dt);
    if (!s.still) {
      time += dt;
      blow(dt);
      // Trees already on their way down finish falling, whatever the years are doing.
      if (moving) pose(false, dt);
    }
    eye += (sunny - eye) * Math.min(1, dt * 1.6);
    aim += (pointer.x - aim) * Math.min(1, dt * 2);
    nod += (pointer.y - nod) * Math.min(1, dt * 2);
    const easing = start && (start.k !== 1 || start.z !== 1);
    start?.step(dt);
    if (easing) look();
    render();
  };
  if (matchMedia("(hover: hover)").matches && !reduced)
    root.addEventListener("pointermove", (event) => pointer.set(event.clientX / innerWidth - 0.5, 0.5 - event.clientY / innerHeight), { passive: true });

  await studio.warm(scene, camera, forest.casters);
  // Only now does the scene wait for the engine, which has been working all this while in its worker.
  first = (await answer).value;
  trees = planted.copies(first);
  take(first);
  pose(true);
  fit(
    canvas,
    (w, h, r) => {
      width = innerWidth;
      full = r;
      size();
      // A box of another shape than the one the camera started in drops the still's lens.
      if (!start) start = fromStill(canvas.parentElement!, w / h, (a) => a, 0.9);
      else if (w / h !== vw / vh) start.drop();
      [vw, vh] = [w, h];
      // The labels go where they would with the camera's own lens.
      look(true);
      settle();
      look();
      pinned();
      render();
    },
    small ? 1.6 : 1.5,
    true,
  );
  root.dataset.live = "";
  // The trees stand still until the wind has loaded.
  wind(
    spots.map((t) => [t.x, t.z]),
    0.45,
    { speed: 3.4, toward: 0.5, top: 17, seed: 7 },
  ).then(
    async (w) => {
      // Every size the trees take over the years, so that the pines they are read from are solved now, a few between
      // frames, rather than each time a tree grows past a row of them while the years play.
      const years = new Float32Array(g.years.length * g.count * 2);
      for (let y = 0; y < g.years.length; y++) {
        for (let r = 0; r < g.count; r++) years.set([cellOf(g, y, r, 1) * FT, cellOf(g, y, r, 0) * 0.0254], (y * g.count + r) * 2);
      }
      await w.ready(sizes);
      await w.ready(years);
      air = w;
      pose(true);
      // The wind picks up from calm.
      blow(0);
      if (s.still) render();
      root.dataset.wind = "";
    },
    (error) => console.warn("The wind did not load", error),
  );
  return { pose, pinned, frame, take, busy: () => moving > 0 };
}

export default async function (root: HTMLElement) {
  const s: Stand = { clock: START, thin: true, leave: 80, still: reduced };
  let playing = !reduced;
  const first = run(ask(s));
  // The scene waits on the answer only once it is built. Until then a download cut off, as when the reader leaves,
  // would be reported as an error nothing caught; a failed answer still fails the figure when the scene comes to it.
  first.catch(() => {});
  const stand = await drawStand(root, s, first);
  let g = (await first).value;
  if (!stand) root.dataset.flat = "";

  /* ---------- The console ---------- */
  const out = $(root, "[data-tally]");
  const label = (v: number) => {
    s.clock = v;
    const y = yearOf(g, v);
    return `${y.year}${y.event ? `, ${y.event}` : ""}`;
  };
  /* What the acre looks like to the person reading it. */
  const readout = $(root, "[data-read]");
  let role: Role = "owner";
  let shown = "";
  const tell = (force = false) => {
    const y = yearOf(g, s.clock);
    const key = `${y.year}${y.event}${y.trees}`;
    if (key === shown && !force) return;
    shown = key;
    patch(
      readout,
      read(role, y, g)
        .map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`)
        .join(""),
    );
    patch(out, tally(y, g));
    root.dataset.year = String(y.year);
    stand?.pinned();
  };
  seg(root, "role", (v) => {
    role = v as Role;
    tell(true);
  });
  const speed = $(root, "[data-speed]");
  onWork(() => (speed.textContent = `${fmt(work.treeYears)} tree-years grown in ${spent(work.ms)}`));

  const ticker = loop(root, (dt) => {
    if (playing) {
      const whole = Math.floor(s.clock);
      const busy = (s.thin && whole === THIN) || whole >= END;
      s.clock += dt * (busy ? 0.3 : 1.15);
      // The last trees get time to come down before the years start over.
      if (s.clock >= END + 1.3) s.clock = stand?.busy() ? END + 1.3 : START;
      clock.set(s.clock);
      stand?.pose();
      tell();
    }
    stand?.frame(dt);
  });
  const pause = $<HTMLButtonElement>(root, "[data-pause]");
  const hold = (paused: boolean) => {
    playing = !paused;
    if (!stand) ticker.running = playing;
    pause.setAttribute("aria-pressed", String(paused));
    pause.setAttribute("aria-label", paused ? "Play" : "Pause");
  };
  const move = (v: number) => {
    s.clock = v;
    hold(true);
    stand?.pose(true);
    tell();
    ticker.poke();
  };
  const clock = range(root, "clock", label, move);
  // The slider moves in whole years for the keyboard, and freely while it plays.
  $<HTMLInputElement>(root, '[data-range="clock"] input').addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    // Late in the year, when that year's cut is done.
    move(clamp(Math.floor(s.clock) + step, START, END) + 0.8);
    clock.set(s.clock);
  });

  /* A new choice goes back through the engine, and the trees it takes or spares change on the spot. */
  const grown = latest(
    (c: Choice) => run(ask(c)),
    ({ value }) => {
      g = value;
      stand?.take(g);
      stand?.pose(true);
      clock.set(s.clock);
      tell(true);
      ticker.poke();
    },
  );
  const leave = $<HTMLInputElement>(root, '[data-range="leave"] input');
  /** Far enough on for the thinning to show. */
  const after = () => {
    if (s.clock < THIN + 0.95 || s.clock > END) {
      s.clock = THIN + 0.95;
      hold(true);
    }
  };
  seg(root, "thin", (v) => {
    s.thin = v === "yes";
    leave.disabled = !s.thin;
    after();
    grown({ thin: s.thin, leave: s.leave });
  });
  range(root, "leave", (v) => `${v} ft²`, (v) => {
    s.leave = v;
    after();
    grown({ thin: s.thin, leave: v });
  });
  pause.addEventListener("click", () => {
    const paused = pause.getAttribute("aria-pressed") !== "true";
    hold(paused);
    // Pause stops the wind as well as the years.
    s.still = paused;
    ticker.running = !paused;
    ticker.poke();
  });
  if (reduced) hold(true);

  tell();
  clock.set(s.clock);
}
