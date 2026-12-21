/** Scale tickets against the mill's statement. The totals agree and the lines do not. */
import { audit, statements, type Line, type Side } from "../model/audit";
import { change, dollars, tons } from "../model/money";
import { $, seg } from "./lib";
import { patch } from "./patch";

export type Which = keyof typeof statements;
const LABEL: Record<string, string> = { Sawlog: "sawlogs", ChipNSaw: "chip-n-saw", Pulpwood: "pulpwood" };
const side = (x: Side | null) =>
  x ? `<b>${dollars(x.gross)}</b><small>${tons(x.quantity)} tons of ${LABEL[x.product]}</small>` : `<b class="none">Nothing</b>`;

function why(l: Line): string {
  if (!l.accepted) return "No accepted ticket matches this credit.";
  if (!l.stated) return "Weighed and accepted, then left off the statement.";
  if (!l.difference) return "Agrees.";
  const c = l.causes!;
  if (l.difference < 0) return `The higher rate adds ${dollars(-c.rate)} and an arithmetic error adds ${dollars(-c.arithmetic)}.`;
  return `${dollars(c.product)} for calling sawlogs ${LABEL[l.stated.product]}, ${dollars(c.quantity)} for a missing ton, ${dollars(c.rate)} for a lower price.`;
}

export function view(which: Which) {
  const a = audit(statements[which]);
  const rows = a.lines.map((l) => {
    const d = l.accepted ? l.difference! : -l.stated!.gross;
    const kind = !d ? "ok" : !l.accepted ? "ghost" : d > 0 ? "short" : "high";
    return `<tr class="${kind}"><th scope="row">${l.ticket}</th><td data-l="You delivered">${side(l.accepted)}</td><td data-l="They credited">${side(l.stated)}</td><td class="diff" data-l="Difference"><b>${d ? change(-d) : "$0.00"}</b><i style="width:${(Math.abs(d) / 1155).toFixed(1)}%"></i></td><td class="why">${why(l)}</td></tr>`;
  });
  const said = a.exceptions
    ? `<b>Review a gross shortage of ${dollars(a.short)}.</b> An unmatched credit of ${dollars(a.unmatched)} and an excess credit of ${dollars(a.excess)} bring the total back to ${dollars(a.stated)}. The tool flags all ${a.exceptions} lines and exits with an error. Reconcile the tickets before settling.`
    : `<b>Every ticket is credited.</b> The corrected statement matches all ${a.lines.length} deliveries, and the tool passes it.`;
  return `<div class="totals"><p><span>Your tickets</span><b>${dollars(a.expected)}</b></p><p><span>Their statement</span><b>${dollars(a.stated)}</b></p><p class="gap"><span>Difference in totals</span><b>${dollars(a.expected - a.stated)}</b></p></div><table class="tickets"><thead><tr><th scope="col">Ticket</th><th scope="col">You delivered</th><th scope="col">They credited</th><th scope="col">Difference</th><th scope="col">What happened</th></tr></thead><tbody>${rows.join("")}</tbody></table><p class="answer">${said}</p>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const s = seg(root, "statement", (v) => patch(host, view(v as Which)));
  patch(host, view(s.value as Which));
}
