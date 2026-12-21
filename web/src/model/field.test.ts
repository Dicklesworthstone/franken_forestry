import { expect, test } from "bun:test";
import { AREAS, AT_TWENTY, MEASURES } from "../figures/map";
import sabine from "./sabine.json";

const data = (name: string) => Bun.file(new URL("../../static/data/" + name, import.meta.url));

test("the published map counts all reporting areas, including those without outlines", async () => {
  type County = [string, string, (number | null)[] | 0, number[][]];
  const { counties }: { counties: County[] } = await data("counties.json").json();
  const areas = counties.filter(([, , values]) => values !== 0);
  expect(areas.length).toBe(AREAS);
  expect(new Set(areas.map(([name, state]) => name + ", " + state)).size).toBe(AREAS);
  expect(areas.filter(([, , , rings]) => !rings.length)).toHaveLength(12);
  const counts = MEASURES.map((_, m) => areas.filter(([, , values]) => {
    if (!values) return false;
    const error = values[m * 2 + 1];
    return error != null && error <= 20;
  }).length);
  expect(counts).toEqual(AT_TWENTY);
});

test("Sabine reports paired cell means separately from the two display samples", () => {
  const { centers, cells, before, after } = sabine.activity;
  // FACTS 4872222010602, footprint row of second-survey/comparisons.csv.
  expect([cells, centers]).toEqual([16_781, 22_156]);
  expect(before.p95_m - after.p95_m).toBeCloseTo(6.071978, 3);
  // The website stores each average to three decimal places.
  expect(Math.abs(before.cover5_pct - after.cover5_pct - 23.495428)).toBeLessThan(0.001);
  expect(data("sabine-near.bin").size).toBe(2 * 24_000 * 6);
  expect(data("sabine-rest.bin").size).toBe(2 * 36_000 * 6);
});
