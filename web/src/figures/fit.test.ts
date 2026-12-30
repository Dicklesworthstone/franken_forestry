import { expect, test } from "bun:test";
import { fit } from "./lib";

/** A canvas laid out at `w` by `h`, and the observer that watches it, which the test calls as the page would. */
const page = (w: number, h: number) => {
  const watchers: (() => void)[] = [];
  const g = globalThis as { ResizeObserver?: unknown; devicePixelRatio?: number };
  g.devicePixelRatio = 2;
  g.ResizeObserver = class {
    constructor(private readonly report: () => void) {}
    observe() {
      watchers.push(this.report);
    }
  };
  const canvas = { clientWidth: w, clientHeight: h, width: 300, height: 150 } as unknown as HTMLCanvasElement;
  return { canvas, report: () => watchers.forEach((r) => r()) };
};

test("a figure is sized once for each size, not again when its observer reports the size it already has", () => {
  const { canvas, report } = page(390, 300);
  const sizes: string[] = [];
  fit(canvas, (w, h, r) => sizes.push(`${w}x${h}@${r}`));
  expect(sizes).toEqual(["390x300@2"]);
  expect([canvas.width, canvas.height]).toEqual([780, 600]);
  // The observer's first report, after the page is laid out.
  report();
  expect(sizes).toEqual(["390x300@2"]);
  // A phone turned on its side.
  Object.assign(canvas, { clientWidth: 844, clientHeight: 360 });
  report();
  expect(sizes).toEqual(["390x300@2", "844x360@2"]);
  // Back again is a new size for the figure, whatever it had before.
  Object.assign(canvas, { clientWidth: 390, clientHeight: 300 });
  report();
  expect(sizes).toEqual(["390x300@2", "844x360@2", "390x300@2"]);
  // The window dragged to a screen with a different pixel ratio.
  (globalThis as { devicePixelRatio?: number }).devicePixelRatio = 1;
  report();
  expect(sizes).toEqual(["390x300@2", "844x360@2", "390x300@2", "390x300@1"]);
});

test("a canvas squeezed for a moment to a pixel keeps the size it had", () => {
  const { canvas, report } = page(600, 400);
  const sizes: string[] = [];
  fit(canvas, (w, h) => sizes.push(`${w}x${h}`));
  Object.assign(canvas, { clientWidth: 1, clientHeight: 1 });
  report();
  expect(sizes).toEqual(["600x400"]);
  expect([canvas.width, canvas.height]).toEqual([1200, 800]);
  // Back to its size, it is not drawn again.
  Object.assign(canvas, { clientWidth: 600, clientHeight: 400 });
  report();
  expect(sizes).toEqual(["600x400"]);
  // Two pixels across is a size, if a small one.
  Object.assign(canvas, { clientWidth: 2, clientHeight: 2 });
  report();
  expect(sizes).toEqual(["600x400", "2x2"]);
});

test("a canvas with no size yet is sized when it gets one", () => {
  const { canvas, report } = page(0, 0);
  const sizes: string[] = [];
  fit(canvas, (w, h) => sizes.push(`${w}x${h}`), 2, true);
  expect(sizes).toEqual([]);
  Object.assign(canvas, { clientWidth: 600, clientHeight: 400 });
  report();
  report();
  expect(sizes).toEqual(["600x400"]);
  // The renderer sizes its own canvas.
  expect([canvas.width, canvas.height]).toEqual([300, 150]);
});
