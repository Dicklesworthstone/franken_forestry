/** One log measured by three rules. */
import { RULES } from "../model/logs";
import { $, fmt, onWidth, range } from "./lib";
import { patch } from "./patch";

export const start = 12;
/** One log end at its true width, and the volume each rule gives it. */
export function rules(inches: number, w: number) {
  const stacked = w < 420;
  const h = stacked ? 306 : 250;
  const r = inches * (stacked ? 2.5 : 3.3);
  const cx = stacked ? w / 2 : 112;
  const cy = stacked ? 78 : 118;
  const n = (v: number) => v.toFixed(1);
  const rings = Array.from({ length: 7 }, (_, i) => `<circle class="ring" cx="${n(cx)}" cy="${cy}" r="${n(r * (1 - i / 7.4))}"/>`).join("");
  const l = stacked ? 0 : 226;
  const wide = w - l;
  const most = Math.max(...Object.values(RULES).map((rule) => rule(inches)));
  const rows = Object.entries(RULES).map(([name, rule], i) => {
    const v = rule(inches);
    const y = stacked ? 188 + i * 45 : 42 + i * 62;
    return `<text class="ts" x="${l}" y="${y}">${name === "International" ? "International ¼″" : name}</text><rect class="track" x="${l}" y="${y + 9}" width="${n(wide)}" height="13" rx="4"/><rect class="bf b${i}" x="${l}" y="${y + 9}" width="${n(Math.max(3, (v / most) * wide))}" height="13" rx="4"/><text class="tw" x="${n(w)}" y="${y}" text-anchor="end">${fmt(v)} bf</text>`;
  });
  return `<svg class="chart rulemap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="A ${inches}-inch log holds ${Object.entries(RULES).map(([k, f]) => `${fmt(f(inches))} board feet by ${k}`).join(", ")}"><circle class="end" cx="${n(cx)}" cy="${cy}" r="${n(r)}"/>${rings}<circle class="rim" cx="${n(cx)}" cy="${cy}" r="${n(r + 2.5)}"/><text class="tw onlog" x="${n(cx)}" y="${cy + 5}" text-anchor="middle">${inches} in</text>${rows.join("")}</svg>`;
}
export const ruled = (inches: number) =>
  `<b>${fmt(((RULES.International(inches) - RULES.Doyle(inches)) / RULES.Doyle(inches)) * 100)}% more wood by one rule than another.</b> Ask the engine to add the two and it refuses, with code 106.`;

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const answer = $(root, "[data-said]");
  let inches = start;
  let w = 0;
  const draw = () => {
    patch(host, rules(inches, w));
    patch(answer, ruled(inches));
  };
  range(root, "inches", (v) => `${v} in`, (v) => {
    inches = v;
    draw();
  });
  onWidth(host, (v) => {
    w = v;
    draw();
  });
}
