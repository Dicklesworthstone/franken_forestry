/** The wall of results under the hero. Every picture and amount is drawn from the engine's own answers at build time. */
import * as bake from "./engine/bake";
import { sum } from "./engine/jobs";
import { facts } from "./facts";
import { cell } from "./figures/race";
import * as roads from "./figures/roads";
import { print } from "./figures/same";
import { FROM, LOADS } from "./figures/scale";
import { specs, start as pine } from "./figures/stem";
import { escape } from "./html";
import { current, loads as trucks, mills } from "./model/dispatch";
import { best as plan } from "./figures/haul";
import { dollars } from "./model/money";
import { icon, title } from "./parts";
import { entry } from "./refusals";

const n = (v: number) => v.toFixed(1);
const whole = (v: number) => Math.round(v).toLocaleString("en-US");

/** The county's roads and the three routes, small enough to sit in the page: all of it, or `close` in on the routes. */
export function countyMap(w: number, h: number, close = false) {
  const c = bake.sabine;
  const ways = bake.routes.map((r) => roads.thread(c, bake.tract, r.roads));
  let [left, top, right, bottom] = [0, 0, c.size[0], c.size[1]];
  if (close) {
    const [xs, ys] = [0, 1].map((o) => ways.flatMap((p) => p.filter((_, i) => i % 2 === o)));
    [left, top, right, bottom] = [Math.min(...xs!), Math.min(...ys!), Math.max(...xs!), Math.max(...ys!)];
    // The routes take the right of the picture, and the words lie on the left of it.
    const pad = (bottom - top) * 0.13;
    const span = ((bottom - top + 2 * pad) * w) / h;
    [top, bottom, right] = [top - pad, bottom + pad, right + pad * 3.4];
    left = right - span;
  }
  const k = Math.min(w / (right - left), h / (bottom - top));
  const [ox, oy] = [(w - (right + left) * k) / 2, (h - (bottom + top) * k) / 2];
  const inside = (pts: number[]) => {
    for (let i = 0; i < pts.length; i += 2) {
      const [x, y] = [pts[i]! * k + ox, pts[i + 1]! * k + oy];
      if (x > -20 && y > -20 && x < w + 20 && y < h + 20) return true;
    }
    return false;
  };
  const at = (x: number, y: number) => `${Math.round(x * k + ox)} ${Math.round(y * k + oy)}`;
  /** A run of points as one subpath, to the nearest pixel: where it starts, then each step from the point before,
   *  leaving out a step that stays on the same pixel. Steps are short numbers, so the maps cost the page about half the
   *  bytes that whole positions would. */
  const line = (pts: number[]) => {
    let out = "";
    let [lx, ly] = [0, 0];
    let steps = 0;
    for (let i = 0; i < pts.length; i += 2) {
      const [x, y] = [Math.round(pts[i]! * k + ox), Math.round(pts[i + 1]! * k + oy)];
      if (!out) out = `M${x} ${y}`;
      else if (x !== lx || y !== ly) out += `${steps++ ? (x < lx ? "" : " ") : "l"}${x - lx}${y < ly ? "" : " "}${y - ly}`;
      [lx, ly] = [x, y];
    }
    return steps ? out : "";
  };
  const edge = (i: number) => {
    const [a, b, , , , inner] = c.edges[i]!;
    const pts = [c.nodes[a * 2]!, c.nodes[a * 2 + 1]!, ...inner, c.nodes[b * 2]!, c.nodes[b * 2 + 1]!];
    return inside(pts) ? line(pts) : "";
  };
  const kind = (big: boolean) => c.edges.map((e, i) => (e[3] < 2 === big ? edge(i) : "")).join("");
  const threads = bake.routes.map((_, i) => `<path class="way" pathLength="1" style="stroke:${roads.COLOURS[i]};--d:${i * 0.35}s" d="${line(ways[i]!)}"/>`);
  const dot = (node: number, colour: string, r: number) => {
    const [x, y] = at(c.nodes[node * 2]!, c.nodes[node * 2 + 1]!).split(" ");
    return `<circle cx="${x}" cy="${y}" r="${r}" fill="${colour}" stroke="#060907" stroke-width="2"/>`;
  };
  return `<svg class="countymap" viewBox="0 0 ${w} ${h}"${close ? ' preserveAspectRatio="xMaxYMid slice"' : ""} aria-hidden="true"><path class="land" d="${line(c.county)}Z"/><path class="water" d="${c.water.map((p) => line(p)).filter(Boolean).join("")}"/><path class="lanes" d="${kind(false)}"/><path class="mains" d="${kind(true)}"/>${threads.join("")}${bake.mills.map((m, i) => dot(m, roads.COLOURS[i]!, 5)).join("")}${dot(bake.tract, "#fff", 6)}</svg>`;
}
/** The plan grid, with the winner ringed. */
export function plans() {
  const [x, y] = cell(bake.race.finalists[0]!);
  return `<span class="planwall"><img src="${bake.grid}" alt="" width="64" height="64"><i style="left:${(((x + 0.5) / 64) * 100).toFixed(2)}%;top:${(((y + 0.5) / 64) * 100).toFixed(2)}%"></i></span>`;
}
/** Forty-five intervals, predicted against measured. */
function plots() {
  const [w, h] = [240, 150];
  const x = (v: number) => 6 + (v / 170) * (w - 12);
  const y = (v: number) => h - 6 - (v / 170) * (h - 12);
  const dots = bake.held.map((r) => `<circle cx="${n(x(r.seen))}" cy="${n(y(r.model))}" r="4"/>`);
  return `<svg class="miniplots" viewBox="0 0 ${w} ${h}" aria-hidden="true"><path class="band" d="M${n(x(0))} ${n(y(0))}L${n(x(170 / 1.1))} ${n(y(170))}H${n(x(170))}V${n(y(153))}Z"/><path class="perfect" d="M${n(x(0))} ${n(y(0))}L${n(x(170))} ${n(y(170))}"/>${dots.join("")}</svg>`;
}
/** The engine's cuts and the usual ones, one stem above the other. */
function stems() {
  const list = specs(pine);
  const feet = (bake.bucked.widths.length - 1) / 2;
  const [w, h] = [240, 150];
  const row = (logs: typeof bake.bucked.best.logs, mid: number) =>
    logs
      .map((l, i) => {
        const at = (ft: number) => 4 + (ft / feet) * (w - 8 - logs.length * 3) + i * 3;
        const r = (ft: number) => (bake.bucked.widths[Math.min(bake.bucked.widths.length - 1, Math.round(ft * 2))]! / 2) * 3.4;
        return `<path class="m${l.spec < 0 ? 3 : list[l.spec]!.mill}" d="M${n(at(l.from))} ${n(mid - r(l.from))}L${n(at(l.to))} ${n(mid - r(l.to))}V${n(mid + r(l.to))}L${n(at(l.from))} ${n(mid + r(l.from))}Z"/>`;
      })
      .join("");
  return `<svg class="ministems" viewBox="0 0 ${w} ${h}" aria-hidden="true">${row(bake.bucked.best.logs, 40)}<g class="was">${row(bake.bucked.greedy.logs, 112)}</g></svg>`;
}
/** The evidence against a scale that reads light, load by load. */
function evidence() {
  const [w, h] = [240, 150];
  const { evidence: e, alarm } = bake.watched;
  const stop = alarm || LOADS;
  const x = (i: number) => 6 + (i / Math.min(LOADS, stop + 14)) * (w - 12);
  const y = (v: number) => h - 12 - (Math.max(0, Math.min(v, 4.6)) / 4.6) * (h - 30);
  const line = Array.from({ length: stop }, (_, i) => `${i ? "L" : "M"}${n(x(i))} ${n(y(e[i]!))}`).join("");
  return `<svg class="miniscale" viewBox="0 0 ${w} ${h}" aria-hidden="true"><path class="alarmline" d="M6 ${n(y(Math.log(20)))}H${w - 6}"/><path class="began" d="M${n(x(FROM))} 12V${h - 12}"/><path class="under" d="${line}V${h - 12}H6Z"/><path class="evidence" d="${line}"/><circle cx="${n(x(stop - 1))}" cy="${n(y(e[stop - 1]!))}" r="6"/></svg>`;
}
/** Twelve trucks to three mills, by the best plan. Lines that differ from the crew's list are bright. */
function shift() {
  const [w, h] = [240, 150];
  const tx = (i: number) => 14 + (i / (trucks.length - 1)) * (w - 28);
  const mx = (i: number) => w * (0.2 + 0.3 * i);
  const now = current();
  const lines = trucks.map((l, i) => {
    const m = mills.findIndex((mill) => mill.name === plan.plan[l.id]);
    const moved = plan.plan[l.id] !== now[l.id];
    return `<path class="${moved ? "moved" : ""}" d="M${n(tx(i))} 26C${n(tx(i))} 78 ${n(mx(m))} 66 ${n(mx(m))} 122"/><rect class="${moved ? "moved" : ""}" x="${n(tx(i) - 6)}" y="14" width="12" height="9" rx="2"/>`;
  });
  return `<svg class="minishift" viewBox="0 0 ${w} ${h}" aria-hidden="true">${lines.join("")}${mills.map((m, i) => `<circle cx="${n(mx(i))}" cy="126" r="7"/><text x="${n(mx(i))}" y="148" text-anchor="middle">${m.name}</text>`).join("")}</svg>`;
}

interface Tile {
  to: string;
  size?: "big" | "wide";
  colour: string;
  picture: string;
  who: string;
  value: string;
  label: string;
}
export const bento = () => {
  const r = bake.race;
  const tiles: Tile[] = [
    { to: "#race", size: "big", colour: "#6fd6a0", picture: plans(), who: "Harvest timing", value: `+$${whole(r.freshGain)} an acre`, label: `for the best of ${whole(r.gains.length)} plans over the usual one, on ${whole(r.draws)} priced futures` },
    { to: "#roads", size: "wide", colour: "#ee9f5f", picture: countyMap(664, 300, true), who: "Haul routes", value: `${whole(facts.miles)} miles of road`, label: "in one county, searched for the shortest open haul in every month" },
    { to: "#proof", colour: "#a9d977", picture: plots(), who: "Growth", value: `Within ${bake.within}`, label: `on half of ${bake.held.length} forecasts for ${bake.heldPlots} plots` },
    { to: "#stem", colour: "#e4b45c", picture: stems(), who: "Bucking", value: `+$${(bake.bucked.best.dollars - bake.bucked.greedy.dollars).toFixed(2)} a tree`, label: "by cutting the same trunk in better places" },
    { to: "#scale", colour: "#fb7185", picture: evidence(), who: "Mill scales", value: `${bake.watched.alarm - FROM} loads`, label: `to catch a scale that reads ${bake.watched.light}% light` },
    { to: "#dispatch", colour: "#ee9f5f", picture: shift(), who: "Dispatch", value: `+${dollars(facts.haul, 0)} a shift`, label: "from twelve trucks sent to better mills" },
    {
      to: "#attempts",
      colour: "#b7a2fb",
      picture: `<span class="miniref"><code>doyle(1000) + scribner(1000)</code><b>${entry(bake.refused[0]!.code).name}</b><span>${escape(bake.refused[0]!.fix)}</span></span>`,
      who: "AI agents",
      value: "A useful no",
      label: "Mistakes are refused with a number and a fix",
    },
    { to: "#same", colour: "#6cc8f7", picture: `<span class="digest">${print(bake.digest)}</span>`, who: "Reproducible", value: "Same to the last bit", label: "on our build machine and in your browser" },
  ];
  return `<section class="bento" id="labs" aria-labelledby="labs-title"><div class="wrap" id="steps"><div class="bento-head reveal" id="steps-title"><h2 class="d2" id="labs-title">${title("One engine, from *seedling to settlement*.")}</h2><p>Each picture below opens a live version of itself. Move a price, shut a road or bend a rule, and the answer is worked out again in your browser.</p></div><ul class="bentogrid">${tiles
    .map(
      (t) =>
        `<li class="reveal ${t.size ?? ""}"><a href="${t.to}" style="--k:${t.colour}"><span class="bento-pic">${t.picture}</span><span class="bento-words"><span class="micro">${t.who}</span><b>${t.value}</b><span>${t.label}</span></span>${icon("down")}</a></li>`,
    )
    .join("")}</ul></div></section>`;
};
/** Tons an acre the hero's acre grows in thirty years, sold and standing. */
export const tonsGrown = sum(bake.grown.years.at(-1)!.tons);
