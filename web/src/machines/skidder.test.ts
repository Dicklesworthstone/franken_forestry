/** The skidder's cylinders are drawn between their pins, so each has to be long enough, and short enough, wherever it goes. */
import { expect, test } from "bun:test";
import { ARCH, BOOM, CARRY, EAR, EMPTY, FOOT, GAPE, GRIP, HINGE, KNEE, linkage, LUG, NECK, RAM, REACH, STEER, TONG } from "./skidder";

const between = (a: readonly number[], b: readonly number[], k: number) => [a[0]! + (b[0]! - a[0]!) * k, a[1]! + (b[1]! - a[1]!) * k] as [number, number];
/** Shut, the rod is nearly as deep as the barrel. Drawn out, its piston is still 8 cm inside the barrel. */
const fits = (length: number, long: number, name: string) => {
  expect(length, name).toBeGreaterThan(long + 0.03);
  expect(length, name).toBeLessThan(2 * long - 0.08);
};

test("the arch and boom reach every place the grapple goes, on cylinders that fit", () => {
  for (const [a, b] of [[CARRY, REACH], [REACH, EMPTY]] as const)
    for (let k = 0; k <= 1; k += 0.05) {
      const pin = between(a, b, k);
      const [lean, dip] = linkage(pin);
      const top = [HINGE[0] + ARCH * Math.cos(lean), HINGE[1] + ARCH * Math.sin(lean)] as const;
      expect(top[0] + BOOM * Math.cos(dip)).toBeCloseTo(pin[0], 9);
      expect(top[1] + BOOM * Math.sin(dip)).toBeCloseTo(pin[1], 9);
      fits(Math.hypot(HINGE[0] + NECK * Math.cos(lean) - FOOT[0], HINGE[1] + NECK * Math.sin(lean) - FOOT[1]), RAM[0], "arch");
      const head = [top[0] + LUG[0] * Math.cos(dip) - LUG[1] * Math.sin(dip), top[1] + LUG[0] * Math.sin(dip) + LUG[1] * Math.cos(dip)] as const;
      fits(Math.hypot(head[0] - HINGE[0] - KNEE * Math.cos(lean), head[1] - HINGE[1] - KNEE * Math.sin(lean)), RAM[0], "boom");
    }
});

test("the steering cylinders reach through the tightest bend on the trail", () => {
  // The trail bends the machine 20.6 degrees at most.
  for (let bend = -21; bend <= 21; bend++) {
    const [c, s] = [Math.cos((bend * Math.PI) / 180), Math.sin((bend * Math.PI) / 180)];
    fits(Math.hypot(STEER[1][0] * c - STEER[1][2] * s - STEER[0][0], STEER[1][0] * s + STEER[1][2] * c - STEER[0][2]), RAM[0], `${bend} degrees`);
  }
});

test("the grapple's cylinders reach from shut to wide open", () => {
  for (let open = 0; open <= 1; open += 0.05) fits(2 * (TONG[0] + EAR[0] * Math.cos(GAPE * open) - EAR[1] * Math.sin(GAPE * open)), GRIP[0], `${open} open`);
});
