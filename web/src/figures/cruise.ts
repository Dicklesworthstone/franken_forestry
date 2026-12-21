/** What a volume check is worth before the bid is chosen. */
import { dollars } from "../model/money";
import { bids, information } from "../model/sale";
import { $, range } from "./lib";
import { patch } from "./patch";

const CASH = 15_000_000;
export const start = 125_000;
const TOP = 900_000;
const along = (cents: number) => `${((cents / TOP) * 100).toFixed(2)}%`;

export function view(fee: number) {
  const i = information(bids, CASH, fee)!;
  const light = i.choices!.Light!;
  const stocked = i.choices!.Stocked!;
  const gain = i.gain!;
  const branch = (when: string, bid: string, cents: number) =>
    `<p class="branch"><span>${when}</span><b>${bid}</b><em>${dollars(cents)}</em></p>`;
  const sum = (label: string, cents: number) => `<p class="sum"><span>${label}</span><b>${dollars(cents)}</b></p>`;
  const verdict =
    gain > 0
      ? `<b>The check is worth ${dollars(gain)} after its fee.</b> In a light stand it moves you from ${i.without.bid} to ${light.bid}, and that switch is where the money comes from.`
      : gain < 0
        ? `<b>At this fee you lose ${dollars(-gain)}.</b> The check can earn back ${dollars(i.ceiling)} at most, so sign with ${i.without.bid} today.`
        : `<b>At this fee you break even.</b>`;
  return `<div class="ways"><div class="way"><p class="micro">Sign today</p>${branch("Whatever is out there", i.without.bid, i.without.mean)}${sum("Average", i.without.mean)}</div><div class="way on"><p class="micro">Check the volume first</p>${branch(`${light.probability / 100}% chance the stand is light`, light.bid, light.mean)}${branch(`${stocked.probability / 100}% chance it is well stocked`, stocked.bid, stocked.mean)}${sum("Average, less the fee", i.without.mean + gain)}</div></div><div class="feebar" aria-hidden="true"><i class="ok" style="width:${along(i.ceiling)}"></i><i class="pin" style="left:${along(fee)}"></i><i class="edge" style="left:${along(i.ceiling)}"><span>Break-even ${dollars(i.ceiling)}</span></i></div><p class="answer">${verdict}</p>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const draw = (fee: number) => patch(host, view(fee));
  const s = range(root, "fee", (v) => dollars(v * 100, 0), (v) => draw(v * 100));
  draw(s.value * 100);
}
