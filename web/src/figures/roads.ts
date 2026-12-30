/**
 * Selected Census roads in Sabine County, Texas, and the engine's shortest way from any junction
 * to three delivery points, for each month of the year. Shut a road and it finds the next way round.
 */
import { latest, run } from "../engine/client";
import { Refused } from "../engine/core";
import { roadsOpen, route, type Edge, type Route } from "../engine/jobs";
import { $, $$, clamp, fit, fmt, grown, loop, range, reduced, room, spent, stored, toggle } from "./lib";
import { patch } from "./patch";

export interface County {
  size: [number, number];
  /** x and y of each junction, in metres from the north-west corner. */
  nodes: number[];
  edges: [from: number, to: number, millimetres: number, kind: number, name: number, inner: number[]][];
  names: string[];
  county: number[];
  water: number[][];
  towns: [name: string, x: number, y: number][];
}
export const MILE = 1609.344;
export const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
export const COLOURS = ["#e9f28f", "#6cc8f7", "#ee9f5f"];
/** The three delivery points sit at the junction nearest each town. */
export const MILLS = ["Pineland", "Hemphill", "Milam"];
/** A tract twelve miles from the nearest yard, at the end of a private road: open in July, shut in from November to April. */
export const start = { x: 16_092, y: 18_440, month: 6, wet: true };
export const LONG = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** The junction nearest a point, leaving out `skip`. */
export const nearest = (c: County, x: number, y: number, skip: readonly number[] = []) => {
  let best = 0;
  let least = Infinity;
  for (let i = 0; i < c.nodes.length; i += 2) {
    if (skip.includes(i / 2)) continue;
    const d = (c.nodes[i]! - x) ** 2 + (c.nodes[i + 1]! - y) ** 2;
    if (d < least) [least, best] = [d, i / 2];
  }
  return best;
};
export const mills = (c: County) => MILLS.map((m) => c.towns.find((t) => t[0] === m)!).map(([, x, y]) => nearest(c, x, y));
export const miles = (metres: number) => metres / MILE;

/** The route's roads as [name, miles], runs of one road joined, small unnamed bits left out. */
export function legs(c: County, roads: number[]) {
  const out: { name: string; miles: number; edge: number; longest: number }[] = [];
  for (const e of roads) {
    const [, , mm, , name] = c.edges[e]!;
    const text = c.names[name] || "Unnamed road";
    const last = out.at(-1);
    const m = miles(mm / 1000);
    if (last?.name === text) {
      last.miles += m;
      if (m > last.longest) [last.longest, last.edge] = [m, e];
    } else out.push({ name: text, miles: m, edge: e, longest: m });
  }
  return out;
}

/** The mill with the shortest open way in a month. */
export const closest = (routes: Route[], month: number) =>
  routes.reduce((a, r, i) => (r.metres[month]! >= 0 && (a < 0 || r.metres[month]! < routes[a]!.metres[month]!) ? i : a), -1);
/** Twelve bars for each mill: miles by month, tall where the woods roads are shut. */
export function table(routes: Route[], month: number, pick: number) {
  const best = closest(routes, month);
  const most = Math.max(...routes.flatMap((r) => r.metres), 1);
  return `<ul class="millrows">${routes
    .map((r, i) => {
      const m = r.metres[month]!;
      const bars = r.metres
        .map((v, k) => `<i class="${v < 0 ? "none" : ""}${k === month ? " now" : ""}" style="height:${v < 0 ? 100 : Math.max(6, (v / most) * 100).toFixed(0)}%"></i>`)
        .join("");
      return `<li style="--k:${COLOURS[i]}"><button type="button" data-mill="${i}" aria-pressed="${i === pick}"><span class="mill"><b>${MILLS[i]}</b>${i === best ? "<em>Shortest</em>" : ""}</span><span class="mi">${m < 0 ? "No way through" : `<b>${miles(m).toFixed(1)}</b> miles`}</span><span class="year" aria-hidden="true">${bars}</span></button></li>`;
    })
    .join("")}</ul>`;
}
export function way(c: County, r: Route, shut: ReadonlySet<number>) {
  const list = legs(c, r.roads);
  const big = [...list].sort((a, b) => b.miles - a.miles).slice(0, 5);
  const rows = list.filter((l) => big.includes(l));
  return `${rows.length ? `<ol class="legs">${rows.map((l) => `<li><span>${l.name}</span><b>${l.miles.toFixed(1)} mi</b><button type="button" data-shut="${l.edge}">Shut<span class="sr"> ${l.name}</span></button></li>`).join("")}</ol>` : ""}${shut.size ? `<button type="button" class="btn sm" data-open>Reopen ${shut.size === 1 ? "the road" : `all ${shut.size} roads`}</button>` : ""}`;
}
function words(routes: Route[], month: number, pick: number) {
  const r = routes[pick]!;
  const now = r.metres[month]!;
  const dry = Math.min(...r.metres.filter((v) => v >= 0), Infinity);
  const shut = r.metres.filter((v) => v < 0).length;
  if (now < 0) return `<b>No truck gets from here to ${MILLS[pick]} in ${LONG[month]}.</b> Every way out crosses a road that is shut.`;
  const extra = miles(now - dry);
  if (shut) return `<b>${miles(now).toFixed(1)} miles to ${MILLS[pick]}, ${12 - shut} months of the year.</b> For the other ${shut}, every way out crosses a road that is shut. Haul the wood before they close.`;
  if (extra > 0.05) return `<b>${extra.toFixed(1)} miles longer in ${LONG[month]} than in summer.</b> The woods roads are shut for the wet months, so the truck goes round. That is ${(extra * 2).toFixed(1)} miles on every round trip.`;
  return `<b>${miles(now).toFixed(1)} miles to ${MILLS[pick]}, all year round.</b> Tap somewhere deeper in the woods, or shut a road on the route.`;
}
export const said = (routes: Route[], month: number, pick: number) => `<span>${words(routes, month, pick)}</span>`;
/** Where `answers` leaves the name of a mill or a month: the page writes in the widest, as its type sets them. */
export const [MILL, MONTH] = ["{mill}", "{month}"];
/**
 * Every answer the map can give, with numbers as wide as real ones: routes in the county run to about 33 miles and the
 * wet months add a few, so one or two figures before the point, and a mill can be cut off for 1 to 11 months. The
 * names are left out (`MILL`, `MONTH`). The page keeps the room of the tallest (`room`).
 */
export function answers() {
  const out: string[] = [];
  const at = (mi: number) => mi * MILE;
  const [month, pick] = [0, 0];
  const say = (metres: (k: number) => number) =>
    out.push(
      said(MILLS.map(() => ({ metres: Array.from({ length: 12 }, (_, k) => metres(k)), roads: [] })), month, pick)
        .replace(MILLS[pick]!, MILL)
        .replace(LONG[month]!, MONTH),
    );
  say((k) => (k === month ? -1 : at(5)));
  for (const mi of [5, 50]) {
    say(() => at(mi));
    for (const shut of [1, 5, 11]) {
      const off = [...Array(12).keys()].filter((k) => k !== month).slice(0, shut);
      say((k) => (off.includes(k) ? -1 : at(mi)));
    }
    for (const extra of [2, 7, 20]) say((k) => at(k === month ? mi + extra : mi));
  }
  return out;
}

const LOOK = [
  [2.4, "#d9e3c8", 0.8],
  [1.7, "#b9c8a2", 0.62],
  [0.8, "#93a684", 0.42],
  [0.6, "#a98c62", 0.42],
  [0.6, "#a98c62", 0.32],
] as const;
/** Draws the county once into a picture that later frames copy. */
function paper(c: County, w: number, h: number, r: number, scale: number, ox: number, oy: number) {
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(w * r);
  canvas.height = Math.round(h * r);
  const g = canvas.getContext("2d")!;
  g.setTransform(r, 0, 0, r, 0, 0);
  const shape = (pts: number[]) => {
    g.beginPath();
    for (let i = 0; i < pts.length; i += 2) g.lineTo(pts[i]! * scale + ox, pts[i + 1]! * scale + oy);
    g.closePath();
  };
  shape(c.county);
  g.fillStyle = "#101a12";
  g.fill();
  g.strokeStyle = "rgba(221,236,205,.28)";
  g.stroke();
  g.save();
  g.clip();
  g.fillStyle = "#12303d";
  for (const pts of c.water) {
    shape(pts);
    g.fill();
  }
  g.restore();
  g.lineCap = "round";
  g.lineJoin = "round";
  for (const kind of [4, 3, 2, 1, 0]) {
    const [width, colour, alpha] = LOOK[kind]!;
    g.lineWidth = width;
    g.strokeStyle = colour;
    g.globalAlpha = alpha;
    g.beginPath();
    c.edges.forEach((e, i) => {
      if (e[3] === kind) trace(g, c, i, scale, ox, oy);
    });
    g.stroke();
  }
  return canvas;
}
function trace(g: CanvasRenderingContext2D, c: County, edge: number, scale: number, ox: number, oy: number) {
  const [a, b, , , , inner] = c.edges[edge]!;
  g.moveTo(c.nodes[a * 2]! * scale + ox, c.nodes[a * 2 + 1]! * scale + oy);
  for (let i = 0; i < inner.length; i += 2) g.lineTo(inner[i]! * scale + ox, inner[i + 1]! * scale + oy);
  g.lineTo(c.nodes[b * 2]! * scale + ox, c.nodes[b * 2 + 1]! * scale + oy);
}
/** The whole route as one line of points, from the tract to the mill. */
export function thread(c: County, from: number, roads: number[]) {
  const pts: number[] = [c.nodes[from * 2]!, c.nodes[from * 2 + 1]!];
  let at = from;
  for (const e of roads) {
    const [a, b, , , , inner] = c.edges[e]!;
    const forward = a === at;
    if (forward) pts.push(...inner);
    else for (let i = inner.length - 2; i >= 0; i -= 2) pts.push(inner[i]!, inner[i + 1]!);
    at = forward ? b : a;
    pts.push(c.nodes[at * 2]!, c.nodes[at * 2 + 1]!);
  }
  return pts;
}

export default async function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const rows = $(root, "[data-mills]");
  const list = $(root, "[data-way]");
  const answer = $(root, "[data-said]");
  const took = $(root, "[data-took]");
  // Beside the map, the side keeps the height it has had: the list of roads comes and goes with the month, and the map
  // would otherwise grow and shrink with it.
  const wide = matchMedia("(min-width: 1000px)");
  grown($(root, ".roadside"), () => wide.matches);
  // So does the list of roads, so that the line under it stays where it is.
  grown(list, () => wide.matches);
  // The answer keeps the room of the tallest it can give, so that the list and the line under it stay put. Its names
  // go in as the widest, measured in the answer's own bold type each time, since the fonts may not have come yet.
  const pen = document.createElement("canvas").getContext("2d")!;
  const widest = (names: string[]) => names.reduce((a, n) => (pen.measureText(n).width > pen.measureText(a).width ? n : a));
  const shapes = stored(answer);
  room(answer, () => {
    const b = getComputedStyle($(answer, "b"));
    pen.font = `${b.fontStyle} ${b.fontWeight} ${b.fontSize} ${b.fontFamily}`;
    const [mill, month] = [widest(MILLS), widest(LONG)];
    return shapes.map((t) => t.replace(MILL, mill).replace(MONTH, month));
  });
  const c = (await (await fetch("/data/sabine-roads.json")).json()) as County;
  const to = mills(c);
  const s = { tract: nearest(c, start.x, start.y), month: start.month, wet: start.wet, pick: 1, shut: new Set<number>() };
  await run(roadsOpen(c.nodes.length / 2, c.edges as unknown as Edge[]));

  let routes: Route[] | undefined;
  let threads: number[][] = [];
  let lengths: number[] = [];
  let sheet: HTMLCanvasElement | undefined;
  let view = { w: 0, h: 0, r: 1, scale: 1, ox: 0, oy: 0 };
  /** 0 to 1 while a new set of routes draws itself outward. */
  let drawn = reduced ? 1 : 0;
  let clock = 0;

  const along = (pts: number[], total: number, share: number): [number, number] => {
    let left = total * share;
    for (let i = 2; i < pts.length; i += 2) {
      const [dx, dy] = [pts[i]! - pts[i - 2]!, pts[i + 1]! - pts[i - 1]!];
      const d = Math.hypot(dx, dy);
      if (d >= left) return [pts[i - 2]! + (dx * left) / (d || 1), pts[i - 1]! + (dy * left) / (d || 1)];
      left -= d;
    }
    return [pts.at(-2)!, pts.at(-1)!];
  };
  const draw = () => {
    const g = canvas.getContext("2d")!;
    const { w, h, r, scale, ox, oy } = view;
    if (!w || !sheet) return;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, canvas.width, canvas.height);
    g.drawImage(sheet, 0, 0);
    g.setTransform(r, 0, 0, r, 0, 0);
    g.lineCap = "round";
    g.lineJoin = "round";
    g.strokeStyle = "#fb7185";
    g.lineWidth = 4;
    for (const e of s.shut) {
      g.beginPath();
      trace(g, c, e, scale, ox, oy);
      g.stroke();
    }
    const line = (i: number, width: number, alpha: number) => {
      const pts = threads[i]!;
      if (!pts || pts.length < 4) return;
      g.strokeStyle = COLOURS[i]!;
      g.globalAlpha = alpha;
      g.lineWidth = width;
      g.setLineDash(drawn < 1 ? [lengths[i]! * scale * drawn, 1e5] : []);
      g.beginPath();
      for (let k = 0; k < pts.length; k += 2) g.lineTo(pts[k]! * scale + ox, pts[k + 1]! * scale + oy);
      g.stroke();
      g.setLineDash([]);
      g.globalAlpha = 1;
    };
    [0, 1, 2].filter((i) => i !== s.pick).forEach((i) => line(i, 2.6, 0.6));
    line(s.pick, 11, 0.16);
    line(s.pick, 3.8, 1);
    // Trucks on the chosen route.
    const pts = threads[s.pick];
    if (pts && pts.length > 2 && drawn >= 1 && !reduced)
      for (const k of [0, 1, 2]) {
        const [x, y] = along(pts, lengths[s.pick]!, (clock * 0.055 + k / 3) % 1);
        g.fillStyle = "#fff";
        g.beginPath();
        g.arc(x * scale + ox, y * scale + oy, 3.4, 0, 7);
        g.fill();
      }
    const mark = (node: number, colour: string, text: string, big = false) => {
      const [x, y] = [c.nodes[node * 2]! * scale + ox, c.nodes[node * 2 + 1]! * scale + oy];
      g.beginPath();
      g.arc(x, y, big ? 8 : 6.5, 0, 7);
      g.fillStyle = colour;
      g.fill();
      g.lineWidth = 2.5;
      g.strokeStyle = "#060907";
      g.stroke();
      g.font = "650 13px Inter, sans-serif";
      g.lineWidth = 4;
      g.strokeStyle = "rgba(6,9,7,.85)";
      const right = x + 12 + g.measureText(text).width < w;
      g.textAlign = big ? "center" : right ? "left" : "right";
      const [tx, ty] = big ? [clamp(x, 38, w - 38), y + (y < 40 ? 24 : -15)] : [x + (right ? 12 : -12), y + 4.5];
      g.strokeText(text, tx, ty);
      g.fillStyle = "#fff";
      g.fillText(text, tx, ty);
      g.textAlign = "left";
    };
    to.forEach((node, i) => mark(node, COLOURS[i]!, MILLS[i]!));
    mark(s.tract, "#fff", "Your tract", true);
    if (!reduced) {
      const [x, y] = [c.nodes[s.tract * 2]! * scale + ox, c.nodes[s.tract * 2 + 1]! * scale + oy];
      const p = (clock * 0.7) % 1;
      g.strokeStyle = `rgba(255,255,255,${0.7 * (1 - p)})`;
      g.lineWidth = 1.5;
      g.beginPath();
      g.arc(x, y, 9 + p * 16, 0, 7);
      g.stroke();
    }
  };
  fit(canvas, (w, h, r) => {
    const pad = 14;
    const scale = Math.min((w - 2 * pad) / c.size[0], (h - 2 * pad) / c.size[1]);
    view = { w, h, r, scale, ox: (w - c.size[0] * scale) / 2, oy: (h - c.size[1] * scale) / 2 };
    sheet = paper(c, w, h, r, scale, view.ox, view.oy);
    draw();
  });
  const anim = loop(root, (dt) => {
    clock += dt;
    drawn = Math.min(1, drawn + dt * 1.6);
    draw();
  });

  const tell = () => {
    if (!routes) return;
    patch(rows, table(routes, s.month, s.pick));
    patch(list, way(c, routes[s.pick]!, s.shut));
    patch(answer, said(routes, s.month, s.pick));
    root.dataset.miles = routes.map((r) => (r.metres[s.month]! < 0 ? "none" : miles(r.metres[s.month]!).toFixed(2))).join(" ");
    anim.poke();
  };
  // The tract and shut roads the engine last answered for. Should it refuse a search, the tract goes back to the last
  // one answered, unless the reader has already moved on, so the mark never stands away from the roads drawn from it.
  // Every junction but the mills' own is answered (a tract is never put on a mill: there is no haul to price there).
  let answered = { tract: s.tract, shut: [] as number[] };
  const go = latest(
    (o: { tract: number; month: number; wet: boolean; shut: number[] }) =>
      run(route(o.tract, o.month + 1, o.wet, to, o.shut)).catch((error: unknown) => {
        if (error instanceof Refused && s.tract === o.tract) {
          s.tract = answered.tract;
          s.shut = new Set(answered.shut);
          tell();
        }
        throw error;
      }),
    ({ value, took: ms }, o) => {
      answered = { tract: o.tract, shut: o.shut };
      routes = value;
      threads = value.map((r) => thread(c, o.tract, r.roads));
      lengths = threads.map((p) => p.reduce((a, _, i) => (i > 1 && i % 2 === 0 ? a + Math.hypot(p[i]! - p[i - 2]!, p[i + 1]! - p[i - 1]!) : a), 0));
      drawn = reduced ? 1 : 0;
      took.textContent = `36 routes over ${fmt(c.edges.length)} roads in ${spent(ms)}`;
      tell();
    },
  );
  const again = () => go({ tract: s.tract, month: s.month, wet: s.wet, shut: [...s.shut] });

  canvas.addEventListener("click", (event) => {
    const b = canvas.getBoundingClientRect();
    s.tract = nearest(c, (event.clientX - b.left - view.ox) / view.scale, (event.clientY - b.top - view.oy) / view.scale, to);
    again();
  });
  canvas.addEventListener("keydown", (event) => {
    const step = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[event.key];
    if (!step) return;
    event.preventDefault();
    const [x, y] = [c.nodes[s.tract * 2]!, c.nodes[s.tract * 2 + 1]!];
    // The nearest junction that lies in the direction of the key.
    let best = s.tract;
    let least = Infinity;
    for (let i = 0; i < c.nodes.length / 2; i++) {
      if (to.includes(i)) continue;
      const [dx, dy] = [c.nodes[i * 2]! - x, c.nodes[i * 2 + 1]! - y];
      const on = dx * step[0]! + dy * step[1]!;
      const off = Math.abs(dx * step[1]!) + Math.abs(dy * step[0]!);
      if (on > 600 && off < on * 1.2 && on + off < least) [least, best] = [on + off, i];
    }
    s.tract = best;
    again();
  });
  range(root, "month", (v) => MONTHS[v - 1]!, (v) => {
    s.month = clamp(v - 1, 0, 11);
    again();
  });
  toggle(root, "wet", (on) => {
    s.wet = on;
    again();
  });
  rows.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("[data-mill]");
    if (!button) return;
    s.pick = Number(button.dataset.mill);
    tell();
  });
  list.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("button");
    if (!button) return;
    if (button.dataset.shut) s.shut.add(Number(button.dataset.shut));
    else s.shut.clear();
    again();
    ($$<HTMLButtonElement>(list, "button")[0] ?? canvas).focus({ preventScroll: true });
  });
  again();
}
