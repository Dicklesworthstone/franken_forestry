/**
 * The acre at the top of the page: plot 55 in Sabine County, Texas, as a Forest Service crew measured it in October
 * 2019. What the page asks the engine to do with it, and how four people read the answer.
 */
import growth from "../../wasm/data/growth.json";
import { grow, sum, type Boundary, type Growth, type Tree } from "../engine/jobs";

export const plot = growth.plots[0]!;
/** The crew came after the 2019 growing season, so the first year grown here is 2020. */
export const START = 2020;
export const END = 2050;
export const AGE = plot.age;
/** The trees as measured. A crew came back in February 2025 and found this much standing. */
export const trees = plot.trees.map((t) => t.slice(0, 4)) as unknown as Tree[];
const BASAL = 0.005454154;
export const remeasured = {
  year: 2025,
  basal: plot.trees.reduce((a, t) => a + (t[4] === null ? 0 : BASAL * t[4]! ** 2 * t[3]!), 0),
};

export interface Choice {
  thin: boolean;
  /** Square feet an acre left standing after the 2026 thinning. */
  leave: number;
}
export const THIN = 2026;
export const ask = (c: Choice) => grow(START, END - START, trees, c.thin ? [{ year: THIN, leave: c.leave }] : []);

export interface Moment extends Boundary {
  event: "" | "thinning" | "final harvest";
  /** The last harvest is over and the ground is clear. */
  over: boolean;
  /** Tons cut so far. */
  sold: number;
}
/** The stand at a moment. Cuts happen over the middle of their year. */
export function now(g: Growth, clock: number): Moment {
  const i = Math.min(Math.floor(clock) - START, g.years.length - 1);
  const part = clock - Math.floor(clock);
  const y = g.years[i]!;
  const next = g.years[i + 1];
  const past = g.years.slice(0, i).reduce((a, b) => a + sum(b.cut), 0);
  if (!next) {
    const over = clock >= END + 0.75;
    return over ? { ...y, trees: 0, dbh: 0, height: 0, basal: 0, tons: [0, 0, 0], event: "final harvest", over, sold: past + sum(y.tons) } : { ...y, event: clock > END + 0.1 ? "final harvest" : "", over: false, sold: past };
  }
  const cut = sum(y.cut);
  if (!cut || part < 0.2) return { ...y, event: "", over: false, sold: past };
  // Once the crew is through, the page shows the stand they leave behind.
  return { ...(part > 0.7 ? { ...next, year: y.year, cut: y.cut } : y), event: "thinning", over: false, sold: past + (part > 0.7 ? cut : 0) };
}

export const ROLES = [
  ["owner", "Landowner"],
  ["logger", "Logger"],
  ["forester", "Forester"],
  ["agent", "AI agent"],
] as const;
export type Role = (typeof ROLES)[number][0];
const whole = (v: number) => Math.round(v).toLocaleString("en-US");
/** Average Texas stumpage, dollars a ton: pulpwood, chip-n-saw, sawtimber. Texas Timber Price Trends, vol. 43 no. 6. */
export const PRICES = [6.01, 14.66, 28.63] as const;
export const value = (t: readonly number[]) => t.reduce((a, v, i) => a + v * PRICES[i]!, 0);

export function read(role: Role, y: Moment, g: Growth): [label: string, value: string][] {
  const tons = sum(y.tons);
  switch (role) {
    case "owner":
      return [["Worth standing", `$${whole(value(y.tons))} an acre`], ["Standing wood", `${whole(tons)} tons`], ["Sold so far", `${whole(y.sold)} tons`]];
    case "logger":
      return [["Trees to fell", `${whole(y.trees)} an acre`], ["Tons in each", y.trees ? (tons / y.trees).toFixed(2) : "0"], ["Loads an acre", (tons / 28).toFixed(1)]];
    case "forester":
      return [
        ["Basal area", `${whole(y.basal)} ft²`],
        ["Stand density index", whole(y.trees * (y.dbh / 10) ** 1.605)],
        ["Between trees", y.trees ? `${Math.sqrt(43_560 / y.trees).toFixed(1)} ft` : "bare"],
      ];
    case "agent":
      return [["stand.trees", String(g.count)], ["stand.digest", g.digest.replace(/^.*:/, "").slice(0, 10)], ["may_act", "in simulation"]];
  }
}
/** The three products standing, as one bar, and the check against the crew's second visit when it comes round. */
export function tally(y: Moment, g: Growth) {
  const names = ["Pulpwood", "Chip-n-saw", "Sawtimber"];
  const model = g.years[remeasured.year - START]!.basal;
  const total = sum(y.tons);
  return `<p class="tally"><b>${whole(y.basal)}</b> ft² of trunk an acre</p><div class="tallybar products" aria-hidden="true">${y.tons.map((t, i) => `<i class="p${i}" style="flex-grow:${t.toFixed(2)}"></i>`).join("")}<i class="p3" style="flex-grow:${Math.max(0.01, 175 - total).toFixed(2)}"></i></div><p class="tallykeys">${y.tons.map((t, i) => `<span class="p${i}"><b>${whole(t)} t</b> <small>${names[i]!.toLowerCase()}</small></span>`).join("")}</p><p class="crew${y.year >= remeasured.year ? " on" : ""}"><span>In 2025 a crew measured <b>${whole(remeasured.basal)}</b></span><span>The engine says <b>${whole(model)}</b></span></p>`;
}
