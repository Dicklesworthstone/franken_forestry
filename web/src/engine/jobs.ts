/** What the page asks the engine, and how to read the answers. Each format is documented beside its call in the bridge (see src/wasm.ts). */
import type { Call, Out } from "./core";

export interface Job<T> extends Call {
  read(out: Out): T;
  /** What the call adds to the page's running count of the engine's work. */
  counts?: (out: Out) => Partial<Tally>;
}
export interface Tally {
  /** Trees grown one year. */
  treeYears: number;
  /** Plan and future pairs priced. */
  plans: number;
  logs: number;
  routes: number;
  loads: number;
  refusals: number;
}
const text = new TextDecoder();

/* ---------- A stand, tree by tree ---------- */
/** Diameter in inches, height in feet, crown as a percentage of height, trees an acre. */
export type Tree = readonly [dbh: number, height: number, crown: number, tpa: number];
export interface Cut {
  year: number;
  /** Square feet an acre left standing. */
  leave: number;
}
/** Tons an acre of pulpwood, chip-n-saw and sawtimber. */
export type Tons = [pulp: number, chip: number, saw: number];
export interface Boundary {
  year: number;
  trees: number;
  /** Quadratic mean diameter, inches. */
  dbh: number;
  height: number;
  basal: number;
  tons: Tons;
  /** Tons cut during the year that starts here, and trees with them. */
  cut: Tons;
  felled: number;
}
export interface Growth {
  from: number;
  count: number;
  years: Boundary[];
  /** For each year, four numbers a tree: diameter, height, trees an acre, trees an acre cut that year. */
  each: Float64Array;
  digest: string;
}
export const BASAL = 0.005454154;
const three = (a: Float64Array, at: number): Tons => [a[at]!, a[at + 1]!, a[at + 2]!];
export const sum = (t: Tons) => t[0] + t[1] + t[2];

export const grow = (year: number, years: number, trees: readonly Tree[], cuts: Cut[] = []): Job<Growth> => ({
  fn: "fw_grow",
  input: [year, years, cuts.length, ...cuts.flatMap((c) => [c.year, c.leave]), ...trees.flat()],
  counts: () => ({ treeYears: trees.length * years }),
  read({ f64, i32, u8 }) {
    const [count, bounds] = [i32[0]!, i32[1]!];
    const size = count * 4;
    const rows = Array.from({ length: bounds }, (_, b): Boundary => {
      let n = 0;
      let d2 = 0;
      let h = 0;
      let felled = 0;
      for (let i = b * size; i < (b + 1) * size; i += 4) {
        const t = f64[i + 2]!;
        n += t;
        d2 += t * f64[i]! ** 2;
        h += t * f64[i + 1]!;
        felled += f64[i + 3]!;
      }
      const at = bounds * size + b * 6;
      return { year: year + b, trees: n, dbh: Math.sqrt(d2 / n), height: h / n, basal: BASAL * d2, tons: three(f64, at), cut: three(f64, at + 3), felled };
    });
    return { from: year, count, years: rows, each: f64.slice(0, bounds * size), digest: text.decode(u8) };
  },
});

/* ---------- 4,096 plans ---------- */
export const PLANS = 4096;
export const FIRST = 64;
export const SECOND = [0, 9, 11, 13] as const;
export const HARVESTS = 16;
/** The first harvest is this many years after the opening, and the last fifteen years after that. */
export const HARVEST_FROM = 14;
/** Calls to `plansYear` before the race can run. */
export const PLAN_YEARS = 30;
export interface Plan {
  index: number;
  /** Years after the opening, and square feet an acre left. */
  first?: { at: number; leave: number };
  second?: { at: number; leave: number };
  harvest: number;
}
export function planOf(index: number): Plan {
  const harvest = HARVEST_FROM + (index % HARVESTS);
  const schedule = Math.floor(index / HARVESTS);
  const second = SECOND[schedule % 4]!;
  const i = Math.floor(schedule / 4) - 1;
  return {
    index,
    harvest,
    ...(i >= 0 && { first: { at: 1 + Math.floor(i / 9), leave: 55 + 5 * (i % 9) } }),
    ...(second && { second: { at: second, leave: 75 } }),
  };
}
export const plansOpen = (year: number, age: number, trees: readonly Tree[]): Job<void> => ({
  fn: "fw_plans_open",
  input: [year, age, ...trees.flat()],
  read: () => undefined,
});
/** Grows all 256 thinning schedules one year. Answers with each one's basal area. */
export const plansYear = (trees: number): Job<Float64Array> => ({
  fn: "fw_plans_year",
  counts: () => ({ treeYears: trees * 256 }),
  read: (out) => out.f64,
});
export interface Prices {
  pulp: number;
  chip: number;
  saw: number;
  /** Yearly, as a fraction. */
  rate: number;
}
export interface Race {
  legal: number;
  /** Plan and future pairs priced. */
  draws: number;
  usual: number;
  finalists: number[];
  /** Whether the paired test could not separate a finalist from the winner. */
  tied: boolean[];
  /** The last round each plan reached: 1 to 3, and 4 for a finalist. */
  rounds: Int32Array;
  /** Each plan's mean gain over the usual plan on the futures it was given, dollars an acre. */
  gains: Float64Array;
  worth: number;
  raceGain: number;
  freshGain: number;
  finalistGains: number[];
  sales: { at: number; tons: Tons }[];
  id: string;
}
/** Swing: how far prices wander in a typical year. Miss: how far growth ran from the model on plots held out of the fit. */
export const race = (p: Prices, seed: number, usual: readonly [number, number, number], o: { swing: number; miss: number; land: number }): Job<Race> => ({
  fn: "fw_plans_race",
  input: [p.pulp, p.chip, p.saw, p.rate, o.swing, o.miss, o.land, seed, ...usual],
  counts: (out) => ({ plans: out.i32[1]! }),
  read({ f64, i32, u8 }) {
    const n = i32[3]!;
    const sales = [0, 1, 2]
      .map((k) => ({ at: f64[4 + n + k * 4]!, tons: three(f64, 4 + n + k * 4 + 1) }))
      .filter((s) => s.at >= 0);
    return {
      legal: i32[0]!,
      draws: i32[1]!,
      usual: i32[2]!,
      finalists: [...i32.slice(4, 4 + n)],
      tied: [...i32.slice(4 + n, 4 + 2 * n)].map(Boolean),
      rounds: i32.slice(4 + 2 * n, 4 + 2 * n + PLANS),
      worth: f64[1]!,
      raceGain: f64[2]!,
      freshGain: f64[3]!,
      finalistGains: [...f64.slice(4, 4 + n)],
      sales,
      gains: f64.slice(4 + n + 12, 4 + n + 12 + PLANS),
      id: text.decode(u8),
    };
  },
});
/** What bare land is worth under one rotation repeated for ever, to the exact fraction and then to the cent. */
export const land = (years: number, basisPoints: number, cash: [year: number, cents: number][]): Job<{ cents: number; bits: [number, number]; digest: string }> => ({
  fn: "fw_land",
  input: [years, basisPoints, ...cash.flat()],
  read: ({ f64, i32, u8 }) => ({ cents: f64[0]!, bits: [i32[0]!, i32[1]!], digest: text.decode(u8) }),
});

/* ---------- One stem ---------- */
export interface LogSpec {
  mill: number;
  feet: number;
  /** Extra length a mill asks for, and the smallest top it takes, in inches. */
  trim: number;
  top: number;
  /** Cents a ton. */
  price: number;
  clear: boolean;
}
export interface Log {
  /** Feet above the stump. */
  from: number;
  to: number;
  /** Row in the specifications, or −1 for wood nobody buys. */
  spec: number;
  cents: number;
}
export interface Bucking {
  best: { dollars: number; logs: Log[] };
  greedy: { dollars: number; logs: Log[] };
  ways: number;
  considered: number;
  /** Diameter inside bark every half foot from the stump, inches. */
  widths: Float64Array;
}
export const buck = (dbh: number, height: number, flaws: number[], specs: LogSpec[]): Job<Bucking> => ({
  fn: "fw_cut",
  input: [dbh, height, flaws.length, ...flaws, ...specs.flatMap((s) => [s.mill, s.feet, s.trim, s.top, s.price, Number(s.clear)])],
  counts: (out) => ({ logs: out.f64[3]! }),
  read({ f64, i32 }) {
    const logs = (at: number, n: number): Log[] =>
      Array.from({ length: n }, (_, k) => {
        const i = at + k * 4;
        return { from: i32[i]! / 2, to: i32[i + 1]! / 2, spec: i32[i + 2]!, cents: i32[i + 3]! };
      });
    const [b, g] = [i32[1]!, i32[2]!];
    return {
      best: { dollars: f64[0]!, logs: logs(3, b) },
      greedy: { dollars: f64[1]!, logs: logs(3 + b * 4, g) },
      ways: f64[2]!,
      considered: f64[3]!,
      widths: f64.slice(4),
    };
  },
});

/* ---------- Roads ---------- */
export type Edge = readonly [from: number, to: number, millimetres: number, kind: number, ...rest: unknown[]];
export const roadsOpen = (nodes: number, edges: readonly Edge[]): Job<void> => ({
  fn: "fw_roads_open",
  input: [nodes, ...edges.flatMap((e) => [e[0], e[1], e[2], e[3]])],
  read: () => undefined,
});
export interface Route {
  /** Metres in each month, or −1 where there is no way through. */
  metres: number[];
  /** This month's roads, from the tract to the mill. */
  roads: number[];
}
export const route = (tract: number, month: number, wet: boolean, mills: number[], shut: Iterable<number> = []): Job<Route[]> => ({
  fn: "fw_route",
  input: [tract, month, Number(wet), mills.length, ...mills, ...shut],
  counts: () => ({ routes: mills.length * 12 }),
  read({ f64, i32 }) {
    let at = 0;
    return mills.map((_, m) => {
      const n = i32[at]!;
      const roads = [...i32.slice(at + 1, at + 1 + n)];
      at += 1 + n;
      return { metres: [...f64.slice(m * 12, m * 12 + 12)], roads };
    });
  },
});

/* ---------- A mill's scale ---------- */
export const watchOpen = (past: number[]): Job<void> => ({ fn: "fw_watch_open", input: past, read: () => undefined });
/** Log evidence after each load, and the load that first raised the alarm (0 if none has). */
export const watchSee = (loads: number[]): Job<{ evidence: Float64Array; alarm: number }> => ({
  fn: "fw_watch_see",
  input: loads,
  counts: () => ({ loads: loads.length }),
  read: ({ f64, i32 }) => ({ evidence: f64, alarm: i32[0]! }),
});

/* ---------- Mistakes ---------- */
export const attempt = (which: number): Job<{ code: number; what: string; fix: string }> => ({
  fn: "fw_attempt",
  arg: which,
  counts: () => ({ refusals: 1 }),
  read({ i32, u8 }) {
    const [what = "", fix = ""] = text.decode(u8).split("\n");
    return { code: i32[0]!, what, fix };
  },
});
