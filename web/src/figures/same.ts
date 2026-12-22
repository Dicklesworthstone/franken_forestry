/**
 * The same acre grown here and on the machine that built this page, compared by the 256-bit digest the engine takes of
 * every tree in the closing stand. Beside it, the engine's exact land value.
 */
import growth from "../../wasm/data/growth.json";
import { latest, run } from "../engine/client";
import { grow, land, type Tree } from "../engine/jobs";
import { $, fmt, range, seen, spent } from "./lib";
import { patch } from "./patch";

const plot = growth.plots[0]!;
export const acre = grow(2020, 30, plot.trees.map((t) => t.slice(0, 4)) as unknown as Tree[], [{ year: 2026, leave: 80 }]);

/** The digest as eight rows of eight hex digits, each group given a colour of its own so a change would show. */
export function print(digest: string, match?: string) {
  const hex = digest.replace(/^.*:/, "").slice(0, 64);
  const other = match?.replace(/^.*:/, "").slice(0, 64);
  const groups = hex.match(/.{8}/g) ?? [];
  return groups
    .map((g, i) => {
      const hue = parseInt(g.slice(0, 4), 16) % 360;
      return `<span class="${other === undefined ? "" : other.slice(i * 8, i * 8 + 8) === g ? "same" : "differs"}" style="--h:${hue};--d:${i * 70}ms">${g}</span>`;
    })
    .join("");
}

export interface Bare {
  plant: number;
  sale: number;
  years: number;
  rate: number;
}
export const start: Bare = { plant: 300, sale: 2150, years: 28, rate: 5 };
export const bare = (b: Bare) => land(b.years, Math.round(b.rate * 100), [[0, -b.plant * 100], [b.years, b.sale * 100]]);
export const worth = (r: { cents: number; bits: [number, number] }) => {
  const v = r.cents / 100;
  return `<p class="bareland"><b>${v < 0 ? "−" : ""}$${fmt(Math.abs(v), 2)}</b><span>an acre of bare land, planted and cut for ever</span></p><p class="bits">Worked out as one exact fraction, with ${fmt(r.bits[0])} binary digits over ${fmt(r.bits[1])}, and rounded once, at the last cent.</p>`;
};

export default async function (root: HTMLElement) {
  const here = $(root, "[data-here]");
  const verdict = $(root, "[data-verdict]");
  const out = $(root, "[data-land]");
  const built = root.querySelector<HTMLElement>("[data-built]")!.dataset.built!;
  const b = { ...start };
  const go = latest((at: Bare) => run(bare(at)), ({ value }) => patch(out, worth(value)));
  const set = (key: keyof Bare) => (v: number) => {
    b[key] = v;
    go({ ...b });
  };
  range(root, "plant", (v) => `$${v}`, set("plant"));
  range(root, "sale", (v) => `$${fmt(v)}`, set("sale"));
  range(root, "years", (v) => `${v} years`, set("years"));
  range(root, "rate", (v) => `${v}%`, set("rate"));
  go({ ...b });

  const { value, took } = await run(acre);
  seen(here, () => {
    here.classList.add("go");
    patch(here, print(value.digest, built));
    const same = value.digest === built;
    root.dataset.same = String(same);
    patch(
      verdict,
      same
        ? `<b>Identical, to the last bit.</b> Your browser just grew ${value.count} trees for 30 years in ${spent(took)} and got the answer our build machine did.`
        : "<b>These differ.</b> Reload the page to fetch the matching engine.",
    );
  });
}
