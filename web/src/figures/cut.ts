/** The supplied four-part stem in bucking_probe.rs. Three choices, small enough to check by hand. */
import { fmt, rng } from "./lib";

const PARTS = 4;
const prices = [
  ["One quarter", 7, 22],
  ["Halfway", 18, 8],
  ["Three quarters", 23, 0],
] as const;
export const cuts = prices.map(([label, butt, top], i) => ({
  first: i + 1, label, total: butt + top,
  logs: [[0, i + 1, butt], [i + 1, PARTS, top]] as const,
}));
export const best = cuts.reduce((a, b) => a.total > b.total ? a : b);
export const greedy = cuts.reduce((a, b) => a.logs[0][2] > b.logs[0][2] ? a : b);

/** The stem, opened at the cuts, with each log's price above it. */
function stem(plan: (typeof cuts)[number]) {
  const w = 480;
  const h = 220;
  const gap = 24;
  const mid = h * 0.56;
  const room = w - 26 - gap * (plan.logs.length - 1) - 16;
  const butt = 48;
  const half = (u: number) => butt * (1 - 0.56 * (u / PARTS));
  const n = (v: number) => v.toFixed(1);
  const u = rng(9);
  let shift = 18;
  const pieces = plan.logs.map(([from, to, price]) => {
    const x0 = shift + (from / PARTS) * room;
    const x1 = shift + (to / PARTS) * room;
    shift += gap;
    const [a, b] = [half(from), half(to)];
    const ea = a * 0.30;
    const eb = b * 0.30;
    const bark = Array.from({ length: Math.round((x1 - x0) / 15) }, () => {
      const t = u();
      const x = x0 + t * (x1 - x0 - 30) + 12;
      const r = a + (b - a) * t;
      return `M${n(x)} ${n(mid + (u() * 1.7 - 0.85) * r)}h${n(8 + u() * 22)}`;
    }).join("");
    const rings = [0.78, 0.55, 0.32, 0.12].map((k) => `<ellipse class="ring" cx="${n(x0)}" cy="${n(mid)}" rx="${n(ea * k)}" ry="${n(a * k)}"/>`).join("");
    const kind = price ? "" : " waste";
    const span = `M${n(x0)} ${n(mid - butt - 18)}v-8H${n(x1)}v8`;
    return `<g class="log${kind}"><path fill="url(#cut-wood-${plan.first})" d="M${n(x0)} ${n(mid - a)}L${n(x1)} ${n(mid - b)}A${n(eb)} ${n(b)} 0 0 1 ${n(x1)} ${n(mid + b)}L${n(x0)} ${n(mid + a)}Z"/><path class="barkline" d="${bark}"/><ellipse class="end" fill="url(#cut-end-${plan.first})" cx="${n(x0)}" cy="${n(mid)}" rx="${n(ea)}" ry="${n(a)}"/>${rings}<path class="span" d="${span}"/><text class="price" x="${n((x0 + x1) / 2)}" y="${n(mid - butt - 36)}" text-anchor="middle">${price ? `$${price}` : "$0"}</text></g>`;
  });
  return `<svg class="stemmap" viewBox="0 0 ${w} ${h}" role="img" aria-label="A stem cut into logs worth ${plan.logs.map((l) => `$${l[2]}`).join(" and ")}, $${plan.total} in all"><defs><linearGradient id="cut-wood-${plan.first}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#d9a05f"/><stop offset=".32" stop-color="#b0713c"/><stop offset="1" stop-color="#4a2b17"/></linearGradient><radialGradient id="cut-end-${plan.first}"><stop offset="0" stop-color="#f3d190"/><stop offset="1" stop-color="#c98d4c"/></radialGradient></defs><ellipse class="floor" cx="${n(w / 2)}" cy="${n(mid + butt + 16)}" rx="${n(w * 0.47)}" ry="9"/>${pieces.reverse().join("")}</svg>`;
}

function explain(plan: (typeof cuts)[number]) {
  if (plan === best) return `The $${plan.logs[0][2]} butt log leaves a $${plan.logs[1][2]} log above it. That makes the most of this stem.`;
  const gap = best.total - plan.total;
  if (plan === greedy) return `Nobody buys this short top. That costs $${gap} a stem, or $${fmt(1000 * gap)} on a thousand like it.`;
  return `The top now sells, but this cut still leaves $${gap} on the table. Try a shorter butt log.`;
}

/** Native radio buttons let the reader compare the three complete paths without a script. */
export function comparison() {
  return `<fieldset class="cut-demo"><legend class="sr">First cut from the butt</legend><div class="cut-choices">${cuts.map((p) =>
    `<label><input type="radio" name="first-cut" value="${p.first}"${p === greedy ? " checked" : ""}><span>${p.label}<small>$${p.logs[0][2]} + $${p.logs[1][2]}</small></span><b>$${p.total}</b></label><div class="pattern">${stem(p)}<p class="answer">${explain(p)}</p></div>`,
  ).join("")}</div></fieldset>`;
}
