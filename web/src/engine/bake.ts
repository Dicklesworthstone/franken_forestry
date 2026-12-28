/**
 * The engine at build time. Every amount in the copy, every first frame and every share card comes from the same
 * module the page downloads, so the words and the figures cannot drift apart.
 */
import { crc32, deflateSync } from "node:zlib";
import county from "../../wasm/data/roads.json";
import growth from "../../wasm/data/growth.json";
import plots from "../../static/data/held-plots.json";
import * as attempts from "../figures/attempts";
import * as proof from "../figures/proof";
import * as racing from "../figures/race";
import * as roads from "../figures/roads";
import * as rotation from "../figures/rotation";
import * as same from "../figures/same";
import * as scale from "../figures/scale";
import * as stem from "../figures/stem";
import { ask as acre, trees } from "../model/acre";
import { Engine } from "./core";
import { loadRelease } from "./release";
import { attempt, grow, PLAN_YEARS, PLANS, plansOpen, plansYear, roadsOpen, route, watchOpen, watchSee, type Edge, type Job } from "./jobs";

const release = loadRelease();
export const bytes = release.bytes;
const engine = new Engine(new WebAssembly.Instance(release.module, {}));
export const answer = <T>(job: Job<T>): T => job.read(engine.call(job));
/** What the browser downloads, in kilobytes. */
export const kilobytes = Math.round(Bun.gzipSync(bytes).length / 1024);
/** The original fit keys count pairs of visits and growth observations. Plots and trees can recur. */
export const { plots: fitIntervals, trees: growthObservations } = growth.fit;

/* ---------- The acre in the hero ---------- */
export const thinned = answer(acre({ thin: true, leave: 80 }));
export const grown = answer(grow(2020, 30, trees));
export const digest = answer(same.acre).digest;

/* ---------- The same acre, thinned and left alone, to the harvest ---------- */
export const rotations: rotation.Runs = { thinned: answer(rotation.ask("thinned")), left: answer(rotation.ask("left")) };

/* ---------- The plots held back from the fit ---------- */
export const held = (plots as unknown as proof.Plot[]).map((p) => proof.row(p, answer(proof.ask(p))));
/** At least half the intervals are this close, counting each pair of visits once. */
export const within = proof.within(held);
export const heldPlots = proof.plotCount(held);

/* ---------- The race ---------- */
answer(plansOpen(racing.stand.year, racing.stand.age, racing.stand.trees));
for (let year = 0; year < PLAN_YEARS; year++) answer(plansYear(racing.stand.trees.length));
export const race = answer(racing.ask(racing.start));

/** A small picture as a data address: the plan grid, one pixel a plan. */
function png(width: number, height: number, rgb: Uint8Array) {
  const chunk = (type: string, data: Uint8Array) => {
    const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(crc32(body), body.length + 4);
    return out;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2, 0, 0, 0], 8);
  const rows = Buffer.alloc(height * (width * 3 + 1));
  for (let y = 0; y < height; y++) rows.set(rgb.subarray(y * width * 3, (y + 1) * width * 3), y * (width * 3 + 1) + 1);
  const all = Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(rows, { level: 9 })), chunk("IEND", new Uint8Array())]);
  return `data:image/png;base64,${all.toString("base64")}`;
}
export const grid = (() => {
  const place = racing.places(race);
  const pixels = new Uint8Array(PLANS * 3);
  const FADE = [1, 0.42, 0.7, 0.9, 1];
  for (let i = 0; i < PLANS; i++) {
    const [x, y] = racing.cell(i);
    const k = FADE[race.rounds[i]!]!;
    pixels.set(racing.tint(place[i]!).map((c) => Math.round(c * k)), (y * 64 + x) * 3);
  }
  return png(64, 64, pixels);
})();

/* ---------- The other labs, as they open ---------- */
export const bucked = answer(stem.ask(stem.start));

export const sabine = county as unknown as roads.County;
export const mills = roads.mills(sabine);
export const tract = roads.nearest(sabine, roads.start.x, roads.start.y);
answer(roadsOpen(sabine.nodes.length / 2, sabine.edges as unknown as Edge[]));
export const routes = answer(route(tract, roads.start.month + 1, roads.start.wet, mills));

const { past, loads } = scale.tickets(scale.start.light, scale.start.seed);
answer(watchOpen(past));
export const watched: scale.Watched = { loads, light: scale.start.light, ...answer(watchSee(loads)) };

export const refused = attempts.TRIES.map((_, i) => answer(attempt(i)));
export const bareLand = answer(same.bare(same.start));
