/** Scale tickets against the mill's statement, joined by ribbons. The two stacks are the same height and hold different loads. */
import { audit, statements, type Line, type Side } from "../model/audit";
import { change, dollars, tons } from "../model/money";
import { $, onWidth, seg } from "./lib";
import { patch } from "./patch";

export type Which = keyof typeof statements;
const LABEL: Record<string, string> = { Sawlog: "sawlogs", ChipNSaw: "chip-n-saw", Pulpwood: "pulpwood" };
const TINT: Record<string, string> = { ok: "#6fd6a0", short: "#fb7185", missing: "#fb7185", high: "#fbbf24", ghost: "#b7a2fb" };
const kind = (l: Line) => (!l.accepted ? "ghost" : !l.stated ? "missing" : !l.difference ? "ok" : l.difference > 0 ? "short" : "high");

function why(l: Line): string {
  if (!l.accepted) return "No accepted ticket matches this credit.";
  if (!l.stated) return "Weighed and accepted, then left off the statement.";
  if (!l.difference) return "Agrees to the cent.";
  const c = l.causes!;
  if (l.difference < 0) return `A higher rate adds ${dollars(-c.rate)} and an arithmetic error adds ${dollars(-c.arithmetic)}.`;
  return `${dollars(c.product)} for calling sawlogs ${LABEL[l.stated.product]}, ${dollars(c.quantity)} for a missing ton, ${dollars(c.rate)} for a lower price.`;
}

export function ribbons(which: Which, w: number) {
  const a = audit(statements[which]);
  const small = w < 600;
  const tall = small ? 440 : 470;
  const box = small ? 116 : 236;
  const gap = 8;
  const y0 = 46;
  const scale = (tall - y0 - 8 - gap * 4) / a.expected;
  const n = (v: number) => v.toFixed(1);
  const [x0, x1] = [box, w - box];
  const left = { y: y0 };
  const right = { y: y0 };
  const place = (at: { y: number }, side: Side | null) => {
    if (!side) return null;
    const span = { y: at.y, h: side.gross * scale };
    at.y += span.h + gap;
    return span;
  };
  const card = (x: number, span: { y: number; h: number }, side: Side, ticket: string, k: string, end: boolean) => {
    const tx = end ? x + box - 14 : x + 14;
    const anchor = end ? "end" : "start";
    const mid = span.y + span.h / 2;
    return `<g class="slip" style="--k:${TINT[k]}"><rect x="${n(x)}" y="${n(span.y)}" width="${box}" height="${n(span.h)}" rx="9"/><text class="tw" x="${n(tx)}" y="${n(mid - (small ? 1 : 3))}" text-anchor="${anchor}">${ticket}${small ? "" : ` · ${dollars(side.gross)}`}</text><text class="tm" x="${n(tx)}" y="${n(mid + 15)}" text-anchor="${anchor}">${small ? dollars(side.gross, 0) : `${tons(side.quantity)} tons of ${LABEL[side.product]}`}</text></g>`;
  };
  const bands: string[] = [];
  const cards: string[] = [];
  const tags: string[] = [];
  for (const l of a.lines) {
    const k = kind(l);
    const from = place(left, l.accepted);
    const to = place(right, l.stated);
    const mx = (x0 + x1) / 2;
    if (from) cards.push(card(0, from, l.accepted!, l.ticket, k, false));
    if (to) cards.push(card(x1, to, l.stated!, l.ticket, k, true));
    if (from && to) {
      const c = (x0 + x1) / 2;
      bands.push(
        `<path class="band" style="--k:${TINT[k]}" d="M${n(x0)} ${n(from.y)}C${n(c)} ${n(from.y)} ${n(c)} ${n(to.y)} ${n(x1)} ${n(to.y)}V${n(to.y + to.h)}C${n(c)} ${n(to.y + to.h)} ${n(c)} ${n(from.y + from.h)} ${n(x0)} ${n(from.y + from.h)}Z"/>`,
      );
      if (l.difference) tags.push(tag(mx, (from.y + to.y) / 2 + (from.h + to.h) / 4, change(-l.difference), k));
    } else if (from) {
      const tip = x0 + (x1 - x0) * 0.46;
      bands.push(`<path class="band" style="--k:${TINT[k]}" d="M${n(x0)} ${n(from.y)}L${n(tip)} ${n(from.y + from.h / 2)}L${n(x0)} ${n(from.y + from.h)}Z"/>`);
      tags.push(tag(tip, from.y + from.h / 2, `−${dollars(l.accepted!.gross)}`, k));
    } else if (to) {
      const tip = x1 - (x1 - x0) * 0.46;
      bands.push(`<path class="band" style="--k:${TINT[k]}" d="M${n(x1)} ${n(to.y)}L${n(tip)} ${n(to.y + to.h / 2)}L${n(x1)} ${n(to.y + to.h)}Z"/>`);
      tags.push(tag(tip, to.y + to.h / 2, `+${dollars(l.stated!.gross)}`, k));
    }
  }
  function tag(x: number, y: number, text: string, k: string) {
    const wide = text.length * (small ? 6.7 : 7.7) + 18;
    return `<g class="tag2" style="--k:${TINT[k]}"><rect x="${n(x - wide / 2)}" y="${n(y - 13)}" width="${n(wide)}" height="26" rx="13"/><text class="tw" x="${n(x)}" y="${n(y + 4.5)}" text-anchor="middle">${text}</text></g>`;
  }
  return `<svg class="chart ribbonmap" viewBox="0 0 ${w} ${tall}" height="${tall}" role="img" aria-label="${a.exceptions ? `${a.exceptions} of ${a.lines.length} lines disagree, and both totals are ${dollars(a.stated)}` : "Every line agrees"}"><text class="tm" x="0" y="13">Your tickets</text><text class="ts" x="0" y="32">${dollars(a.expected)}</text><text class="tm" x="${w}" y="13" text-anchor="end">Their statement</text><text class="ts" x="${w}" y="32" text-anchor="end">${dollars(a.stated)}</text>${bands.join("")}${cards.join("")}${tags.join("")}</svg>`;
}

export function said(which: Which) {
  const a = audit(statements[which]);
  return a.exceptions
    ? `<b>Review a gross shortage of ${dollars(a.short)}.</b> An unmatched credit of ${dollars(a.unmatched)} and an excess credit of ${dollars(a.excess)} bring the total back to ${dollars(a.stated)}. The tool flags all ${a.exceptions} lines and exits with an error.`
    : `<b>Every ticket is credited.</b> The corrected statement matches all ${a.lines.length} deliveries, and the tool passes it.`;
}
/** What happened to each ticket, worst first. */
export function causes(which: Which) {
  const a = audit(statements[which]);
  const size = (l: Line) => Math.abs(l.accepted ? l.difference! : l.stated!.gross);
  return `<ul class="causes">${[...a.lines]
    .sort((x, y) => size(y) - size(x))
    .map((l) => `<li style="--k:${TINT[kind(l)]}"><b>${l.ticket}</b><span>${why(l)}</span></li>`)
    .join("")}</ul>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const answer = $(root, "[data-said]");
  const list = $(root, "[data-causes]");
  let which: Which = "original";
  let width = 860;
  const draw = () => {
    patch(host, ribbons(which, width));
    patch(answer, said(which));
    patch(list, causes(which));
  };
  seg(root, "statement", (v) => {
    which = v as Which;
    draw();
  });
  onWidth(host, (w) => {
    width = w;
    draw();
  });
}
