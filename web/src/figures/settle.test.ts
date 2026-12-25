import { expect, spyOn, test } from "bun:test";
import { PerspectiveCamera, Vector3 } from "three";
import { lens, narrow, settle } from "./lib";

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

test("a longer fade holds the still's lens that much longer", () => {
  let now = 0;
  const clock = spyOn(performance, "now").mockImplementation(() => now);
  try {
    // The hero's desktop still (1920 x 1056) in a 1000 x 800 box, whose canvas fades in over 0.9 s.
    const k = 1920 / 1056 / 1.25;
    const s = settle(view(1920, 1056), 1.25, (a) => a, 0.9);
    expect([s.k, s.z]).toEqual([k, 1]);
    now = 880;
    s.step(1 / 60);
    expect(s.k).toBe(k);
    now = 910;
    s.step(1 / 60);
    expect(s.k).toBeLessThan(k);
    expect(s.k).toBeGreaterThan(1);
  } finally {
    clock.mockRestore();
  }
});

test("a lens started from its still puts every point where the still shows it, in a box of any other shape", () => {
  // The hero's lens on a wide screen: 40 degrees high, the picture moved left by 17% of the box and down by 5%.
  const [w0, h0] = [1920, 1056];
  const taken = new PerspectiveCamera();
  lens(taken, w0, h0, 40, -0.17, 0.05);
  const points = [new Vector3(-6, 2, -20), new Vector3(3, 9, -35), new Vector3(0.5, -1, -8), new Vector3(9, 14, -60)];
  /** Where a point shows in a box `w` by `h`, through the still (object-fit: cover, which scales it to fill the box
   *  and centres it) and through the live lens. */
  const both = (p: Vector3, w: number, h: number, live: PerspectiveCamera) => {
    const [a, b, scale] = [p.clone().project(taken), p.clone().project(live), Math.max(w / w0, h / h0)];
    return [
      [(w - w0 * scale) / 2 + ((a.x + 1) / 2) * w0 * scale, (h - h0 * scale) / 2 + ((1 - a.y) / 2) * h0 * scale],
      [((b.x + 1) / 2) * w, ((1 - b.y) / 2) * h],
    ] as const;
  };
  for (const [w, h] of [[1000, 800], [1440, 900], [1440, 1056], [1920, 1056], [2560, 1080], [3440, 1440]] as const) {
    const s = settle(view(w0, h0), w / h, (a) => a, 0.9);
    const live = new PerspectiveCamera();
    lens(live, w, h, 40, -0.17, 0.05, s.k, s.z);
    for (const p of points) {
      const [still, shown] = both(p, w, h, live);
      expect(shown[0]).toBeCloseTo(still[0], 6);
      expect(shown[1]).toBeCloseTo(still[1], 6);
    }
  }
  // The camera's own lens does not: in a 1000 x 800 box the scene is moved sideways, and at 2560 x 1080 it is wider.
  for (const [w, h] of [[1000, 800], [2560, 1080]] as const) {
    const own = new PerspectiveCamera();
    lens(own, w, h, 40, -0.17, 0.05);
    const [still, shown] = both(points[0]!, w, h, own);
    expect(Math.hypot(shown[0] - still[0], shown[1] - still[1])).toBeGreaterThan(20);
  }
});
