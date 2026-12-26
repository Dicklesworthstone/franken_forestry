import { expect, test } from "bun:test";
import { Color, Vector3 } from "three";
import { LIVERY, tractor } from "../machines/fleet";
import { Kit } from "./kit";

test("a close-up part's colours, looks and normals are read as three.js reads its attributes", () => {
  // The tractor has the livery colour, which a kit leaves to each truck's own paint, and every other kind of surface.
  const kit = new Kit();
  kit.zone = 3;
  kit.take(tractor());
  const got = kit.build();
  const from = tractor().build();
  const [tone, look, normal] = (["tone", "look", "normal"] as const).map((a) => from.getAttribute(a));
  const n = tone!.count;
  expect(got.getAttribute("position").count).toBe(n);
  const livery = new Color(LIVERY);
  const [col, looks, normals] = [new Float32Array(n * 3), new Float32Array(n * 4), new Float32Array(n * 3)];
  const v = new Vector3();
  let painted = 0;
  for (let i = 0; i < n; i++) {
    const [r, g, b] = [tone!.getX(i) ** 2, tone!.getY(i) ** 2, tone!.getZ(i) ** 2];
    const own = Math.abs(r - livery.r) + Math.abs(g - livery.g) + Math.abs(b - livery.b) < 0.01;
    painted += +own;
    col.set(own ? [1, 1, 1] : [r, g, b], i * 3);
    looks.set([look!.getW(i), look!.getX(i), own ? 9 : look!.getY(i) > 0.5 ? 6 : 0, 3], i * 4);
    // The kit turns its parts into place, which leaves the normals of unit length.
    v.set(normal!.getX(i), normal!.getY(i), normal!.getZ(i)).normalize();
    normals.set([v.x, v.y, v.z], i * 3);
  }
  expect(painted).toBeGreaterThan(0);
  expect(painted).toBeLessThan(n);
  expect(got.getAttribute("color").array).toEqual(col);
  expect(got.getAttribute("look").array).toEqual(looks);
  const out = got.getAttribute("normal").array;
  let worst = 0;
  for (let i = 0; i < n * 3; i++) worst = Math.max(worst, Math.abs(out[i]! - normals[i]!));
  expect(worst).toBeLessThan(1e-6);
});
