import { expect, test } from "bun:test";
import { pixels } from "./lib";

// The page says it is building a figure on its root element; here nothing is being built unless a test says so.
const root = { dataset: {} as Record<string, string> };
(globalThis as { document?: unknown }).document = { documentElement: root };

/** A scene whose frames take `cpu` seconds on the processor or `gpu` seconds for all its pixels on the graphics chip,
 *  whichever is longer. Returns a feed of `n` frames and the shares called back so far. */
const scene = (cpu: number, gpu: number) => {
  const said: number[] = [];
  let share = 1;
  const keepUp = pixels((s) => {
    said.push(+s.toFixed(4));
    share = s;
  });
  const feed = (n: number) => {
    for (let i = 0; i < n; i++) keepUp(Math.max(cpu, gpu * share * share));
    return said;
  };
  return feed;
};
/** The 20 frames that count for nothing, then `stretches` stretches of 45. */
const run = (cpu: number, gpu: number, stretches: number) => scene(cpu, gpu)(20 + 45 * stretches);

test("a scene that keeps up is left alone", () => {
  expect(run(0.009, 0.012, 4)).toEqual([]);
});

test("a scene held up by its pixels steps down until it keeps up", () => {
  // 40 ms for the pixels: 24 ms at 0.78 of them across, under the 26 ms it aims for.
  expect(run(0.005, 0.04, 4)).toEqual([0.78]);
  // 60 ms: 36.5 ms, then 22.2 ms.
  expect(run(0.005, 0.06, 5)).toEqual([0.78, 0.6084]);
  // 120 ms: down to the floor, where it says so on every stretch still slow.
  expect(run(0.005, 0.12, 5)).toEqual([0.78, 0.6084, 0.5, 0.5, 0.5]);
});

test("a scene held up by the processor takes the step back and keeps its pixels", () => {
  // 35 ms on the processor, 10 ms for the pixels: fewer of them change nothing.
  expect(run(0.035, 0.01, 4)).toEqual([0.78, 1, 1, 1]);
  // 30 ms on the processor, 40 ms for the pixels: the first step helps (40 to 30 ms), the second does not.
  expect(run(0.03, 0.04, 4)).toEqual([0.78, 0.6084, 0.78, 0.78]);
});

test("a step that makes some slow frames fast is kept, though the middle frame is as slow as before", () => {
  // At 60 frames a second a frame takes a 60th or a 30th of a second. With all the pixels 4 frames in 5 take a 30th; at
  // 0.78 of them across, 11 in 20 (from 30 ms on average to 25.6 ms); at 0.61, 3 in 10, and the middle frame is fast.
  const said: number[] = [];
  let share = 1;
  let owed = 0;
  const keepUp = pixels((s) => {
    said.push(+s.toFixed(4));
    share = s;
  });
  for (let i = 0; i < 20 + 45 * 4; i++) {
    owed += share >= 1 ? 0.8 : share >= 0.78 ? 0.55 : 0.3;
    const late = owed >= 1;
    if (late) owed -= 1;
    keepUp(late ? 1 / 30 : 1 / 60);
  }
  expect(said).toEqual([0.78, 0.6084]);
});

test("the first frames, and a stretch while a figure is built, count for nothing", () => {
  const feed = scene(0.035, 0.01);
  expect(feed(20 + 44)).toEqual([]);
  expect(feed(1)).toEqual([0.78]);
  // The stretch that would show the step did not help is spoiled by a figure being built: it is judged on the next.
  root.dataset.building = "1";
  expect(feed(45)).toEqual([0.78]);
  delete root.dataset.building;
  expect(feed(45)).toEqual([0.78, 1]);
});
