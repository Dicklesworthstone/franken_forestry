/** The same acre, read by four people with different jobs. Each number is arithmetic on one year of src/model/stand.ts. */
import type { Year } from "./stand";

export const ROLES = [
  ["owner", "Landowner"],
  ["logger", "Logger"],
  ["forester", "Forester"],
  ["agent", "AI agent"],
] as const;
export type Role = (typeof ROLES)[number][0];
const whole = (v: number) => Math.round(v).toLocaleString("en-US");

/** `first` is the opening year of the same run, for the growth since then. */
export function read(role: Role, y: Year, first: Year): [label: string, value: string][] {
  const each = y.trees && y.dbh ? y.volume / y.trees : 0;
  const basal = 0.005454154 * y.dbh * y.dbh * y.trees;
  const grew = `${whole(y.volume + y.removed - first.volume)} ft³`;
  switch (role) {
    case "owner":
      return [["Standing wood", `${whole(y.volume)} ft³`], ["Grown since 2026", grew], ["Cut so far", `${whole(y.removed)} ft³`]];
    case "logger":
      return [["Trees to fell", whole(y.trees)], ["Wood in each", `${each.toFixed(1)} ft³`], ["Trunk width", `${y.dbh.toFixed(1)} in`]];
    case "forester":
      return [
        ["Basal area", `${basal.toFixed(0)} ft²`],
        ["Stand density index", whole(y.trees * (y.dbh / 10) ** 1.605)],
        ["Between trees", y.trees ? `${Math.sqrt(43_560 / y.trees).toFixed(1)} ft` : "bare"],
      ];
    case "agent":
      return [["stand_volume", `${whole(y.volume)}, simulated`], ["growth_rates", "assumed"], ["may_act", "in simulation"]];
  }
}
