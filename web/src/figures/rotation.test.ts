import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import saved from "../model/rotation.json";
import { acre, acres, caption, chart, END, runs, START, total } from "./rotation";

test("the first balance and both rotations match forest_stand", () => {
  const { thinned, left } = runs;
  const receipt = "c4e671b38ee81f6168196572bfcd695d041d2041f75300e8586285d2ef974aa2";
  const evidence = readFileSync(join(import.meta.dir, "../../../docs/delivery/artifacts", receipt), "utf8");
  const pair = JSON.parse(evidence.match(/^PAIR (.+)$/m)![1]!);
  expect(saved.units).toEqual({ trees: "trees/ac", dbh: "in", height: "ft", volume: "ft3/ac", removed: "ft3/ac", planted: "seedlings/ac" });
  for (const [arm, record] of [[saved.thinned, pair], [saved.left, pair.unthinned]] as const) {
    expect(arm.column).toBe(record.column);
    expect(arm.felled).toEqual(record.rotation.harvests.map((h: { cut_on: { year: number }; removed_tpa: number }) =>
      ({ year: h.cut_on.year, trees: h.removed_tpa })));
    expect(record.validity.out_share).toBe("6/25");
    expect(arm.years.at(-1)!.volume).toBe(record.production.standing);
    expect(arm.years.at(-1)!.removed).toBeCloseTo(record.production.removals, 9);
    expect(total(arm.years)).toBeCloseTo(record.production.standing_plus_removals, 9);
  }
  expect(left[0]!.volume).toBeCloseTo(2922.99, 2);
  expect(thinned[0]!.removed).toBeCloseTo(974.19, 2);
  expect(thinned[0]!.volume + thinned[0]!.removed).toBeCloseTo(left[0]!.volume, 9);
  expect(thinned[1]!.volume).toBeCloseTo(2044.82, 2);
  expect(thinned[2]!.volume).toBeCloseTo(2142.0, 1);
  expect(left[2]!.volume).toBeCloseTo(3193.5, 1);
  expect(total(thinned)).toBeCloseTo(7302.34, 2);
  expect(total(left)).toBeCloseTo(7998.04, 2);
  expect(left.at(-1)!.volume).toBeCloseTo(1.558623, 6);
  expect(thinned.at(-1)!.volume).toBe(left.at(-1)!.volume);
});

test("each January shows standing wood after cuts, counting planted trees separately until age one", () => {
  for (const rows of [runs.thinned, runs.left]) {
    expect(rows.length).toBe(END - START + 1);
    const cutYears: number[] = [];
    for (const [i, row] of rows.entries()) {
      expect(row.year).toBe(START + i);
      const before = rows[i - 1]?.removed ?? 0;
      expect(row.removed).toBeGreaterThanOrEqual(before);
      if (row.removed > before) cutYears.push(row.year);
      const volume = (Math.PI / 576) * row.dbh ** 2 * row.height * row.trees * 0.42;
      expect(row.volume).toBeCloseTo(volume, 7);
      if (i) {
        const prior = rows[i - 1]!;
        expect(row.volume + row.removed).toBeGreaterThanOrEqual(prior.volume + prior.removed);
      }
    }
    expect(cutYears).toEqual(rows === runs.thinned ? [2026, 2041, 2073] : [2041, 2073]);
    expect(rows.filter((r) => r.volume === 0).map((r) => r.year)).toEqual([2041, 2042, 2073, 2074]);
    for (const [year, planted] of [[2042, 500], [2074, 600]] as const) {
      const i = year - START;
      expect([rows[i]!.trees, rows[i]!.planted]).toEqual([0, planted]);
      expect([rows[i + 1]!.trees, rows[i + 1]!.planted]).toEqual([planted * 0.9, 0]);
    }
    expect(rows[2072 - START]!.trees * 0.98 ** 0.2).toBeCloseTo(398.629, 3);
  }
});

test("stumps count stems cut on the harvest date after the preceding year's mortality", () => {
  for (const [run, year, expected] of [
    ["thinned", 2026, 73],
    ["thinned", 2041, 138],
    ["left", 2041, 207],
    ["thinned", 2073, 399],
    ["left", 2073, 399],
  ] as const) {
    const marks = acre(run, year).match(/class="stump"[^>]+ d="([^"]+)"/)![1]!;
    expect(marks.match(/M/g)?.length).toBe(expected);
  }
});

test("the paired diagrams, graph and explanations follow the selected date", () => {
  for (let year = START; year <= END; year++) {
    expect(caption(year).startsWith(String(year))).toBe(true);
    expect(acre("left", year)).toContain(String(year));
    expect(acre("thinned", year)).toContain(String(year));
    expect(chart(year)).not.toMatch(/NaN|Infinity|undefined/);
  }
  expect(acres(2041)).not.toContain('class="crown"');
  expect(acres(2041)).toContain('class="stump"');
  expect(acres(2042)).toContain("seedlings planted");
  expect(acres(2043)).not.toContain("seedlings planted");
  expect(acres(2043)).toContain("1.30 ft³ standing");
  expect(acres(2075)).toContain("1.56 ft³ standing");
  expect(caption(2075)).toContain("540 of the 600");
});
