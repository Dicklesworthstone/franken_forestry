/**
 * Two sums about one log. The stem and its prices are `crates/fforest-market/examples/bucking_probe.rs`; the board-foot
 * formulas are the published ones for 16-foot logs, which the engine itself will not add together.
 */
/** Every log a mill will buy from this four-part stem, in dollars. The top alone sells for nothing. */
export const ARCS: [from: number, to: number, price: number][] = [
  [0, 1, 7], [0, 2, 18], [0, 3, 23], [1, 4, 22], [2, 4, 8], [3, 4, 0],
];
export const PARTS = 4;
/** All the ways to cut the whole stem into those logs, best first. */
export const plans = (function walk(from: number): { logs: typeof ARCS; total: number }[] {
  if (from === PARTS) return [{ logs: [], total: 0 }];
  return ARCS.filter((a) => a[0] === from).flatMap((a) => walk(a[1]).map((p) => ({ logs: [a, ...p.logs], total: p.total + a[2] })));
})(0).sort((a, b) => b.total - a.total);
/** Taking the highest-priced log first, then the best of what is left. */
export function greedy() {
  const logs: typeof ARCS = [];
  let from = 0;
  while (from < PARTS) {
    const next = ARCS.filter((a) => a[0] === from).sort((a, b) => b[2] - a[2])[0]!;
    logs.push(next);
    from = next[1];
  }
  return { logs, total: logs.reduce((s, a) => s + a[2], 0) };
}

const LENGTH = 16;
/** Board feet in a 16-foot log, from its small-end diameter inside bark in inches. */
export const RULES = {
  Doyle: (d: number) => ((d - 4) ** 2 * LENGTH) / 16,
  Scribner: (d: number) => ((0.79 * d * d - 2 * d - 4) * LENGTH) / 16,
  /** Four 4-foot sections, each half an inch wider than the one above it. */
  International: (d: number) => [0, 0.5, 1, 1.5].reduce((s, t) => s + 0.905 * (0.22 * (d + t) ** 2 - 0.71 * (d + t)), 0),
};
