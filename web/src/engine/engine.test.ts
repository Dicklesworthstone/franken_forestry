/** The compiled engine, checked against sums worked out here a second way. */
import { expect, test } from "bun:test";
import growth from "../../wasm/data/growth.json";
import { chart, misses, plotCount, score, told } from "../figures/proof";
import { shapes } from "../figures/lib";
import * as roads from "../figures/roads";
import { nearest, type County } from "../figures/roads";
import { ask, start, usual } from "../figures/race";
import { LOADS, tickets } from "../figures/scale";
import { ask as cutUp, specs, start as pine } from "../figures/stem";
import { ask as acre, remeasured, START } from "../model/acre";
import * as bake from "./bake";
import { Refused } from "./core";
import { attempt, land, planOf, PLANS, route, sum, watchOpen, watchSee } from "./jobs";

test("the acre: trees only leave, and a thinning leaves what it was told to", () => {
  const g = bake.thinned;
  for (let i = 1; i < g.years.length; i++) expect(g.years[i]!.trees).toBeLessThanOrEqual(g.years[i - 1]!.trees + 1e-9);
  const cut = g.years.findIndex((y) => sum(y.cut) > 0);
  expect(g.years[cut]!.year).toBe(2026);
  expect(Math.abs(bake.answer(acre({ thin: true, leave: 120 })).years[cut + 1]!.basal - g.years[cut + 1]!.basal)).toBeGreaterThan(15);
  expect(bake.answer(acre({ thin: true, leave: 80 })).digest).toBe(g.digest);
});

test("plot 55 in 2025: the engine agrees with the fit's own arithmetic", () => {
  const scored = growth.score.rows.find((r) => r.shown && r.county === "Sabine")!;
  const ours = bake.grown.years[remeasured.year - START]!.basal;
  expect(Math.abs(ours / scored.model - 1)).toBeLessThan(0.02);
  expect(Math.abs(remeasured.basal / scored.seen - 1)).toBeLessThan(0.02);
});

test("a repeated visit counts as an interval, never another plot", () => {
  const { held } = bake;
  expect(bake.fitIntervals).toBe(173);
  expect(bake.growthObservations).toBe(4798);
  expect(held).toHaveLength(45);
  expect(plotCount(held)).toBe(25);
  expect(plotCount([{ county: "Polk", plot: "1" }, { county: "Sabine", plot: "1" }])).toBe(2);
  expect(new Set(held.map((r) => [r.county, r.plot, r.from, r.years].join("/"))).size).toBe(held.length);
  expect(plotCount([...held, ...growth.plots])).toBe(28);
  const bound = parseFloat(bake.within);
  const inside = held.filter((r) => Math.abs(r.model / r.seen - 1) * 100 <= bound);
  expect(inside.length).toBeGreaterThanOrEqual(Math.ceil(held.length / 2));
  expect(bound - score(held).median).toBeLessThan(0.1);
  expect(told(held, -1)).toContain(bake.within);
  expect(chart(held, 320)).toContain("45 comparisons on 25 plots");
});

test("the field readout preserves small measurements and distinguishes a near miss from a match", () => {
  const { held } = bake;
  const reading = (county: string, plot: string, from: number) =>
    told(held, held.findIndex((r) => r.county === county && r.plot === plot && r.from === from));
  expect(reading("Tyler", "88", 2006)).toContain("0.3% low");
  expect(reading("Sabine", "86", 2015)).toContain("0.3% high");
  expect(reading("Polk", "12", 2019)).toContain("0.4 ft²");
  const equal = { ...held[0]!, seen: 100, model: 100 };
  expect(told([equal], 0)).toContain("an exact match");
  expect(told([{ ...equal, model: 99.99 }], 0)).toContain("less than 0.1% low");
  expect(told([{ ...equal, model: 100.01 }], 0)).toContain("less than 0.1% high");
});

test("every field error lands in its own ten-point bin, including both tails", () => {
  const { held } = bake;
  const svg = misses(held);
  const xs = [...svg.matchAll(/<circle [^>]*cx="([^"]+)"/g)].map((m) => Number(m[1]));
  expect(xs).toHaveLength(held.length);
  expect(svg).toContain("−80%");
  expect(svg).toContain("+80%");
  expect(svg).not.toContain("exact");
  const byBin = new Map<number, number>();
  held.forEach((r, i) => {
    const bin = Math.round(((r.model - r.seen) / r.seen) * 10);
    const x = xs[i]!;
    expect(x).toBeGreaterThan(0);
    expect(x).toBeLessThan(340);
    if (byBin.has(bin)) expect(x).toBe(byBin.get(bin)!);
    byBin.set(bin, x);
  });
  const sorted = [...byBin].sort(([a], [b]) => a - b);
  for (let i = 1; i < sorted.length; i++) expect(sorted[i]![1]).toBeGreaterThan(sorted[i - 1]![1]);
});

test("the held-out plots: the engine agrees with the fit's own arithmetic", () => {
  const scored = growth.score.rows.filter((r) => !r.shown);
  expect(bake.held).toHaveLength(scored.length);
  bake.held.forEach((r, i) => {
    const { county, plot, from, years, seen } = scored[i]!;
    expect([r.county, r.plot, r.from, r.years, r.seen]).toEqual([county, plot, from, years, seen]);
    expect(Math.abs(r.start - scored[i]!.start)).toBeLessThan(0.1);
    // The engine grows the plot's other trees too, and the fit holds them still.
    expect(Math.abs(r.model / scored[i]!.model - 1)).toBeLessThan(0.05);
  });
  expect(Math.abs(score(bake.held).median - growth.score.median_pct)).toBeLessThan(1.5);
});

test("the race: every plan priced, three quarters cut each round, eight retested", () => {
  const r = bake.race;
  const out = [1, 2, 3, 4].map((k) => r.rounds.filter((v) => v === k).length);
  expect(out).toEqual([3072, 512, 504, 8]);
  expect(r.gains).toHaveLength(PLANS);
  expect(r.gains[r.usual]).toBe(0);
  expect(planOf(r.usual)).toMatchObject({ harvest: 14 + (r.usual % 16) });
  expect(r.sales.at(-1)!.at).toBe(planOf(r.finalists[0]!).harvest);
  expect(bake.answer(ask(start)).id).toBe(r.id);
  expect(usual).toHaveLength(3);
});

test("bare land matches the exact sum over endless rotations", () => {
  // (1.05^28 × −300 + 2150) ÷ (1.05^28 − 1), in whole numbers until the last step.
  const [g, d] = [105n ** 28n, 100n ** 28n];
  const top = -30_000n * g + 215_000n * d;
  const cents = Number((top * 1000n) / (g - d)) / 1000;
  const engine = bake.answer(land(28, 500, [[0, -30_000], [28, 215_000]]));
  expect(Math.abs(engine.cents - cents)).toBeLessThanOrEqual(0.51);
  expect(engine.bits[0]).toBeGreaterThan(60);
});

// Each solve is independent. Report the knot position and give each case its own test deadline.
for (let flaw = 0; flaw <= 60; flaw += 3) {
  test(`stem with a knot at ${flaw} ft covers the trunk, adds up and matches or beats greedy cutting`, () => {
    const s = { ...pine, flaw };
    const b = bake.answer(cutUp(s));
    const clear = specs(s);
    for (const way of [b.best, b.greedy]) {
      expect(Math.round(way.logs.reduce((a, l) => a + l.cents, 0))).toBe(Math.round(way.dollars * 100));
      expect(way.logs[0]!.from).toBe(0);
      way.logs.slice(1).forEach((l, i) => expect(l.from).toBe(way.logs[i]!.to));
      if (flaw) for (const l of way.logs) if (l.spec >= 0 && clear[l.spec]!.clear) expect(l.from >= flaw || l.to <= flaw).toBe(true);
    }
    expect(b.best.dollars).toBeGreaterThanOrEqual(b.greedy.dollars);
  });
}

/** Shortest distances by Dijkstra's method, over the same roads. */
function shortest(c: County, from: number, open: (kind: number, edge: number) => boolean) {
  const near: [number, number][][] = Array.from({ length: c.nodes.length / 2 }, () => []);
  c.edges.forEach(([a, b, mm, kind], i) => {
    if (!open(kind, i)) return;
    near[a]!.push([b, mm]);
    near[b]!.push([a, mm]);
  });
  const best = new Array<number>(near.length).fill(Infinity);
  const done = new Set<number>();
  best[from] = 0;
  for (;;) {
    let at = -1;
    for (let i = 0; i < best.length; i++) if (!done.has(i) && best[i]! < Infinity && (at < 0 || best[i]! < best[at]!)) at = i;
    if (at < 0) return best;
    done.add(at);
    for (const [to, mm] of near[at]!) best[to] = Math.min(best[to]!, best[at]! + mm);
  }
}
test("routes are the shortest, wet months and shut roads included", () => {
  const c = bake.sabine;
  // Junctions 115 (the far south-west) and 2387 (the longest haul in the county, 34.5 miles) were refused by the engine
  // shipped until 2026-12-29, whose search ran out of room for its paths: 246 of the 2,389 junctions were.
  const tracts = [...([[11_900, 25_300], [30_000, 12_000], [22_000, 47_000]] as const).map(([x, y]) => nearest(c, x, y)), 115, 2387];
  for (const tract of tracts) {
    const [first] = bake.answer(route(tract, 2, true, bake.mills));
    const shut = first!.roads.slice(0, 1);
    for (const closed of [[], shut]) {
      const got = bake.answer(route(tract, 2, true, bake.mills, closed));
      const wet = shortest(c, tract, (kind, i) => kind < 3 && !closed.includes(i));
      const dry = shortest(c, tract, (_, i) => !closed.includes(i));
      got.forEach((r, m) => {
        for (const [month, want] of [[1, wet], [6, dry]] as const) {
          const mm = want[bake.mills[m]!]!;
          if (mm === Infinity) expect(r.metres[month]).toBe(-1);
          else expect(Math.abs(r.metres[month]! - mm / 1000)).toBeLessThan(1);
        }
      });
    }
  }
  // Twenty searches of the whole road network take longer than the usual 5 s on a busy machine.
}, 120_000);

test("a tap on a mill puts the tract on the nearest junction that is not a mill", () => {
  const c = bake.sabine;
  for (const mill of bake.mills) {
    const [x, y] = [c.nodes[mill * 2]!, c.nodes[mill * 2 + 1]!];
    expect(nearest(c, x, y)).toBe(mill);
    const tract = nearest(c, x, y, bake.mills);
    expect(bake.mills).not.toContain(tract);
    // The engine has no haul to price from a mill to itself, and answers from the junction next to it.
    expect(() => bake.answer(route(mill, 1, false, bake.mills))).toThrow(Refused);
    expect(bake.answer(route(tract, 1, false, bake.mills))).toHaveLength(3);
  }
}, 60_000);

// The page keeps the room of the tallest of these shapes; an answer of another shape could take another line.
test("the roads answer's shapes cover what real routes give, for every mill and month", () => {
  const kept = shapes(roads.answers());
  for (const [x, y] of [[11_900, 25_300], [30_000, 12_000], [22_000, 47_000], [roads.start.x, roads.start.y]] as const) {
    const tract = nearest(bake.sabine, x, y);
    const [first] = bake.answer(route(tract, 2, true, bake.mills));
    for (const closed of [[], first!.roads.slice(0, 1)])
      for (const wet of [true, false]) {
        const got = bake.answer(route(tract, 2, wet, bake.mills, closed));
        for (let month = 0; month < 12; month++)
          for (let pick = 0; pick < 3; pick++) {
            const said = roads.said(got, month, pick);
            expect(kept).toContain(said.replace(roads.MILLS[pick]!, roads.MILL).replace(roads.LONG[month]!, roads.MONTH).replace(/\d/g, "4"));
          }
      }
  }
}, 120_000);

test("the scale watch: the alarm is the first load past 20 to 1, and honest scales rarely trip it", () => {
  const { evidence, alarm } = bake.watched;
  expect(Array.from(evidence).findIndex((v) => v >= Math.log(20)) + 1).toBe(alarm);
  let tripped = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const t = tickets(0, seed);
    bake.answer(watchOpen(t.past));
    if (bake.answer(watchSee(t.loads)).alarm) tripped++;
  }
  expect(LOADS).toBe(160);
  expect(tripped).toBeLessThanOrEqual(16);
});

test("seven mistakes, seven numbered refusals with a fix", () => {
  const got = [0, 1, 2, 3, 4, 5, 6].map((i) => bake.answer(attempt(i)));
  expect(got.map((r) => r.code)).toEqual([106, 109, 105, 141, 140, 144, 139]);
  for (const r of got) expect(r.what.length * r.fix.length).toBeGreaterThan(100);
});
