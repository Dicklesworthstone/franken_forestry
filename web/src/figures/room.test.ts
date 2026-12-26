import { expect, test } from "bun:test";
import { answers, said, start } from "./hold";
import { grouped } from "../model/money";
import { PLANS } from "../engine/jobs";
import * as race from "./race";
import { shapes } from "./lib";

const shown = (t: string) => t.replace(/<[^>]*>/g, "").length;

// The answer keeps the room of the tallest of these at each width; a longer one could take another line and move the
// map again. Characters stand in for width here, so this does not prove the lines; the browser runs measure those.
test("cut or hold keeps the room of an answer at least as long as any it gives, of each kind", () => {
  const kept = answers();
  const kinds = new Set(kept.map((t) => t.match(/<b>(\w+)/)![1]));
  expect(kinds).toEqual(new Set(["Cut", "Hold", "Too"]));
  const most = Math.max(...kept.map(shown));
  let longestGiven = 0;
  for (let price = 220; price <= 400; price++)
    for (let first = 1; first <= 730; first += 81)
      for (let second = 1; second <= 730; second += 81) longestGiven = Math.max(longestGiven, shown(said({ price, first, second })));
  expect(longestGiven).toBeLessThanOrEqual(most);
  expect(longestGiven).toBeGreaterThan(shown(said(start)));
}, 60_000);

test("shapes write every digit as a 4 and keep one of each", () => {
  expect(shapes(["<b>$1,234.50</b> more", "<b>$9,876.10</b> more", "<b>$4,444.44</b> more", "none"])).toEqual([
    "<b>$4,444.44</b> more",
    "none",
  ]);
  // The 4,096 plans come to three shapes: no thinning, one thinning and two.
  expect(shapes(race.rooms().plans)).toHaveLength(3);
});

test("grouped gives what toLocaleString gives", () => {
  const values = [0, -0, 0.005, 0.015, 1.005, -2.5, 999.995, 1234.5678, -98765.4321, 1e7 + 0.125, 333.53];
  for (const v of values)
    for (const places of [0, 1, 2, 3]) {
      expect(grouped(v, places)).toBe(v.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places }));
      expect(grouped(v, places, 0)).toBe(v.toLocaleString("en-US", { maximumFractionDigits: places }));
    }
  expect(grouped(1234.5, 2)).toBe("1,234.50");
  expect(grouped(1234.5, 3, 0)).toBe("1,234.5");
});

test("the race keeps the room of every plan, in full and in short, and of its longest answers", () => {
  const { plans, shorts, said } = race.rooms();
  expect(new Set(plans).size).toBe(PLANS);
  expect(shorts).toHaveLength(PLANS);
  // Shorter answers than those it keeps room for: no ties, a lead that held, a three-figure gain.
  const kept = Math.max(...said.map(shown));
  expect(shown(race.said({ freshGain: 812, raceGain: 812, tied: [true] }))).toBeLessThan(kept);
  expect(shown(race.said({ freshGain: 640, raceGain: 900, tied: Array(8).fill(true) }))).toBeLessThanOrEqual(kept);
});
