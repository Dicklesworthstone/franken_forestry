/** One log, three official sizes: the published board-foot formulas for a 16-foot log. */
const LENGTH = 16;
/** Board feet in a 16-foot log, from its small-end diameter inside bark in inches. */
export const RULES = {
  Doyle: (d: number) => ((d - 4) ** 2 * LENGTH) / 16,
  Scribner: (d: number) => ((0.79 * d * d - 2 * d - 4) * LENGTH) / 16,
  /** Four 4-foot sections, each half an inch wider than the one above it. */
  International: (d: number) => [0, 0.5, 1, 1.5].reduce((s, t) => s + 0.905 * (0.22 * (d + t) ** 2 - 0.71 * (d + t)), 0),
};
