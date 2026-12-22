/** Rows of the project's own refusal registry, read when the site is built so that the page quotes it exactly. */
import { readFileSync } from "node:fs";
import { join } from "node:path";

interface Row {
  code: string;
  name: string;
  exit: number;
  retryable: boolean;
  fix_hint: string;
  fix_cmd?: string;
  retired_by: string[];
}
const read = (file: string) =>
  Bun.TOML.parse(readFileSync(join(import.meta.dir, "../../registries", file), "utf8")) as Record<string, Row[]>;
// A retired code stays in the registry so that nobody reuses it. It is not a refusal any more.
const rows = read("refusals.toml").refusal!.filter((r) => !r.retired_by.length && !r.name.startsWith("Retired"));
/** How many refusals and commands the registries list today, and how many refusals have a written fix. */
export const counts = { refusals: rows.length, fixes: rows.filter((r) => r.fix_hint).length, commands: read("verbs.toml").verb!.length };

/** A code's row, for the figures that show what a refusal carries. */
export function entry(code: number) {
  const row = rows.find((r) => r.code === `FFOREST-REF-${code}`);
  if (!row) throw new Error(`The engine gave refusal ${code}, which the registry does not list.`);
  return { name: row.name, exit: row.exit, retryable: row.retryable };
}

/** The registry's number blocks, with a name for what most of each block is about. */
const BLOCKS: [name: string, colour: string][] = [
  ["Units, money and wood", "#ee9f5f"],
  ["Forecasts and data", "#6cc8f7"],
  ["Authority", "#fb7185"],
  ["Law and claims", "#e6cf6c"],
  ["Books and builds", "#8fd0c4"],
  ["The gym", "#b7a2fb"],
  ["Growth and inference", "#6fd6a0"],
];
export const families = BLOCKS.map(([name, colour], i) => ({
  code: String(i + 1),
  name,
  colour,
  rows: rows.filter((r) => r.code.slice(-3).startsWith(String(i + 1))).map((r) => ({ ...r, short: r.name.split(/[:;(,]/)[0]!.trim() })),
}));
