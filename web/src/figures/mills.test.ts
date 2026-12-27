import { expect, test } from "bun:test";
import type { BufferGeometry } from "three";
import { tractor, trailer } from "../machines/fleet";
import { Kit } from "./kit";
import { MILLS } from "./mills";

/** Each attribute of a shape that has a NaN in it, and how many. */
const nans = (g: BufferGeometry) => {
  const found: Record<string, number> = {};
  for (const [name, a] of Object.entries(g.attributes)) {
    let n = 0;
    for (let i = 0; i < a.array.length; i++) if (Number.isNaN(a.array[i])) n++;
    if (n) found[name] = n;
  }
  return found;
};

// One riser of no length gave the pulp mill 18 points whose normals were NaN.
test("no part of a mill, still or moving, nor of the haul's tractor or trailer, has a NaN in it", async () => {
  for (const [i, mill] of MILLS.entries())
    for (const deep of [31, 47.5]) {
      const k = new Kit();
      const works = await mill(k, deep, null, async () => {});
      expect({ mill: i, deep, nans: nans(k.build()) }).toEqual({ mill: i, deep, nans: {} });
      for (const [j, w] of works.movers.entries()) {
        const own = new Kit();
        w.build(own);
        expect({ mill: i, mover: j, nans: nans(own.build()) }).toEqual({ mill: i, mover: j, nans: {} });
      }
    }
  for (const piece of [tractor(), trailer()]) expect(nans(piece.build())).toEqual({});
});
