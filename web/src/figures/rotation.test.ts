import { expect, test } from "bun:test";
import { answer, rotations } from "../engine/bake";
import { BASAL, sum } from "../engine/jobs";
import { THIN } from "../model/acre";
import { acre, acres, ask, caption, chart, CUT, END, LEAVE, OPEN, PICKS, sawn, START, year, yielded } from "./rotation";

const { thinned, left } = rotations;
const marks = (svg: string, kind: string) => [...svg.matchAll(new RegExp(`class="${kind}"[^>]* d="([^"]+)"`, "g"))].flatMap((m) => m[1]!.split("M").filter(Boolean));

test("one stand until the thinning, which takes the smallest trees and leaves what it was told to", () => {
  for (let y = START; y < THIN; y++) expect(year(thinned, y)).toEqual(year(left, y));
  const before = year(left, THIN);
  const after = year(thinned, THIN);
  expect(after.felled).toBeGreaterThan(200);
  expect(after.cut).toBeCloseTo(before.tons - after.tons, 9);
  expect(after.dbh).toBeGreaterThan(before.dbh + 1.5);
  let basal = 0;
  const at = (THIN - START) * thinned.count;
  for (let i = 0; i < thinned.count; i++) {
    const [d, , tpa, cut] = thinned.each.subarray((at + i) * 4, (at + i) * 4 + 4);
    basal += BASAL * d! ** 2 * (tpa! - cut!);
  }
  expect(Math.abs(basal - LEAVE)).toBeLessThan(1);
});

test("both acres are cut in the harvest year and only then, besides the thinning", () => {
  for (const g of [thinned, left]) {
    const cuts = g.years.filter((b) => sum(b.cut) > 0).map((b) => b.year);
    expect(cuts).toEqual(g === thinned ? [THIN, CUT] : [CUT]);
    const last = year(g, CUT);
    expect([last.trees, last.tons]).toEqual([0, 0]);
    expect(last.cut).toBeCloseTo(sum(g.years[CUT - START]!.tons), 9);
    expect(yielded(g)).toBeCloseTo(last.removed, 9);
    // The engine answers for one January more: the bare ground after the harvest, which the chart leaves out.
    expect(g.years.at(-1)!.year).toBe(END + 1);
    expect(g.years.at(-1)!.trees).toBe(0);
    expect(chart(rotations, END)).not.toMatch(new RegExp(`[ML]${END - START + 1} `));
    expect(chart(rotations, END)).toMatch(new RegExp(`[ML]${END - START} `));
  }
});

test("thinned pines grow wider and the thinned acre ends in sawtimber", () => {
  for (let y = THIN + 1; y < CUT; y++) expect(year(thinned, y).dbh).toBeGreaterThan(year(left, y).dbh + 1.5);
  const a = year(thinned, CUT - 1);
  const b = year(left, CUT - 1);
  expect(a.saw / a.tons).toBeGreaterThan(0.99);
  expect(b.saw / b.tons).toBeLessThan(0.8);
  expect(sawn(thinned)).toBeGreaterThan(sawn(left));
});

test("the page grows the same acres the build drew", () => {
  expect(answer(ask("thinned")).digest).toBe(thinned.digest);
  expect(answer(ask("left")).digest).toBe(left.digest);
});

test("each acre shows a dot for each tree standing and a stump for each tree cut, never two on one spot", () => {
  for (let y = START; y <= END; y++) {
    for (const [arm, g] of [["thinned", thinned], ["left", left]] as const) {
      const svg = acre(g, arm, y);
      const crowns = marks(svg, "crown");
      const stumps = marks(svg, "stump");
      const r = year(g, y);
      expect(Math.abs(crowns.length - r.trees)).toBeLessThanOrEqual(g.count / 2);
      expect(new Set([...crowns, ...stumps]).size).toBe(crowns.length + stumps.length);
      if (y === CUT) expect(crowns).toHaveLength(0);
      if (arm === "left" && y < CUT) expect(stumps).toHaveLength(0);
      if (arm === "thinned" && y >= THIN && y < CUT) expect(Math.abs(stumps.length - year(g, THIN).felled)).toBeLessThanOrEqual(g.count / 2);
      expect(svg).toContain(String(y));
    }
    expect(caption(rotations, y).startsWith(String(y))).toBe(true);
    expect(chart(rotations, y) + acres(rotations, y) + caption(rotations, y)).not.toMatch(/NaN|Infinity|undefined/);
  }
  expect(acres(rotations, CUT).match(/class="stump"/g)).toHaveLength(2);
  expect(caption(rotations, THIN)).toContain("smallest first");
  expect(caption(rotations, CUT)).toContain("Harvest at 31");
  expect(PICKS.map(([y]) => y)).toEqual([START, THIN, 2029, 2032, 2035, 2038, CUT]);
  expect(OPEN).toBeGreaterThan(THIN);
});
