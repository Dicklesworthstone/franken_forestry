/** Seven mistakes a person or an agent could make. Each button makes the call for real, and the engine turns it down. */
import { run } from "../engine/client";
import { attempt } from "../engine/jobs";
import { escape } from "../html";
import { $, $$, spent } from "./lib";
import { patch } from "./patch";

/** What is asked, the call as an agent would write it, and why the answer has to be no. */
export const TRIES: { ask: string; call: string; why: string }[] = [
  { ask: "Add 1,000 feet Doyle to 1,000 feet Scribner", call: "doyle(1000).checked_add(scribner(1000))", why: "Two log rules give the same log different sizes. Their sum means nothing, and a bid built on it is wrong." },
  { ask: "Turn log scale into cubic feet", call: "doyle(1000).to_physical()", why: "The ratio changes with log size and mill. A fixed factor would make up wood." },
  { ask: "Add 25 tons to 9 cords", call: "green_tons(25).checked_add(cords(9))", why: "A cord’s weight depends on species and moisture. Until someone supplies them there is no total." },
  { ask: "Clear-cut and never replant", call: "check([plant, thin(16), harvest(28)])", why: "The rules on this tract want the next stand named before the last one is cut." },
  { ask: "Clear-cut at age eight", call: "check([plant, harvest(8), plant(9)])", why: "That is below the youngest legal harvest age, so no search may even price it." },
  { ask: "Forget the tops and limbs", call: "check([plant, harvest(28, waste: none), plant(29)])", why: "Slash left lying feeds fire and beetles, so a plan has to say where it goes." },
  { ask: "Race one plan too many", call: "expand_grammar(4097 plans)", why: "Past 4,096 the promise about lucky winners no longer holds, so the search will not start." },
];
export interface Said {
  code: number;
  what: string;
  fix: string;
}
/** What the refusal registry says about a code. */
export interface Entry {
  name: string;
  exit: number;
  retryable: boolean;
}
/** The engine's answer, with the registry's row for it. */
export function reply(i: number, r: Said, entry: Entry, took = "") {
  const t = TRIES[i]!;
  // Some answers carry only the refusal's name, which the header already shows.
  const what = /\s/.test(r.what.trim()) ? `<p class="no-what">${escape(sentence(r.what))}</p>` : "";
  const cells = [["Name", entry.name], ["Exit code", String(entry.exit)], ["Same call again", entry.retryable ? "may work" : "refused again"]];
  return `<pre tabindex="0"><code><span class="tk-p">›</span> ${escape(t.call).replace(/\.(?=[a-z])/g, "<wbr>.")}</code></pre><p class="no"><span>Refused</span><b>FFOREST-REF-${r.code}</b><em>${took}</em></p><dl class="no-row">${cells.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>${what}<p class="no-fix"><b>What to do</b>${escape(sentence(plain(r.fix)))}</p><p class="no-why">${t.why}</p>`;
}
/** The registry's advice without its references to the plan and to repair commands, which mean nothing here. */
const plain = (s: string) =>
  s.replace(/\s*\((?:[A-Z]+-)+[\w, -]*\)/g, "").replace(/ Supply held IDs for .*$/, "").replace(/ before running ADR-\S+ search/, "");
/** The registry's wording, started with a capital and closed with a full stop. */
const sentence = (s: string) => {
  const t = s.trim();
  return t ? t[0]!.toUpperCase() + t.slice(1) + (/[.!?`]$/.test(t) ? "" : ".") : "";
};
export const buttons = (entries: Entry[], on = 0) =>
  TRIES.map((t, i) => {
    const e = entries[i]!;
    return `<button type="button" data-try="${i}" data-name="${e.name}" data-exit="${e.exit}" data-again="${e.retryable}" aria-pressed="${i === on}"><span>${t.ask}</span></button>`;
  }).join("");

export default async function (root: HTMLElement) {
  const out = $(root, "[data-reply]");
  const list = $$<HTMLButtonElement>(root, "[data-try]");
  const ask = async (i: number) => {
    for (const b of list) b.setAttribute("aria-pressed", String(Number(b.dataset.try) === i));
    const { value, took } = await run(attempt(i));
    out.classList.remove("hit");
    const { name = "", exit = "", again } = list[i]!.dataset;
    patch(out, reply(i, value, { name, exit: Number(exit), retryable: again === "true" }, `answered in ${spent(took)}`));
    root.dataset.code = String(value.code);
    // Restarts the short shake that marks a refusal.
    void out.offsetWidth;
    out.classList.add("hit");
  };
  for (const b of list) b.addEventListener("click", () => void ask(Number(b.dataset.try)));
}
