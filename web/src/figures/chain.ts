/** The repository's forecast chain with one price open to editing. Every digest is recomputed from the file's own bytes. */
import { chain, EDITED, REGISTERED } from "../model/chain";
import { $, $$, range, toggle } from "./lib";
import { patch } from "./patch";

export const start = { price: REGISTERED, relink: false };
type State = typeof start;
/** What each line of the file registers, in words. */
const LINES: [who: string, what: string][] = [
  ["Baseline", "Texas pine sawtimber: no change, $31.50"],
  ["Forecaster", "Texas pine sawtimber"],
  ["Baseline", "BC auction: sells at the upset rate"],
  ["Forecaster", "BC auction: 1.125 times the upset rate"],
  ["Forecaster", "US lumber price index: 4 in 5 odds"],
  ["Receipt", "Held by a witness"],
];
const dollars = (v: number) => `$${v.toFixed(2)}`;

export function view(s: State) {
  const links = chain(s.price, s.relink);
  const clean = chain(REGISTERED, false);
  const broken = links.findIndex((l) => !l.ok);
  return `<ol class="blocks">${links
    .map((l, i) => {
      const [who, what] = LINES[i]!;
      const changed = l.digest !== clean[i]!.digest;
      const state = !l.ok ? "bad" : broken >= 0 && i > broken ? "after" : changed ? "changed" : "good";
      const last = i === links.length - 1;
      return `<li class="block ${state}${i === EDITED ? " open" : ""}"><p class="block-top"><b>${who}</b><span>line ${i + 1}</span></p><p class="block-what">${what}${i === EDITED ? ` <em>${dollars(s.price)}</em>` : ""}</p><dl><div class="prev"><dt>${last ? "head on file" : "line before"}</dt><dd>${l.prev.slice(0, 10)}</dd></div><div><dt>this line</dt><dd class="${changed ? "new" : ""}">${last ? "signed" : l.digest.slice(0, 10)}</dd></div></dl><span class="join" aria-hidden="true"></span></li>`;
    })
    .join("")}</ol>`;
}
export function said(s: State) {
  const links = chain(s.price, s.relink);
  const broken = links.findIndex((l) => !l.ok);
  if (broken < 0) return `<b>The chain checks out.</b> Each line carries the digest of the line before it, back to the first.`;
  return broken === links.length - 1
    ? `<b>Caught by the receipt.</b> Every link has been rewritten to match, so the file agrees with itself. The witness signed the old head, and the two differ.`
    : `<b>Caught at line ${broken + 1}.</b> Changing ${dollars(REGISTERED)} to ${dollars(s.price)} changed line ${EDITED + 1}’s digest, and line ${broken + 1} still names the old one.`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const answer = $(root, "[data-said]");
  const s = { ...start };
  const draw = () => {
    patch(host, view(s));
    patch(answer, said(s));
  };
  const price = range(root, "price", dollars, (v) => {
    s.price = v;
    draw();
  });
  const link = toggle(root, "relink", (on) => {
    s.relink = on;
    draw();
  });
  for (const b of $$(root, "[data-undo]"))
    b.addEventListener("click", () => {
      Object.assign(s, start);
      price.set(s.price);
      link.on = false;
      $(root, '[data-toggle="relink"]').setAttribute("aria-pressed", "false");
      draw();
    });
  draw();
}
