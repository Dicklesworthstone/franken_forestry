/**
 * The synthetic loblolly stand of the repository's `forest_stand --rotations` example, year by year from 2026 to 2075.
 * The inputs are the example's own (crates/fforest-cli/examples/forest_stand/fixture.rs); model.test.ts holds the
 * results against the balances the README records.
 */
export const START = 2026;
export const END = 2075;
/** Squared inside-bark diameter gained in five years, bark ratio, height gained in five years, five-year mortality. */
const RATES = { dds: 12, bark: 0.9, height: 6, mortality: 0.02 };
const survival = (1 - RATES.mortality) ** (1 / 5);
/** After a thinning the remaining trees grow faster: the example's response card, 1.12 easing to 1.06 over five years. */
const release = (since: number | null) => (since === null || since >= 10 ? 1 : 1.12 - 0.012 * Math.min(since, 5));
const BASAL = 0.005454154;
const FORM = 0.42;

export interface Year {
  year: number;
  /** Whole years since planting, or null while the ground is bare. */
  age: number | null;
  /** Trees an acre, mean diameter in inches, mean height in feet, solid volume in cubic feet an acre. */
  trees: number;
  dbh: number;
  height: number;
  volume: number;
  /** Cubic feet an acre cut since the start, this year's cut included. */
  removed: number;
  event: "thin" | "cut" | "plant" | "";
}
const volume = (trees: number, dbh: number, height: number) => FORM * BASAL * dbh * dbh * height * trees;

export function project(thin: boolean): Year[] {
  let trees = 220;
  let dbh = 10;
  let height = 58;
  let born = 2011;
  let removed = 0;
  let planted = 0;
  let thinned: number | null = null;
  const out: Year[] = [];
  for (let year = START; year <= END; year++) {
    let event: Year["event"] = "";
    if (year === START && thin) {
      const keep = 80 / (BASAL * dbh * dbh);
      removed += volume(trees - keep, dbh, height);
      trees = keep;
      event = "thin";
      thinned = year;
    }
    if (year === 2041 || year === 2073) {
      removed += volume(trees, dbh, height);
      trees = 0;
      thinned = null;
      event = "cut";
    }
    if (year === 2042 || year === 2074) {
      planted = year === 2042 ? 500 : 600;
      event = "plant";
    }
    const bare = trees === 0;
    out.push({
      year,
      age: bare ? null : year - born,
      trees: event === "plant" ? planted : trees,
      dbh: bare ? 0 : dbh,
      height: bare ? 0 : height,
      volume: bare ? 0 : volume(trees, dbh, height),
      removed,
      event,
    });
    if (event === "plant") {
      // Nine in ten seedlings live to their first birthday, when the stand is measured again.
      trees = planted * 0.9;
      born = year;
      dbh = 0.6;
      height = 3.5;
    } else if (!bare) {
      trees *= survival;
      // A year is a fifth of the diameter gained over a full five-year step from today's tree.
      const dds = RATES.dds * release(thinned === null ? null : year - thinned);
      dbh += (Math.sqrt((dbh * RATES.bark) ** 2 + dds) / RATES.bark - dbh) / 5;
      height += RATES.height / 5;
    }
  }
  return out;
}
