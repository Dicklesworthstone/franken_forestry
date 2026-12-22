/**
 * One stem at the landing. The engine lists every log the mills would take, prices every way to cut the stem and proves
 * the best. Below it lies the same stem cut the way it is often done by eye, dearest log first.
 */
import { latest, run } from "../engine/client";
import { buck, type Bucking, type Log, type LogSpec } from "../engine/jobs";
import { $, clamp, fmt, onWidth, range, rng, spent } from "./lib";
import { patch } from "./patch";

export interface Stem {
  dbh: number;
  /** Height of the flaw above the stump, in feet, or 0 for none. */
  flaw: number;
  saw: number;
  chip: number;
  pulp: number;
}
export const start: Stem = { dbh: 15, flaw: 21, saw: 52, chip: 36, pulp: 27 };
export const PRODUCTS = ["Sawlog", "Chip-n-saw", "Pulpwood"] as const;
/** What each mill takes: length in feet, smallest top in inches, and whether a flaw rules the log out. */
const TAKES: { mill: number; feet: number[]; trim: number; top: number; clear: boolean }[] = [
  { mill: 0, feet: [10, 12, 14, 16], trim: 6, top: 8, clear: true },
  { mill: 1, feet: [8, 12, 16], trim: 3, top: 5, clear: true },
  { mill: 2, feet: [6, 10, 16, 20], trim: 0, top: 2.7, clear: false },
];
/** East Texas loblolly on a fair site: a rough height for a trunk this wide, in feet. */
export const tall = (dbh: number) => Math.round(4.5 + Math.exp(5.2736727 - 12.422532 / (dbh + 1)));
export const specs = (s: Stem): LogSpec[] =>
  TAKES.flatMap((t) => t.feet.map((feet) => ({ mill: t.mill, feet, trim: t.trim, top: t.top, clear: t.clear, price: [s.saw, s.chip, s.pulp][t.mill]! * 100 })));
export const ask = (s: Stem) => buck(s.dbh, tall(s.dbh), s.flaw ? [s.flaw] : [], specs(s));

const n = (v: number) => v.toFixed(1);
const usd = (v: number) => `$${v.toFixed(2)}`;
/** The two stems, drawn to scale along their length and twice too thick, so the taper shows. */
export function view(b: Bucking, s: Stem, w: number) {
  const small = w < 620;
  const list = specs(s);
  const feet = (b.widths.length - 1) / 2;
  const gap = small ? 3 : 5;
  const x0 = small ? 16 : 30;
  const most = Math.max(b.best.logs.length, b.greedy.logs.length);
  const scale = (w - x0 - 8 - gap * most) / feet;
  const thick = (small ? 3.1 : 4.4) * (15 / Math.max(15, s.dbh));
  const half = (ft: number) => (b.widths[clamp(Math.round(ft * 2), 0, b.widths.length - 1)]! / 2) * thick;
  const tallest = half(0);
  const row = tallest * 2 + (small ? 74 : 84);
  const h = row * 2 + 30;
  const u = rng(7);
  const lay = (logs: Log[], mid: number, id: string) => {
    let shift = x0;
    const pieces = logs.map((l) => {
      const a = shift + l.from * scale;
      const z = shift + l.to * scale;
      shift += gap;
      const [r0, r1] = [half(l.from), half(l.to)];
      const mill = l.spec < 0 ? 3 : list[l.spec]!.mill;
      const bark = Array.from({ length: Math.round((z - a) / 13) }, () => {
        const t = u();
        const r = r0 + (r1 - r0) * t;
        return `M${n(a + t * (z - a - 16) + 6)} ${n(mid + (u() * 1.7 - 0.85) * r)}h${n(5 + u() * 12)}`;
      }).join("");
      const flaw = s.flaw > l.from && s.flaw < l.to ? `<g class="knot"><ellipse cx="${n(a + (s.flaw - l.from) * scale)}" cy="${n(mid)}" rx="${small ? 4 : 6}" ry="${small ? 6 : 9}"/><ellipse cx="${n(a + (s.flaw - l.from) * scale)}" cy="${n(mid)}" rx="${small ? 1.8 : 2.8}" ry="${small ? 3 : 4.4}"/></g>` : "";
      const long = l.spec < 0 ? 0 : list[l.spec]!.feet;
      const wide = z - a;
      const label =
        l.spec < 0 || (l.cents < 99.5 && wide < 26)
          ? ""
          : `<text class="tw c${mill}" x="${n((a + z) / 2)}" y="${n(mid - r0 - 21)}" text-anchor="middle">${wide > 44 ? usd(l.cents / 100) : l.cents < 99.5 ? `${Math.round(l.cents)}¢` : `$${(l.cents / 100).toFixed(0)}`}</text>${wide > 34 ? `<text class="t" x="${n((a + z) / 2)}" y="${n(mid - r0 - 8)}" text-anchor="middle">${long} ft</text>` : ""}`;
      return `<g class="log m${mill}"><path class="wood" fill="url(#${id}${mill})" d="M${n(a)} ${n(mid - r0)}L${n(z)} ${n(mid - r1)}A${n(r1 * 0.3)} ${n(r1)} 0 0 1 ${n(z)} ${n(mid + r1)}L${n(a)} ${n(mid + r0)}Z"/><path class="barkline" d="${bark}"/><ellipse class="end" cx="${n(a)}" cy="${n(mid)}" rx="${n(r0 * 0.3)}" ry="${n(r0)}"/>${[0.7, 0.42, 0.16].map((k) => `<ellipse class="ring" cx="${n(a)}" cy="${n(mid)}" rx="${n(r0 * 0.3 * k)}" ry="${n(r0 * k)}"/>`).join("")}${flaw}${label}</g>`;
    });
    return pieces.reverse().join("");
  };
  const wood: [string, string, string][] = [["#f0b868", "#b87a35", "#4d2f14"], ["#cfd873", "#8a9a3e", "#38411a"], ["#8fc4dc", "#4e7f98", "#1f3541"], ["#7d776c", "#4c4740", "#211f1c"]];
  const paint = wood.map(([a, m, z], i) => `<linearGradient id="st${i}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${a}"/><stop offset=".34" stop-color="${m}"/><stop offset="1" stop-color="${z}"/></linearGradient>`).join("");
  const y1 = tallest + 62;
  const y2 = y1 + row;
  const head = (y: number, name: string, dollars: number, kind: string) =>
    `<text class="ts ${kind}" x="0" y="${n(y - tallest - 44)}">${name}</text><text class="price ${kind}" x="${w}" y="${n(y - tallest - 40)}" text-anchor="end">${usd(dollars)}</text>`;
  return `<svg class="chart buckmap" viewBox="0 0 ${w} ${n(h)}" height="${n(h)}" role="img" aria-label="The stem cut the best way is worth ${usd(b.best.dollars)}. Cut dearest log first it is worth ${usd(b.greedy.dollars)}."><defs>${paint}</defs>${head(y1, "The engine’s cuts", b.best.dollars, "won")}${lay(b.best.logs, y1, "st")}${head(y2, "Dearest log first", b.greedy.dollars, "lost")}${lay(b.greedy.logs, y2, "st")}</svg>`;
}
/** A count too long to read, as a number and a word. */
export function count(v: number) {
  for (const [size, name] of [[1e15, "quadrillion"], [1e12, "trillion"], [1e9, "billion"], [1e6, "million"]] as const) if (v >= size) return `${fmt(v / size, v / size < 10 ? 1 : 0)} ${name}`;
  return fmt(v);
}
export const ways = (b: Bucking) => `<b>${count(b.ways)}</b><span>ways to cut this stem into logs, and proof that none beats the top one</span>`;
export function said(b: Bucking) {
  const more = b.best.dollars - b.greedy.dollars;
  if (more < 0.005) return "<b>Here the dearest log first is also the best plan.</b> Move the flaw or a price and watch them part.";
  return `<b>${usd(more)} more from the same tree.</b> At 100 trees an acre on 40 acres that is $${fmt(more * 4000)}.`;
}

export default async function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const total = $(root, "[data-ways]");
  const answer = $(root, "[data-said]");
  const took = $(root, "[data-took]");
  const s: Stem = { ...start };
  let w = 0;
  let last: { b: Bucking; s: Stem } | undefined;
  const draw = () => {
    if (!last || !w) return;
    patch(host, view(last.b, last.s, w));
  };
  const go = latest(
    (at: Stem) => run(ask(at)),
    ({ value, took: ms }, at) => {
      last = { b: value, s: at };
      draw();
      patch(total, ways(value));
      patch(answer, said(value));
      took.textContent = `${fmt(value.considered)} logs priced in ${spent(ms)}`;
    },
  );
  const again = () => go({ ...s });
  const set = (key: keyof Stem) => (v: number) => {
    s[key] = v;
    again();
  };
  range(root, "dbh", (v) => `${v} in`, set("dbh"));
  const flaw = range(root, "flaw", (v) => (v ? `${v} ft up` : "none"), set("flaw"));
  for (const k of ["saw", "chip", "pulp"] as const) range(root, k, (v) => `$${v}`, set(k));

  /* The flaw can also be dragged along either stem. */
  let held = false;
  const drag = (event: PointerEvent) => {
    if (!last) return;
    const b = host.getBoundingClientRect();
    const feet = (last.b.widths.length - 1) / 2;
    const v = clamp(Math.round(((event.clientX - b.left - 20) / (b.width - 40)) * feet), 1, Math.min(60, feet - 1));
    if (v === s.flaw) return;
    flaw.set(v);
    set("flaw")(v);
  };
  host.addEventListener("pointerdown", (event) => {
    held = true;
    drag(event);
  });
  addEventListener("pointermove", (event: PointerEvent) => held && drag(event), { passive: true });
  addEventListener("pointerup", () => (held = false));
  addEventListener("pointercancel", () => (held = false));

  onWidth(host, (v) => {
    w = v;
    draw();
  });
  again();
}
