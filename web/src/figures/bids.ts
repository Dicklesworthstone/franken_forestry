/** Three bids on one tract, funded from the seller's cash. */
import { dollars } from "../model/money";
import { bids, compare, finance, firstLump, type Bids } from "../model/sale";
import { $, range, toggle } from "./lib";
import { patch } from "./patch";

export interface State {
  cash: number;
  offer: number;
  loan: boolean;
}
export const start: State = { cash: 15_000_000, offer: 11_000_000, loan: false };
const FORM: Record<string, string> = {
  Ridge: "Delivered logs: you pay to cut and haul",
  Oak: "One lump sum",
  Creek: "Paid as the timber is cut",
};
const LOW = 6_000_000;
const HIGH = 16_000_000;
const at = (cents: number) => `${(((cents - LOW) / (HIGH - LOW)) * 100).toFixed(2)}%`;

export function view(s: State) {
  const all: Bids = { ...bids, Oak: { ...bids.Oak!, lump: s.offer } };
  const offers = compare(all, s.cash).rows.map((r) => {
    const credit = s.loan && r.gap ? finance(all, r.bid, s.cash) : null;
    return {
      ...r,
      credit,
      open: !r.gap || !!credit,
      average: credit ? credit.mean : r.mean,
      floor: credit ? credit.worst : r.worst,
    };
  });
  const open = offers.filter((o) => o.open).sort((a, b) => b.average - a.average);
  const win = open[0]!;
  const next = open[1];
  const rivals = open.filter((o) => o.bid !== "Oak").map((o) => (o.credit ? o.credit.weighted : o.weighted));
  const needed = rivals.length ? firstLump(all, "Oak", Math.max(...rivals)) : null;
  const lost = offers.filter((o) => !o.open && o.mean > win.average)[0];

  const rows = offers.map((o) => {
    const each = Object.values(o.flows).map((f) => f.net);
    const cash = o.credit
      ? `Borrows ${dollars(o.credit.draw)} on the ${o.credit.line} line`
      : o.gap
        ? `Needs ${dollars(o.gap)} more cash`
        : `${dollars(o.peak)} up front`;
    const ticks = each.map((n) => `<i class="tick" style="left:${at(n)}"></i>`).join("");
    return `<li class="bid${o === win ? " win" : ""}${o.open ? "" : " shut"}"><p class="bid-name"><b>${o.bid}</b><span>${FORM[o.bid]}</span></p><div class="bid-track"><i class="span" style="left:${at(Math.min(...each))};right:calc(100% - ${at(Math.max(...each))})"></i>${ticks}<i class="dot" style="left:${at(o.average)}"></i><b class="bid-value" style="left:${at(o.average)}">${dollars(o.average)}</b></div><p class="bid-cash">${cash}</p></li>`;
  });
  const said = [
    `<b>Take ${win.bid}.</b> It leaves ${dollars(win.average)}${win.floor === win.average ? "" : " on average"}${next ? `, ${dollars(win.average - next.average)} more than ${next.bid}` : ""}.`,
    win.floor === win.average ? "You get the same amount whatever the volume turns out to be." : `If the stand turns out light, it leaves ${dollars(win.floor)}.`,
  ];
  if (win.credit) said.push(`That is after ${dollars(win.mean - win.credit.mean)} in loan costs.`);
  if (lost) said.push(`${lost.bid} would leave more, but you are ${dollars(lost.gap)} short of what it takes to cut the timber.`);
  if (needed !== null)
    said.push(win.bid === "Oak" ? `Oak stays ahead down to an offer of ${dollars(needed)}.` : `Oak would have to offer ${dollars(needed)} to win.`);
  return `<ul class="bidlist">${rows.join("")}</ul><p class="bid-axis" aria-hidden="true"><span>$60,000</span><span>$110,000</span><span>$160,000</span></p><p class="answer">${said.join(" ")}</p>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const s = { ...start };
  const draw = () => patch(host, view(s));
  range(root, "cash", (v) => dollars(v * 100, 0), (v) => {
    s.cash = v * 100;
    draw();
  });
  range(root, "offer", (v) => dollars(v * 100, 0), (v) => {
    s.offer = v * 100;
    draw();
  });
  toggle(root, "loan", (on) => {
    s.loan = on;
    draw();
  });
  draw();
}
