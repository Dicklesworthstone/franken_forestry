/** Rows of the project's own refusal registry, read when the site is built so that the page quotes it exactly. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { escape } from "./html";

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

function lookup(code: number) {
  const row = rows.find((r) => r.code === `FFOREST-REF-${code}`);
  if (!row) throw new Error(`The registry has no active refusal ${code}.`);
  return row;
}

/** A code's row, for the figures that show what a refusal carries. */
export function entry(code: number) {
  const row = lookup(code);
  return { name: row.name, exit: row.exit, retryable: row.retryable };
}

/** Examples from the registry, separate from the mistakes the browser can run. */
const asks: [code: number, request: string, reason: string][] = [
  [106, "Add 40 MBF Doyle to 25 MBF Scribner", "The two log rules give different volumes for the same log. Convert to one rule first."],
  [122, "Count an unsurveyed county as having zero timber", "A missing survey tells us nothing about how much timber grows there."],
  [223, "Revise last spring’s price forecast after the sale", "Scoring depends on the prediction recorded before the outcome was known."],
  [703, "Give thinning and holding different weather draws", "To isolate the choice, both plans must face the same weather and prices."],
  [116, "Add a Canadian dollar invoice to the US dollar bills", "The conversion needs an exchange rate, its date and its source."],
  [325, "Send the harvest order to a real contractor", "A decision in the simulator gives no authority to hire a crew."],
];

export function examples() {
  return `<ul class="requests">${asks.map(([n, request, reason]) => {
    const { code, name, exit, retryable, fix_hint, fix_cmd } = lookup(n);
    const record = JSON.stringify({ code, name, exit, retryable, fix_hint, fix_cmd }, null, 2);
    return `<li id="ask-${n}"><details><summary><code>${escape(code)}</code><span><b>${escape(request)}</b>${escape(reason)}</span></summary><pre><code>${escape(record)}</code></pre></details></li>`;
  }).join("")}</ul>`;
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
