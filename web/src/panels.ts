/** The picture beside each chapter's title. Each is drawn at build time from the same models and records as the figures below it. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { best } from "./figures/haul";
import { grown } from "./engine/bake";
import { escape } from "./html";
import { plot, remeasured, START } from "./model/acre";
import { loads, mills, worth } from "./model/dispatch";
import { dollars } from "./model/money";
import sabine from "./model/sabine.json";
import { bids, cases, settle } from "./model/sale";
import { families } from "./refusals";

const root = join(import.meta.dir, "../..");
const n = (v: number) => v.toFixed(1);

/** Where the money from each bid goes, averaged over the three volume cases. */
export function money() {
  const PARTS = [["keep", "You keep"], ["logging", "Loggers"], ["trucks", "Truckers"], ["commission", "Commission"], ["setup", "Fixed costs"]] as const;
  const rows = Object.entries(bids).map(([name, bid]) => {
    const mean = (pick: (f: ReturnType<typeof settle>) => number) =>
      Object.values(cases).reduce((s, c) => s + (c.weight / 10_000) * pick(settle(bid, c.quantities)), 0);
    const part = { keep: mean((f) => f.net), logging: mean((f) => f.logging), trucks: mean((f) => f.haul), commission: mean((f) => f.commission), setup: bid.fixed };
    return { name, gross: mean((f) => f.gross), part };
  });
  rows.sort((a, b) => b.gross - a.gross);
  const most = rows[0]!.gross;
  return `<div class="flowbars">${rows
    .map(
      (r) =>
        `<div><p><span><b>${r.name}</b> pays ${dollars(r.gross, 0)}</span><em>${dollars(r.part.keep, 0)}</em></p><div class="flowbar" style="width:${((r.gross / most) * 100).toFixed(1)}%">${PARTS.filter(([k]) => r.part[k] > 0)
          .map(([k]) => `<i class="${k}" style="flex:${Math.round(r.part[k] / 100)} 1 0"></i>`)
          .join("")}</div></div>`,
    )
    .join("")}</div><ul class="swatches">${PARTS.map(([k, label]) => `<li class="${k}">${label}</li>`).join("")}</ul>`;
}

/** What every load would earn at every mill, with the crew's list and the best plan marked. */
export function earns() {
  const all = loads.flatMap((l) => mills.filter((m) => m.limits[l.product]).map((m) => worth(l.id, m.name)));
  const top = Math.max(...all);
  const cells = mills.map(
    (m) =>
      `<span class="m">${m.name}</span>${loads
        .map((l) => {
          if (!m.limits[l.product]) return `<span class="c no"></span>`;
          const v = Math.round((worth(l.id, m.name) / top) * 88);
          // Above 63% the cell is bright enough that dark figures read better than white ones.
          return `<span class="c${v > 63 ? " hi" : ""}${best.plan[l.id] === m.name ? " best" : ""}${l.current === m.name ? " now" : ""}" style="--v:${v}%"><b>${Math.round(worth(l.id, m.name) / 100)}</b></span>`;
        })
        .join("")}`,
  );
  return `<div class="heat" role="img" aria-label="What each of the twelve loads earns at each mill"><span class="h"></span>${loads.map((l) => `<span class="h"><b>${l.id.slice(1)}</b></span>`).join("")}${cells.join("")}</div><ul class="swatches heatkeys"><li class="now">The crew’s list</li><li class="best">Best plan</li><li class="no">Not taken there</li></ul>`;
}

/** Plot 55 by trunk width in February 2025: what the crew's tapes said, beside what the engine had grown from 2019. */
export function visit() {
  const [w, h, ground] = [600, 268, 214];
  const crew = new Map<number, number>();
  const ours = new Map<number, number>();
  const add = (to: Map<number, number>, width: number, trees: number) => to.set(Math.round(width), (to.get(Math.round(width)) ?? 0) + trees);
  for (const t of plot.trees) if (t[4]) add(crew, t[4], t[3]!);
  const from = (remeasured.year - START) * grown.count * 4;
  for (let i = from; i < from + grown.count * 4; i += 4) add(ours, grown.each[i]!, grown.each[i + 2]!);
  const widths = [...crew.keys(), ...ours.keys()];
  const [lo, hi] = [Math.min(...widths), Math.max(...widths)];
  const most = Math.max(...crew.values(), ...ours.values());
  const step = (w - 46) / (hi - lo + 1);
  const tall = (v: number) => (v / most) * (ground - 34);
  const bars = Array.from({ length: hi - lo + 1 }, (_, k) => {
    const x = 46 + k * step;
    const bar = (v: number, dx: number, kind: string) =>
      v ? `<rect class="${kind}" x="${n(x + dx)}" y="${n(ground - tall(v))}" width="${n(step * 0.4)}" height="${n(tall(v))}" rx="3"/>` : "";
    return `${bar(crew.get(lo + k) ?? 0, step * 0.08, "crewbar")}${bar(ours.get(lo + k) ?? 0, step * 0.52, "ourbar")}<text class="t" x="${n(x + step / 2)}" y="${ground + 19}" text-anchor="middle">${lo + k}</text>`;
  });
  const lines = [0, 50, 100, 150, 200]
    .filter((v) => v <= most)
    .map((v) => `<path class="grid" d="M40 ${n(ground - tall(v))}H${w}"/><text class="t" x="32" y="${n(ground - tall(v) + 4)}" text-anchor="end">${v}</text>`);
  return `<svg class="chart visitmap" viewBox="0 0 ${w} ${h}" role="img" aria-label="Trees an acre by trunk width in 2025, as measured by a crew and as grown by the engine from the 2019 visit"><text class="tm" x="0" y="14">Trees an acre</text>${lines.join("")}${bars.join("")}<text class="tm" x="${w}" y="${h - 14}" text-anchor="end">Trunk width at chest height, inches</text></svg><ul class="swatches"><li style="--k:#f3f6ec">Measured by the crew</li><li style="--k:#6fd6a0">Grown by the engine from 2019</li></ul>`;
}

/** The canopy before and after the thinning: the share of first returns in each two-metre layer, and the share that found the ground. */
export function canopy() {
  const w = 600;
  const h = 340;
  const layers = 16;
  const row = 16;
  const cx = w / 2;
  /** Half the gutter the height labels stand in; phones draw them larger. */
  const gap = 38;
  const reach = cx - gap - 60;
  const top = Math.max(...sabine.before.bins.slice(1), ...sabine.after.bins.slice(1));
  const base = 34 + (layers - 1) * row;
  const tint = (i: number) => `color-mix(in srgb, #edf299 ${Math.round(Math.min(1, i / 14) * 100)}%, #3d7d66)`;
  const pct = (v: number) => `${(v * 100).toFixed(0)}%`;
  const bars = Array.from({ length: layers - 1 }, (_, k) => {
    const i = k + 1;
    const y = base - i * row;
    const a = (sabine.before.bins[i]! / top) * reach;
    const b = (sabine.after.bins[i]! / top) * reach;
    const label = i === 13 ? `<text class="tw" x="${n(cx - gap - 8 - a)}" y="${n(y + 12.5)}" text-anchor="end">${pct(sabine.before.bins[i]!)}</text><text class="tw" x="${n(cx + gap + 8 + b)}" y="${n(y + 12.5)}">${pct(sabine.after.bins[i]!)}</text>` : "";
    return `<rect x="${n(cx - gap - a)}" y="${n(y)}" width="${n(Math.max(1.5, a))}" height="${row - 3}" rx="2.5" fill="${tint(i)}"/><rect x="${n(cx + gap)}" y="${n(y)}" width="${n(Math.max(1.5, b))}" height="${row - 3}" rx="2.5" fill="${tint(i)}"/>${i % 5 === 0 ? `<text class="t" x="${cx}" y="${n(y + 11.5)}" text-anchor="middle">${i * 2} m</text>` : ""}${label}`;
  });
  const [g, k] = [sabine.before.bins[0]!, sabine.after.bins[0]!];
  const full = cx - gap;
  const y = base + 14;
  const soil = `<rect class="soil rest" x="0" y="${y}" width="${full}" height="16" rx="3"/><rect class="soil" x="${n(full * (1 - g))}" y="${y}" width="${n(full * g)}" height="16" rx="3"/><rect class="soil rest" x="${cx + gap}" y="${y}" width="${full}" height="16" rx="3"/><rect class="soil" x="${cx + gap}" y="${y}" width="${n(full * k)}" height="16" rx="3"/><text class="tm" x="${full}" y="${y + 37}" text-anchor="end">${pct(g)} reached the ground</text><text class="tm" x="${cx + gap}" y="${y + 37}">${pct(k)} reached the ground</text>`;
  return `<svg class="chart canopymap" viewBox="0 0 ${w} ${h}" role="img" aria-label="Share of laser returns by height, before and after the thinning. ${pct(g)} reached the ground before and ${pct(k)} after."><text class="ts" x="${full}" y="16" text-anchor="end">Before</text><text class="ts" x="${cx + gap}" y="16">After</text>${bars.join("")}${soil}</svg>`;
}

/** Every refusal the registry holds, one square each. */
export const wall = () =>
  `<div class="wall">${families
    .map(
      (f) =>
        `<div style="--k:${f.colour}"><p><b>${f.code}xx</b>${escape(f.name)}</p><span role="img" aria-label="${f.rows.length} refusals">${f.rows.map((r) => `<i${r.fix_hint ? "" : ' class="bare"'} title="${escape(`${r.code.slice(-3)} ${r.short}`)}"></i>`).join("")}</span></div>`,
    )
    .join("")}</div><ul class="swatches wallkeys"><li>Comes with a written fix</li><li class="bare">Code and name only</li></ul>`;

/* ---------- The code ---------- */
const LAYERS: [id: string, name: string, colour: string][] = [
  ["U", "What you type", "#fb7185"],
  ["E", "Runs and bridges", "#b7a2fb"],
  ["V", "Reading outside data", "#8fd0c4"],
  ["S1", "Records and authority", "#6cc8f7"],
  ["K4", "Value and scoring", "#c3e069"],
  ["K3", "Harvest schedules", "#a9d977"],
  ["K2", "Mills, markets, roads", "#e6cf6c"],
  ["K1", "Growth and hazards", "#6fd6a0"],
  ["K0", "Claims and land", "#e4b45c"],
  ["S0", "Numbers and units", "#ee9f5f"],
];
const table = Bun.TOML.parse(readFileSync(join(root, "registries/layers.toml"), "utf8")) as { module: { path: string; layer: string }[] };
function lines(dir: string): number {
  let sum = 0;
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.isDirectory()) sum += e.name === "target" ? 0 : lines(join(dir, e.name));
    else if (e.name.endsWith(".rs")) sum += readFileSync(join(dir, e.name), "utf8").split("\n").length - 1;
  }
  return sum;
}
const home = (name: string) => [`crates/${name}`, `ingest/crates/${name}`].find((d) => existsSync(join(root, d, "Cargo.toml")));
const crates = table.module
  .filter((m) => !m.path.includes("::") && m.path.startsWith("fforest-"))
  .map((m) => {
    const at = home(m.path);
    return { name: m.path.replace("fforest-", ""), layer: m.layer, at, lines: at ? lines(join(root, at)) : 0 };
  });
export const built = crates.filter((c) => c.at);
export const rust = built.reduce((s, c) => s + c.lines, 0);
const k = (v: number) => (v >= 1000 ? `${Math.round(v / 1000)}k` : String(v));
const tint = (layer: string) => LAYERS.find(([id]) => id === layer)?.[2] ?? "#a0ad98";

export function sizes() {
  const list = [...built].sort((a, b) => b.lines - a.lines);
  const top = list[0]!.lines;
  return `<ul class="crates">${list.map((c) => `<li style="--k:${tint(c.layer)}">${c.name}<i style="width:${Math.max(1.5, (c.lines / top) * 100).toFixed(1)}%"></i><em>${k(c.lines)}</em></li>`).join("")}</ul>`;
}
/** The crates by layer. A crate may only import from its own layer or one below it. */
export function layers() {
  return `<div class="stack">${LAYERS.map(([id, name, colour]) => {
    const list = built.filter((c) => c.layer === id).sort((a, b) => b.lines - a.lines);
    const most = Math.max(...LAYERS.map(([l]) => built.filter((c) => c.layer === l).reduce((s, c) => s + c.lines, 0)));
    if (!list.length) return "";
    return `<div class="plate" style="--k:${colour}"><p><b>${id}</b>${name}</p><ul>${list
      .map((c) => `<li class="done" style="--w:${((c.lines / most) * 100).toFixed(1)}%"><a href="https://github.com/Dicklesworthstone/franken_forestry/tree/main/${c.at}">${c.name}<em>${k(c.lines)}</em></a></li>`)
      .join("")}</ul></div>`;
  }).join("")}<p class="stack-way" aria-hidden="true">imports only point down</p></div>`;
}
/** Layers that hold code. */
export const plates = new Set(built.map((c) => c.layer)).size;
