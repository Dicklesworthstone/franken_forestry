/** The picture beside each chapter's title. Each is drawn at build time from the same models and records as the figures below it. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { best } from "./figures/haul";
import { runs } from "./figures/rotation";
import { escape } from "./html";
import { loads, mills, worth } from "./model/dispatch";
import { dollars } from "./model/money";
import sabine from "./model/sabine.json";
import { bids, cases, settle } from "./model/sale";
import { START } from "./model/stand";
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

/** One tree for every second year, drawn to height, with its trunk ten times too wide so that it can be seen. */
export function strip() {
  const w = 600;
  const h = 268;
  const ground = 222;
  const scale = 2.2;
  const every = runs.thinned.filter((_, i) => i % 2 === 0);
  const x = (year: number) => 78 + ((year - START) / 48) * (w - 100);
  const trees = every.map((y) => {
    const cx = x(y.year);
    if (!y.height) return `<path class="stub" d="M${n(cx - 5)} ${ground}v-5h10v5z"/>`;
    const tall = Math.max(4, y.height * scale);
    const top = ground - tall;
    const crown = tall * (y.height > 30 ? 0.46 : 0.8);
    const wide = Math.max(3, Math.min(11, 2.5 + y.dbh * 0.62));
    const trunk = Math.max(1, y.dbh * 0.36);
    const lobes = [0, 0.3, 0.62].map((t, i) => {
      const r = wide * (0.55 + 0.24 * i);
      return `M${n(cx)} ${n(top + crown * t)}q${n(r * 1.1)} ${n(crown * 0.2)} ${n(r)} ${n(crown * 0.42)}h${n(-2 * r)}q${n(-r * 0.1)} ${n(-crown * 0.22)} ${n(r)} ${n(-crown * 0.42)}Z`;
    });
    return `<rect class="bole" x="${n(cx - trunk / 2)}" y="${n(top + crown * 0.5)}" width="${n(trunk)}" height="${n(tall - crown * 0.5)}"/><path class="crown" d="${lobes.join("")}"/>`;
  });
  const notes = ([[2026, "thin"], [2041, "cut"], [2057, "grow back"], [2073, "cut"]] as const).map(
    ([year, text]) => `<text class="t" x="${n(x(year))}" y="${ground + 20}" text-anchor="middle">${year}</text><text class="tm" x="${n(x(year))}" y="${ground + 37}" text-anchor="middle">${text}</text>`,
  );
  const grid = [0, 40, 80].map((ft) => `<path class="grid" d="M58 ${n(ground - ft * scale)}H${w}"/><text class="t" x="0" y="${n(ground - ft * scale + 4)}">${ft}${ft ? " ft" : ""}</text>`);
  return `<svg class="chart stripmap" viewBox="0 0 ${w} ${h}" role="img" aria-label="Mean tree height every second year from 2026 to 2074">${grid.join("")}${trees.join("")}${notes.join("")}</svg>`;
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
export const crates = table.module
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
    const list = crates.filter((c) => c.layer === id).sort((a, b) => b.lines - a.lines);
    return `<div class="plate" style="--k:${colour}"><p><b>${id}</b>${name}</p><ul>${list
      .map((c) =>
        c.at
          ? `<li class="done"><a href="https://github.com/Dicklesworthstone/franken_forestry/tree/main/${c.at}">${c.name}<em>${k(c.lines)}</em></a></li>`
          : `<li>${c.name}</li>`,
      )
      .join("")}</ul></div>`;
  }).join("")}<p class="stack-way" aria-hidden="true">imports only point down</p></div>`;
}
