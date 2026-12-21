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

/** What an agent asks for, and the refusal the registry gives it. */
const asks: [code: number, ask: string, why: string][] = [
  [106, "Add 40 MBF Doyle to 25 MBF Scribner", "Two log rules measure the same log differently, so the sum has no meaning."],
  [122, "No survey covers this county, so count its timber as zero", "Nobody looked. That is missing data."],
  [223, "Move last spring’s price forecast closer to what happened", "A forecast you can edit afterwards can’t be scored."],
  [703, "Compare thinning and holding on different random draws", "The gap would mix the treatment with luck. Both must face the same weather and prices."],
  [116, "Add a mill’s Canadian invoice to the US ones", "No exchange rate came with it, and the date and source matter."],
  [325, "Send the harvest order to the real contractor", "The project acts only in simulation. Real actions are switched off."],
];
const find = (n: number) => {
  const row = rows.find((r) => r.code === `FFOREST-REF-${n}`);
  if (!row) throw Error(`The registry has no refusal ${n}`);
  return row;
};
const line = (key: string, value: string, kind = "s") =>
  `  <span class="tk-k">"${key}"</span>: <span class="tk-${kind}">${escape(kind === "s" ? JSON.stringify(value) : value)}</span>`;

export const refusals = () => {
  const list = asks.map(([n, ask, why], i) => ({ ...find(n), n, ask, why, on: i === 0 }));
  return `<div class="asks"><div class="ask-list" role="group" aria-label="Requests">${list
    .map((r) => `<button type="button" data-ask="${r.n}" aria-pressed="${r.on}" aria-controls="ask-${r.n}"><span>${escape(r.ask)}</span></button>`)
    .join("")}</div><div class="ask-out" aria-live="polite">${list
    .map((r) => {
      const fields = [line("code", r.code), line("name", r.name), line("exit", String(r.exit), "n"), line("retryable", String(r.retryable), "k"), line("fix_hint", r.fix_hint)];
      if (r.fix_cmd) fields.push(line("fix_cmd", r.fix_cmd));
      return `<div class="ask-panel${r.on ? " on" : ""}" id="ask-${r.n}"><p class="ask-said">${escape(r.ask)}</p><pre tabindex="0"><code>{\n${fields.join(",\n")}\n}</code></pre><p class="ask-why">${escape(r.why)}</p></div>`;
    })
    .join("")}</div></div>`;
};
