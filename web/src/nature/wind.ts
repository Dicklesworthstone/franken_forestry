/**
 * Trees in the wind, stepped in Rust. The crate is a thin layer over FrankenSim: it solves how each pine bends from its
 * own height and trunk, pushes on its crown with a turbulent wind, and works out how a cut tree goes over on its hinge.
 */
import { breathe } from "../figures/lib";
import { machines } from "./machines";

export interface Wind {
  /** Solves, a row between frames, the pines that trees of these sizes are read from, so that `grow` has none left
   *  to solve. Optional: `grow` solves what it needs itself, in one go. */
  ready(sizes: Float32Array): Promise<void>;
  /** Takes height and trunk width for every tree in metres. Gives eight numbers a tree for how its trunk curves. */
  grow(sizes: Float32Array): Float32Array;
  /** Moves on by some seconds. Gives four numbers a tree, and four for each of the 64 branch springs. */
  step(dt: number): { sway: Float32Array; limbs: Float32Array };
  /** The wind over a grid of points, two numbers each. */
  air(x: number, z: number, step: number, across: number, deep: number): Float32Array;
  /** A cut tree's lean from upright, sixty times a second until it lies still. */
  fell(height: number, dbh: number, crown: number, spread: number): Float32Array;
}

export async function wind(places: [x: number, z: number][], crown: number, o: { speed: number; toward: number; top: number; seed: number }): Promise<Wind> {
  const m = await machines();
  const n = places.length;
  const trees = m.Trees.bare(Float32Array.from(places.flat()), crown, o.speed, o.toward, o.top, o.seed);
  // Each of the 64 branch springs is a beam FrankenSim solves. All at once they held a phone's page for half a second.
  while (trees.branches(4) > 0) await breathe();
  // The memory can move whenever Rust asks for more of it, so every view is made fresh.
  const at = (from: number, size: number) => new Float32Array(m.memory.buffer, from, size);
  return {
    // A row is about a dozen pines solved through FrankenSim; a stand needs several, and all at once they held a
    // phone's page for 54 ms. Rows already solved for another stand with the same crowns are read, not solved again.
    async ready(sizes) {
      while (trees.rows(sizes, 1) > 0) await breathe();
    },
    grow: (sizes) => at(trees.grow(sizes), n * 8),
    step(dt) {
      const sway = trees.step(dt);
      return { sway: at(sway, n * 4), limbs: at(trees.limbs(), 256) };
    },
    air: (x, z, step, across, deep) => at(trees.air(x, z, step, across, deep), across * deep * 2),
    fell: m.fell,
  };
}
