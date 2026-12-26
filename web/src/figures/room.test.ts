import { expect, test } from "bun:test";
import { answers, said, start } from "./hold";
import { grouped } from "../model/money";
import { longest } from "./lib";

const shown = (t: string) => t.replace(/<[^>]*>/g, "").length;

test("longest keeps the longest few of each kind, by the characters they show", () => {
  const texts = ["<b>A</b> xx", "<b>A</b> xxxx", "<b>A</b> x", "<b>B</b> y", "<b>B</b> yyyyyy", "<b>A</b> xxxx"];
  const kind = (t: string) => t.slice(3, 4);
  expect(longest(texts, 1, kind)).toEqual(["<b>A</b> xxxx", "<b>B</b> yyyyyy"]);
  expect(longest(texts, 2, kind)).toEqual(["<b>A</b> xxxx", "<b>A</b> xx", "<b>B</b> yyyyyy", "<b>B</b> y"]);
  // Markup does not count: a long tag around one letter is shorter than four letters.
  expect(longest(['<b class="a long class name">a</b>', "abcd"], 1)).toEqual(["abcd"]);
});

// The answer is measured at each width from these few; a longer one could take another line and move the map again.
// Characters stand in for width here, so this does not prove the lines; the browser runs measure those.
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
