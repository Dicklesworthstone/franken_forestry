/** What a volume check is worth before the bid is chosen, as a decision tree and as a line that crosses zero. */
import { change, dollars } from "../model/money";
import { bids, information } from "../model/sale";
import { COLOUR } from "./bids";
import { $, clamp, onWidth, range, room, stored } from "./lib";
import { patch } from "./patch";

const CASH = 15_000_000;
export const start = 125_000;
const TOP = 900_000;
const know = (fee: number) => information(bids, CASH, fee)!;

/** Two choices on the left, what can happen in the middle, and what each path leaves on the right. */
export function tree(fee: number, w: number) {
  const i = know(fee);
  const light = i.choices!.Light!;
  const stocked = i.choices!.Stocked!;
  const small = w < 560;
  const h = small ? 330 : 350;
  const box = small ? 112 : 178;
  const right = w - box;
  const mid = small ? w * 0.36 : w * 0.42;
  const rows = [58, 188, 292] as const;
  const n = (v: number) => v.toFixed(1);
  const bend = (x0: number, y0: number, x1: number, y1: number, width: number, colour: string) =>
    `<path class="limb" style="--k:${colour}" stroke-width="${n(width)}" d="M${n(x0)} ${n(y0)}C${n((x0 + x1) / 2)} ${n(y0)} ${n((x0 + x1) / 2)} ${n(y1)} ${n(x1)} ${n(y1)}"/>`;
  const leaf = (y: number, bid: string, cents: number, note = "") =>
    `<g class="leaf" style="--k:${COLOUR[bid]}"><rect x="${n(right)}" y="${y - 27}" width="${box - 1}" height="54" rx="13"/><circle cx="${n(right + 17)}" cy="${y - 7}" r="4.5"/><text class="ts" x="${n(right + 28)}" y="${y - 2.5}">${bid}</text><text class="tw" x="${n(right + 14)}" y="${y + 16}">${dollars(cents, small ? 0 : 2)}</text>${note && !small ? `<text class="t" x="${n(right + box - 12)}" y="${y - 3}" text-anchor="end">${note}</text>` : ""}</g>`;
  const y0 = 150;
  const gate = 240;
  const [a, b] = [light.probability / 100, stocked.probability / 100];
  return `<svg class="chart treemap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Sign today and take ${i.without.bid}, or check first and take ${light.bid} if the stand is light and ${stocked.bid} if it is not">
${bend(26, y0, right, rows[0], 13, "#8b9684")}${bend(26, y0, mid, gate, 13, "#c3e069")}${bend(mid, gate, right, rows[1], 13 * (a / 100) + 1, "#c3e069")}${bend(mid, gate, right, rows[2], 13 * (b / 100) + 1, "#c3e069")}
<rect class="you" x="4" y="${y0 - 22}" width="44" height="44" rx="11"/><text class="ts" x="26" y="${y0 + 4.5}" text-anchor="middle">You</text>
<text class="ts" x="${small ? 6 : 58}" y="${small ? 76 : 70}">Sign today</text>
<text class="ts" x="${small ? 6 : 58}" y="${gate + 38}">Check first</text><text class="tw amber" x="${small ? 6 : 58}" y="${gate + 56}">−${dollars(fee, 0)}</text>
<circle class="lens" cx="${n(mid)}" cy="${gate}" r="17"/><path class="lensline" d="M${n(mid - 7)} ${gate + 1}l5 5 9-10"/>
<text class="tm" x="${n(mid + 26)}" y="${rows[1] - (small ? 6 : 10)}">${a}% light</text><text class="tm" x="${n(mid + 26)}" y="${rows[2] + 24}">${b}% ${small ? "good" : "well stocked"}</text>
${leaf(rows[0], i.without.bid, i.without.mean, "average")}${leaf(rows[1], light.bid, light.mean)}${leaf(rows[2], stocked.bid, stocked.mean, "average")}</svg>`;
}

/** The gain from checking, at every fee. */
export function gains(fee: number, w: number) {
  const h = 196;
  const l = 6;
  const { ceiling, free } = know(0);
  const x = (f: number) => l + (f / TOP) * (w - 2 * l);
  const y = (g: number) => 30 + ((free - g) / (free + 330_000)) * (h - 62);
  const n = (v: number) => v.toFixed(1);
  const gain = know(fee).gain!;
  const edge = free - TOP;
  return `<svg class="chart gainmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="The gain from a check falls as its fee rises, and reaches zero at ${dollars(ceiling)}"><path class="up" d="M${l} ${n(y(0))}V${n(y(free))}L${n(x(ceiling))} ${n(y(0))}Z"/><path class="downs" d="M${n(x(ceiling))} ${n(y(0))}H${n(w - l)}V${n(y(edge))}Z"/><path class="axis" d="M${l} ${n(y(0))}H${n(w - l)}"/><path class="slope" d="M${l} ${n(y(free))}L${n(w - l)} ${n(y(edge))}"/><text class="t" x="${n(x(ceiling) - 8)}" y="${n(y(0) + 18)}" text-anchor="end">break-even</text><text class="tw" x="${n(x(ceiling) - 8)}" y="${n(y(0) + 34)}" text-anchor="end">${dollars(ceiling)}</text><text class="t" x="${l}" y="${h - 4}">free</text><text class="t" x="${n(w - l)}" y="${h - 4}" text-anchor="end">fee ${dollars(TOP, 0)}</text><path class="cross" d="M${n(x(fee))} ${n(y(0))}V${n(y(gain))}"/><circle class="here" cx="${n(x(fee))}" cy="${n(y(gain))}" r="7"/><text class="ts" x="${n(clamp(x(fee) + 12, 0, w - 92))}" y="${n(y(gain) - 10)}">${change(gain)}</text></svg>`;
}

function words(fee: number) {
  const i = know(fee);
  const gain = i.gain!;
  if (gain > 0)
    return `<b>The check is worth ${dollars(gain)} after its fee.</b> In a light stand it moves you from ${i.without.bid} to ${i.choices!.Light!.bid}. All of the gain comes from that switch.`;
  if (gain < 0) return `<b>At this fee you lose ${dollars(-gain)}.</b> The check can earn back ${dollars(i.ceiling)} at most, so sign with ${i.without.bid} today.`;
  return `<b>At this fee you break even.</b>`;
}
/** The answer, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (fee: number) => `<span>${words(fee)}</span>`;
/** The answer at every fee the slider gives. */
export const answers = () => Array.from({ length: 181 }, (_, i) => said(i * 5_000));

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const line = $(root, "[data-gains]");
  const answer = $(root, "[data-said]");
  const s = { fee: start, w: 700, g: 320 };
  const draw = () => {
    patch(host, tree(s.fee, s.w));
    patch(line, gains(s.fee, s.g));
    patch(answer, said(s.fee));
  };
  // The answer keeps the room of the tallest it can give, so that moving the fee does not move the page under it.
  room(answer, stored(answer));
  range(root, "fee", (v) => dollars(v * 100, 0), (v) => {
    s.fee = v * 100;
    draw();
  });
  onWidth(host, (w) => {
    s.w = w;
    draw();
  });
  onWidth(line, (w) => {
    s.g = w;
    draw();
  });
}
