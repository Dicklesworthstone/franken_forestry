import { expect, test } from "bun:test";
import { PLANS } from "../engine/jobs";
import { cell, fills, tint } from "./race";

test("the colours the race grid works out once a race make the strings and places a frame would", () => {
  let seed = 9;
  const u = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  // Places from below the worst to above the best, so the colours run past both ends of the scale.
  const past = Float32Array.from({ length: PLANS }, () => u() * 2.4 - 1.2);
  const place = Float32Array.from({ length: PLANS }, () => u() * 2.4 - 1.2);
  const made = fills(past, place);
  const wrong: string[] = [];
  for (let i = 0; i < PLANS; i++) {
    // As a frame builds them, with the race's own colours (`blend` 1).
    const [cr, cg, cb] = tint(past[i]! + (place[i]! - past[i]!) * 1);
    for (const gone of [0, 1e-9, 0.25, 0.5, 1])
      for (const k of [0.62, 0.34, 0.12]) {
        const fade = 1 - gone * k;
        const kept = gone ? `${made.head[i]}${fade})` : made.whole[i];
        if (kept !== `rgba(${cr},${cg},${cb},${fade})`) wrong.push(`${i} ${gone} ${k}: ${kept}`);
      }
    const [x, y] = cell(i);
    if (made.xy[i * 2] !== x || made.xy[i * 2 + 1] !== y) wrong.push(`${i}: at ${made.xy[i * 2]},${made.xy[i * 2 + 1]}`);
  }
  expect(wrong).toEqual([]);
  expect(made.head).toHaveLength(PLANS);
});
