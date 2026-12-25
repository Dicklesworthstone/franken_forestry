import { expect, test } from "bun:test";
import { narrow, settle } from "./lib";

// The truck's rule on the page: 17.5 m, times 1.55 over the box's shape between 1 and 1.45, and no farther than the
// trees beside the road allow: 20 m from its usual side, 29.9 m from the side a box narrower than 1.2 looks from.
const reach = (a: number) => Math.min(17.5 * Math.min(1.45, Math.max(1, 1.55 / a)), a < 1.2 ? 29.9 : 20);
/** A figure's view holding a still of the given pixels, loaded or not. */
const view = (width: number, height: number, complete = true) =>
  ({ querySelector: () => ({ complete, naturalWidth: complete ? width : 0, naturalHeight: complete ? height : 0 }) }) as unknown as Element;

test("a box narrower than its still starts at the still's camera, holds through the fade, then eases back to its own", async () => {
  // The middle still (1600 x 854) shown in a 476 x 382 box, as at 520 px.
  const aspect = 476 / 382;
  const s = settle(view(1600, 854), aspect, reach);
  expect([s.k, s.z]).toEqual([17.5 / 20, 1]);
  s.step(1 / 60);
  expect(s.k).toBe(17.5 / 20);
  await Bun.sleep(820);
  let last = s.k;
  let frames = 0;
  for (; s.k < 1 && frames < 1000; frames++) {
    s.step(1 / 60);
    expect(s.k).toBeGreaterThan(last);
    last = s.k;
  }
  expect([s.k, s.z]).toEqual([1, 1]);
  // About one and a half seconds at sixty frames a second.
  expect(frames).toBeGreaterThan(60);
  expect(frames).toBeLessThan(150);
});

test("a box wider than its still keeps the still's camera and shortens its view to the part the still shows", async () => {
  // The tall still (707 x 670) shown in a 458 x 382 box, as at 500 px: taken from farther back, and cropped top and bottom.
  const [shot, aspect] = [707 / 670, 458 / 382];
  const s = settle(view(707, 670), aspect, reach);
  expect(s.k).toBe(reach(shot) / reach(aspect));
  expect(s.k).toBeGreaterThan(1);
  expect(s.z).toBe(shot / aspect);
  await Bun.sleep(820);
  for (let i = 0; i < 1000 && (s.k !== 1 || s.z !== 1); i++) s.step(1 / 60);
  expect([s.k, s.z]).toEqual([1, 1]);
});

test("nothing moves at the still's own shape, without a loaded still, or once dropped", () => {
  for (const s of [
    settle(view(1600, 854), 1600 / 854, reach),
    settle(view(1600, 800), 1.6, reach),
    settle(view(1600, 854, false), 1.2, reach),
  ])
    expect([s.k, s.z]).toEqual([1, 1]);
  const s = settle(view(707, 670), 1.15, reach);
  expect(s.z).toBeLessThan(1);
  s.drop();
  expect([s.k, s.z]).toEqual([1, 1]);
});

test("a view's height is shortened through the tangent of half its angle", () => {
  expect(narrow(32, 1)).toBe(32);
  expect(Math.tan((narrow(32, 0.9) * Math.PI) / 360)).toBeCloseTo(0.9 * Math.tan((16 * Math.PI) / 180), 12);
});
