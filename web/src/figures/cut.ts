/** One stem cut three ways, and one log measured by three rules. */
import { greedy, PARTS, plans, RULES } from "../model/logs";
import { $, fmt, onWidth, range, rng, seg } from "./lib";
import { patch } from "./patch";

const byFirst = (first: number) => plans.find((p) => p.logs[0]![1] === first)!;
/** The dearest single log first, which is how it is often done by eye. */
export const eye = greedy();
export const best = plans[0]!;
export const start = { first: eye.logs[0]![1], inches: 12 };

/** The stem, opened at the cuts, with each log's price above it. */
export function stem(first: number, w: number) {
  const plan = byFirst(first);
  const small = w < 560;
  const h = small ? 230 : 270;
  const gap = small ? 12 : 22;
  const mid = h * 0.56;
  const room = w - 26 - gap * (plan.logs.length - 1) - 16;
  const butt = small ? 40 : 58;
  const half = (u: number) => butt * (1 - 0.56 * (u / PARTS));
  const n = (v: number) => v.toFixed(1);
  const u = rng(9);
  let shift = 18;
  const pieces = plan.logs.map(([from, to, price]) => {
    const x0 = shift + (from / PARTS) * room;
    const x1 = shift + (to / PARTS) * room;
    shift += gap;
    const [a, b] = [half(from), half(to)];
    const ea = a * 0.34;
    const eb = b * 0.34;
    const bark = Array.from({ length: Math.round((x1 - x0) / 15) }, () => {
      const t = u();
      const x = x0 + t * (x1 - x0 - 30) + 12;
      const r = a + (b - a) * t;
      return `M${n(x)} ${n(mid + (u() * 1.7 - 0.85) * r)}h${n(8 + u() * 22)}`;
    }).join("");
    const rings = [0.78, 0.55, 0.32, 0.12].map((k) => `<ellipse class="ring" cx="${n(x0)}" cy="${n(mid)}" rx="${n(ea * k)}" ry="${n(a * k)}"/>`).join("");
    const kind = price ? "" : " waste";
    const span = `M${n(x0)} ${n(mid - butt - 18)}v-8H${n(x1)}v8`;
    return `<g class="log${kind}"><path class="wood" d="M${n(x0)} ${n(mid - a)}L${n(x1)} ${n(mid - b)}A${n(eb)} ${n(b)} 0 0 1 ${n(x1)} ${n(mid + b)}L${n(x0)} ${n(mid + a)}Z"/><path class="barkline" d="${bark}"/><ellipse class="end" cx="${n(x0)}" cy="${n(mid)}" rx="${n(ea)}" ry="${n(a)}"/>${rings}<path class="span" d="${span}"/><text class="price" x="${n((x0 + x1) / 2)}" y="${n(mid - butt - 36)}" text-anchor="middle">${price ? `$${price}` : "$0"}</text></g>`;
  });
  return `<svg class="chart stemmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="A stem cut into logs worth ${plan.logs.map((l) => `$${l[2]}`).join(" and ")}, $${plan.total} in all"><defs><linearGradient id="cut-wood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#d9a05f"/><stop offset=".32" stop-color="#b0713c"/><stop offset="1" stop-color="#4a2b17"/></linearGradient><radialGradient id="cut-end"><stop offset="0" stop-color="#f3d190"/><stop offset="1" stop-color="#c98d4c"/></radialGradient></defs><ellipse class="floor" cx="${n(w / 2)}" cy="${n(mid + butt + 16)}" rx="${n(w * 0.47)}" ry="9"/>${pieces.reverse().join("")}</svg>`;
}
export function totals(first: number) {
  const plan = byFirst(first);
  return `<div class="cuts">${[...plans]
    .map(
      (p) =>
        `<p class="${p === plan ? "on" : ""}${p === best ? " best" : ""}"><span>${p.logs.map((l) => `$${l[2]}`).join(" + ")}</span><i style="width:${((p.total / best.total) * 100).toFixed(1)}%"></i><b>$${p.total}</b></p>`,
    )
    .join("")}</div>`;
}
export function said(first: number) {
  const plan = byFirst(first);
  if (plan === best) return `<b>Best of every way to cut it.</b> The butt log alone looks cheap at $${best.logs[0]![2]}, and it frees a $${best.logs[1]![2]} log above it.`;
  if (plan.total === eye.total) return `<b>The best log first leaves a top nobody buys.</b> That costs $${best.total - eye.total} a stem, or $${fmt((best.total - eye.total) * 1000)} on a thousand like it.`;
  return `<b>Better, and still $${best.total - plan.total} short.</b> Try cutting nearer the butt.`;
}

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
  const bars = $(root, "[data-totals]");
  const answer = $(root, "[data-said]");
  const scale = $(root, "[data-rules]");
  const told = $(root, "[data-ruled]");
  const s = { ...start, w: 700, g: 420 };
  const cutting = () => {
    patch(host, stem(s.first, s.w));
    patch(bars, totals(s.first));
    patch(answer, said(s.first));
  };
  const scaling = () => {
    patch(scale, rules(s.inches, s.g));
    patch(told, ruled(s.inches));
  };
  seg(root, "first", (v) => {
    s.first = Number(v);
    cutting();
  });
  range(root, "inches", (v) => `${v} in`, (v) => {
    s.inches = v;
    scaling();
  });
  onWidth(host, (w) => {
    s.w = w;
    cutting();
  });
  onWidth(scale, (w) => {
    s.g = w;
    scaling();
  });
}
