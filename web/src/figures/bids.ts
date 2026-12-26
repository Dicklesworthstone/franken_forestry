/** Three bids on one tract: the seller's cash day by day, and what each bid leaves. */
import { dollars } from "../model/money";
import { bids, cashPaths, compare, finance, firstLump, type Bids, type Path } from "../model/sale";
import { $, onWidth, range, room, stored, toggle } from "./lib";
import { patch } from "./patch";

export interface State {
  cash: number;
  offer: number;
  loan: boolean;
}
export const start: State = { cash: 15_000_000, offer: 11_000_000, loan: false };
export const COLOUR: Record<string, string> = { Ridge: "#c3e069", Oak: "#e4b45c", Creek: "#6fd6a0" };
const FORM: Record<string, string> = { Ridge: "Delivered logs", Oak: "One lump sum", Creek: "Paid as it’s cut" };
const LOW = 6_000_000;
const HIGH = 16_000_000;
const at = (cents: number) => `${(((cents - LOW) / (HIGH - LOW)) * 100).toFixed(2)}%`;

/** The three bids as the visitor has set them, with a loan where one is allowed and needed. */
function offers(s: State) {
  const all: Bids = { ...bids, Oak: { ...bids.Oak!, lump: s.offer } };
  const list = compare(all, s.cash).rows.map((r) => {
    const credit = s.loan && r.gap ? finance(all, r.bid, s.cash) : null;
    return {
      ...r,
      credit,
      open: !r.gap || !!credit,
      average: credit ? credit.mean : r.mean,
      floor: credit ? credit.worst : r.worst,
      paths: credit ? credit.paths : cashPaths(all, r.bid, s.cash),
    };
  });
  const open = list.filter((o) => o.open).sort((a, b) => b.average - a.average);
  return { all, list, open, win: open[0]! };
}

/** The seller's cash from signing to the last payment. */
export function days(s: State, width: number) {
  const { list, win } = offers(s);
  const small = width < 600;
  const h = small ? 330 : 390;
  const from = small ? -14 : -23;
  const to = 92;
  const b = h - 28;
  const x = (d: number) => ((d - from) / (to - from)) * width;
  const top = 32_500_000;
  const low = -4_600_000;
  const y = (c: number) => 8 + ((top - c) / (top - low)) * (b - 8);
  const n = (v: number) => v.toFixed(1);
  /** Cash holds still between payments, so the line moves in steps. */
  const step = (path: Path) => {
    let d = `M${n(x(0))} ${n(y(s.cash))}`;
    for (const [day, held] of path) d += `H${n(x(day))}V${n(y(held))}`;
    return `${d}H${n(width)}`;
  };
  const band = (a: Path, c: Path) => {
    const back = [...c].reverse();
    let d = `${step(a)}V${n(y(back[0]![1]))}`;
    back.forEach(([day], i) => (d += `H${n(x(day))}V${n(y(back[i + 1]?.[1] ?? s.cash))}`));
    return `${d}Z`;
  };
  const grid = [0, 10_000_000, 20_000_000, 30_000_000].map(
    (v) =>
      `<path class="grid${v ? "" : " zero"}" d="M0 ${n(y(v))}H${width}"/><text class="t" x="${width}" y="${n(y(v) - 5)}" text-anchor="end">${dollars(v, 0)}</text>`,
  );
  const ticks = [0, 30, 45, 75].map(
    (d) =>
      `<path class="day" d="M${n(x(d))} 8V${b}"/><text class="t" x="${n(x(d))}" y="${h - 8}" text-anchor="middle">${d ? `day ${d}` : small ? "signing" : "you sign"}</text>`,
  );
  const drawn = [...list]
    .sort((a, z) => Number(a === win) - Number(z === win))
    .map(
      (o) =>
        `<g class="run${o === win ? " win" : ""}${o.open ? "" : " shut"}" style="--k:${COLOUR[o.bid]}"><path class="band" d="${band(o.paths.High!, o.paths.Low!)}"/><path class="path" d="${step(o.paths.Base!)}"/></g>`,
    );
  const say = (text: string, bid: string, px: number, py: number, end = false) =>
    `<text class="say" style="--k:${COLOUR[bid]}" x="${n(px)}" y="${n(py)}" text-anchor="${end ? "end" : "start"}">${text}</text>`;
  const of = (bid: string) => list.find((o) => o.bid === bid)!;
  const ridge = of("Ridge");
  const trough = ridge.paths.Base![0]![1];
  const notes = [
    say(small ? "Oak pays now" : "Oak pays when you sign", "Oak", x(0) + 8, y(of("Oak").paths.Base!.at(-1)![1]) - 10),
    say(small ? "Creek" : "Creek pays on day 45", "Creek", x(45) - 8, y(of("Creek").paths.Base![0]![1]) - 12, true),
    say(small ? "Ridge, day 75" : "Ridge pays 97.5% on day 75", "Ridge", x(75) - 8, y(11_500_000), true),
    say(
      ridge.open ? (small ? "Ridge: you pay the crew" : "Ridge: you pay the loggers and truckers first") : `Ridge: ${dollars(ridge.gap, 0)} short`,
      "Ridge",
      x(0) + 8,
      y(Math.max(trough, 0)) - 8,
    ),
  ];
  return `<svg class="chart cashmap" viewBox="0 0 ${width} ${h}" height="${h}" role="img" aria-label="Your cash from signing to day 90 under each of the three bids"><rect class="under" x="0" y="${n(y(0))}" width="${width}" height="${n(b - y(0))}"/>${ticks.join("")}${grid.join("")}${drawn.join("")}<path class="cash" d="M0 ${n(y(s.cash))}H${n(x(0))}"/><circle class="cashdot" cx="${n(x(0))}" cy="${n(y(s.cash))}" r="5"/>${small ? "" : `<text class="tm" x="0" y="${n(y(s.cash) - 26)}">You start with</text>`}<text class="tw" x="0" y="${n(y(s.cash) - 10)}">${small ? `$${Math.round(s.cash / 100_000)}k` : dollars(s.cash, 0)}</text><text class="t" x="0" y="${n(y(0) + 17)}">out of cash</text>${notes.join("")}</svg>`;
}

/** What each bid leaves, from the light stand to the heavy one. */
export function view(s: State) {
  const { list, win } = offers(s);
  const rows = [...list]
    .sort((a, b) => Number(b.open) - Number(a.open) || b.average - a.average)
    .map((o) => {
      const each = Object.values(o.flows).map((f) => f.net);
      const cash = o.credit ? `Borrows ${dollars(o.credit.draw, 0)}` : o.gap ? `${dollars(o.gap, 0)} short` : `${dollars(o.peak, 0)} up front`;
      const ticks = each.map((v) => `<i class="tick" style="left:${at(v)}"></i>`).join("");
      return `<li class="bid${o === win ? " win" : ""}${o.open ? "" : " shut"}" style="--k:${COLOUR[o.bid]}"><p class="bid-name"><b>${o.bid}</b><span>${FORM[o.bid]}</span></p><div class="bid-track"><i class="span" style="left:${at(Math.min(...each))};right:calc(100% - ${at(Math.max(...each))})"></i>${ticks}<i class="dot" style="left:${at(o.average)}"></i><b class="bid-value" style="left:${at(o.average)}">${dollars(o.average)}</b></div><p class="bid-cash">${cash}</p></li>`;
    });
  return `<p class="bid-head"><span class="micro">What you keep</span><span>Light stand to heavy stand. The dot is the average.</span></p><ul class="bidlist">${rows.join("")}</ul>`;
}

function words(s: State) {
  const { all, list, open, win } = offers(s);
  const next = open[1];
  const rivals = open.filter((o) => o.bid !== "Oak").map((o) => (o.credit ? o.credit.weighted : o.weighted));
  const needed = rivals.length ? firstLump(all, "Oak", Math.max(...rivals)) : null;
  const lost = list.filter((o) => !o.open && o.mean > win.average)[0];
  const out = [
    `<b>Take ${win.bid}.</b> It leaves ${dollars(win.average)}${win.floor === win.average ? "" : " on average"}${next ? `, ${dollars(win.average - next.average)} more than ${next.bid}` : ""}.`,
  ];
  if (win.credit) out.push(`That is after ${dollars(win.mean - win.credit.mean)} in loan costs.`);
  if (lost) out.push(`${lost.bid} would leave more, but you are ${dollars(lost.gap)} short of what it takes to cut the timber.`);
  if (needed !== null) out.push(win.bid === "Oak" ? `Oak stays ahead down to an offer of ${dollars(needed)}.` : `Oak would have to offer ${dollars(needed)} to win.`);
  return out.join(" ");
}
/** The answer, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (s: State) => `<span>${words(s)}</span>`;
/** The answer at every cash, offer and loan the controls give. */
export const answers = () =>
  [false, true].flatMap((loan) =>
    Array.from({ length: 61 }, (_, c) => Array.from({ length: 31 }, (_, o) => said({ cash: (100 + c) * 100_000, offer: (100 + o) * 100_000, loan }))).flat(),
  );

export default function (root: HTMLElement) {
  const chart = $(root, "[data-days]");
  const host = $(root, "[data-host]");
  const answer = $(root, "[data-said]");
  const s = { ...start };
  let width = 800;
  const draw = () => {
    patch(chart, days(s, width));
    patch(host, view(s));
    patch(answer, said(s));
  };
  // The answer keeps the room of the tallest it can give, so that moving the cash or the offer does not move the page.
  room(answer, stored(answer));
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
  onWidth(chart, (w) => {
    width = w;
    draw();
  });
}
