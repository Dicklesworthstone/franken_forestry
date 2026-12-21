/**
 * Harvest and replant, or hold: the repository's `episode_value` example on a synthetic 20 acres. The cut is two
 * 1,600-tonne lots. The engine's own output fixes everything that does not move with the price: at 230 cents and no
 * discount it reports −207,000 to −142,200 cents (harvest minus hold), and at 300 cents, 10% and both payments on day 61
 * it reports +44,003 to +97,558. hold.test.ts checks the thresholds and the payment table the README records.
 */
const TONNES = 1600;
/** Harvest minus hold in cents, before either payment, at the low and high end of the ending-forest value. */
const FIXED = { none: [-943_000, -878_200], ten: [-900_827, -847_272] } as const;

export type Outcome = "harvest" | "overlap" | "hold";
export interface Interval {
  low: number;
  high: number;
  outcome: Outcome;
}
const judge = (low: number, high: number): Interval => ({
  low,
  high,
  outcome: low > 0 ? "harvest" : high < 0 ? "hold" : "overlap",
});
/** Both payments counted at face value. */
export const undiscounted = (price: number) =>
  judge(2 * TONNES * price + FIXED.none[0], 2 * TONNES * price + FIXED.none[1]);

/** Present value at 10% a year, compounded annually on actual days over 365. */
export const factor = (day: number) => 1.1 ** (-day / 365);
export function discounted(price: number, first: number, second: number) {
  const received = Math.round(TONNES * price * factor(first)) + Math.round(TONNES * price * factor(second));
  return judge(received + FIXED.ten[0], received + FIXED.ten[1]);
}
/** The last price that holds and the first that harvests, in cents a tonne. */
export function bands(at: (price: number) => Interval) {
  let hold = 0;
  let harvest = 1;
  while (at(hold + 1).outcome === "hold") hold++;
  harvest = hold + 1;
  while (at(harvest).outcome !== "harvest") harvest++;
  return { hold, harvest };
}
