/**
 * Policies that do nothing, scored on noise. A plain 5% test crowns some of them; a test that spends its error across
 * attempts, α/[i(i+1)], almost never does.
 */
import { $, onWidth, range, rng } from "./lib";
import { patch } from "./patch";

const WORLDS = 40;
export const MOST = 120;
const ALPHA = 0.05;

/** Acklam's approximation to the inverse normal, good to about 1e-9. */
export function quantile(p: number): number {
  const a = [-39.69683028665376, 220.9460984245205, -275.9285104469687, 138.357751867269, -30.66479806614716, 2.506628277459239];
  const b = [-54.47609879822406, 161.5858368580409, -155.6989798598866, 66.80131188771972, -13.28068155288572];
  const c = [-0.007784894002430293, -0.3223964580411365, -2.400758277161838, -2.549732539343734, 4.374664141464968, 2.938163982698783];
  const d = [0.007784695709041462, 0.3224671290700398, 2.445134137142996, 3.754408661907416];
  if (p > 0.5) return -quantile(1 - p);
  if (p < 0.02425) {
    const q = Math.sqrt(-2 * Math.log(p));
    return (((((c[0]! * q + c[1]!) * q + c[2]!) * q + c[3]!) * q + c[4]!) * q + c[5]!) / ((((d[0]! * q + d[1]!) * q + d[2]!) * q + d[3]!) * q + 1);
  }
  const q = p - 0.5;
  const r = q * q;
  return ((((((a[0]! * r + a[1]!) * r + a[2]!) * r + a[3]!) * r + a[4]!) * r + a[5]!) * q) / (((((b[0]! * r + b[1]!) * r + b[2]!) * r + b[3]!) * r + b[4]!) * r + 1);
}
export const plainBar = quantile(1 - ALPHA);
/** How many standard errors the i-th attempt must clear. */
export const bar = (i: number) => quantile(1 - ALPHA / (i * (i + 1)));

/** The average gain of each policy over matched worlds, in standard errors. Every true gain is zero. */
export function scores(seed: number) {
  const u = rng(seed);
  const normal = () => Math.sqrt(-2 * Math.log(1 - u())) * Math.cos(2 * Math.PI * u());
  return Array.from({ length: MOST }, () => {
    let sum = 0;
    for (let k = 0; k < WORLDS; k++) sum += normal();
    return sum / Math.sqrt(WORLDS);
  });
}
export const start = { tries: 60, seed: 7 };

export function chart(s: typeof start, width: number) {
  const all = scores(s.seed).slice(0, s.tries);
  const w = width;
  const h = w < 560 ? 290 : 400;
  const l = 12;
  const b = h - 30;
  const x = (i: number) => l + ((i - 0.5) / MOST) * (w - 2 * l);
  const y = (z: number) => 12 + ((5.2 - z) / 8.4) * (b - 12);
  const curve = Array.from({ length: 60 }, (_, k) => {
    const i = 1 + (k / 59) * (MOST - 1);
    return `${x(i).toFixed(1)} ${y(Math.min(5.2, bar(i))).toFixed(1)}`;
  });
  const dots = all.map((z, i) => {
    const kind = z > bar(i + 1) ? "both" : z > plainBar ? "plain" : "none";
    return `<circle class="try ${kind}" cx="${x(i + 1).toFixed(1)}" cy="${y(z).toFixed(1)}" r="${kind === "none" ? 3.2 : 5.5}"/>`;
  });
  return `<svg class="chart gymmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Scores of ${s.tries} policies that do nothing, against two pass marks"><path class="axis" d="M${l} ${y(0).toFixed(1)}H${w - l}"/><text x="${w - l}" y="${(y(0) + 16).toFixed(1)}" text-anchor="end">no real gain</text><path class="plainbar" d="M${l} ${y(plainBar).toFixed(1)}H${w - l}"/><path class="gymbar" d="M${curve.join("L")}"/><text class="plaintext" x="${w - l}" y="${(y(plainBar) - 7).toFixed(1)}" text-anchor="end">plain 5% test</text><text class="gymtext" x="${w - l}" y="${(y(bar(MOST)) - 8).toFixed(1)}" text-anchor="end">bar that rises with each try</text>${dots.join("")}<text x="${l}" y="${h - 9}">1st try</text><text x="${w - l}" y="${h - 9}" text-anchor="end">${MOST}th</text></svg>`;
}
/** How many do-nothing policies each test lets through. */
export function winners(s: typeof start) {
  const all = scores(s.seed).slice(0, s.tries);
  return { plain: all.filter((z) => z > plainBar).length, strict: all.filter((z, i) => z > bar(i + 1)).length };
}
export function said(s: typeof start) {
  const { plain, strict } = winners(s);
  const chance = 1 - 0.95 ** s.tries;
  return `<div class="read plain"><small>Winners by the plain test</small><b>${plain}</b><span>All false. The chance of at least one in ${s.tries} tries is ${chance > 0.995 ? "over 99" : Math.round(chance * 100)}%.</span></div><div class="read strict"><small>Winners by the rising bar</small><b>${strict}</b><span>${strict ? "An unlucky draw. This happens less than 5% of the time, however many are tried." : "The chance of any false winner stays under 5%, however many are tried."}</span></div>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const out = $(root, "[data-reads]");
  const s = { ...start };
  let width = 900;
  const draw = () => {
    patch(host, chart(s, width));
    patch(out, said(s));
  };
  range(root, "tries", (v) => String(v), (v) => {
    s.tries = v;
    draw();
  });
  $(root, "[data-again]").addEventListener("click", () => {
    s.seed++;
    draw();
  });
  onWidth(host, (w) => {
    width = w;
    draw();
  });
}
