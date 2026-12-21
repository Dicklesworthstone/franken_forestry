/**
 * Renders the pictures that have to exist before a browser can draw anything: the hero's first frame and one share
 * card per page. The forest in them is the site's own stand at different years, photographed in Chrome from a build.
 *
 *   OUT_DIR=<build> bun src/stills.ts          # whatever is missing or whose text has changed
 *   OUT_DIR=<build> bun src/stills.ts --all    # everything, scenes photographed again
 */
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { escape, mark } from "./layout";
import { entries, groups } from "./plan";
import { count } from "./questions";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
const media = join(root, "media");
const dir = join(media, "share");
// Photographs of the scenes are scratch and never ship.
const art = join(root, ".preview", "art");
mkdirSync(dir, { recursive: true });
mkdirSync(art, { recursive: true });
const all = process.argv.includes("--all");

const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch(request) {
    const pathname = decodeURIComponent(new URL(request.url).pathname);
    let path = pathname.startsWith("/.art/") ? join(art, pathname.slice(6)) : join(out, pathname);
    if (statSync(path, { throwIfNoEntry: false })?.isDirectory()) path = join(path, "index.html");
    return statSync(path, { throwIfNoEntry: false })?.isFile()
      ? new Response(Bun.file(path), { headers: { "access-control-allow-origin": "*" } })
      : new Response("Not found", { status: 404 });
  },
});
const base = `http://127.0.0.1:${server.port}`;
const browser = await chromium.launch({
  channel: "chrome",
  args: ["--use-gl=angle", "--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"],
});

/* ---------- The stand, photographed ---------- */
const HIDE = `header.top,.dock,.hero-copy,.console-wrap,.lineup::after,.hero::after,.hero::before,.skip,.hud-card,.lineup img{display:none!important}html{scroll-behavior:auto!important}body::before,body::after{display:none!important}.lineup canvas{opacity:1!important;transition:none!important}`;
const FULL = (h: number) =>
  `.hero{min-height:${h}px!important;height:${h}px;padding:0!important}.lineup{position:absolute!important;inset:0!important;margin:0!important;aspect-ratio:auto!important}`;
async function open(w: number, h: number, scale: number) {
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: scale });
  page.on("pageerror", (e) => console.log("pageerror:", String(e).slice(0, 200)));
  await page.goto(base, { waitUntil: "load" });
  await page.addStyleTag({ content: HIDE + FULL(h) });
  await page.waitForSelector("#fig-hero[data-live]", { state: "attached" });
  await page.waitForTimeout(900);
  return page;
}
/** Moves the stand to a moment by its own slider, which also stops it there. */
async function at(page: Page, year: number) {
  await page.evaluate((v) => {
    const input = document.querySelector<HTMLInputElement>('#fig-hero [data-range="clock"] input')!;
    input.value = String(v);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }, year);
  await page.waitForTimeout(500);
}
const webp = async (page: Page, png: Buffer, path: string, quality: number) => {
  const data = await page.evaluate(
    async ([src, q]) => {
      const img = new Image();
      img.src = `data:image/png;base64,${src}`;
      await img.decode();
      const c = document.createElement("canvas");
      c.width = img.width;
      c.height = img.height;
      c.getContext("2d")!.drawImage(img, 0, 0);
      return c.toDataURL("image/webp", q).split(",")[1]!;
    },
    [png.toString("base64"), quality] as const,
  );
  writeFileSync(path, Buffer.from(data, "base64"));
};
for (const [name, w, h, scale] of [
  ["lineup", 1920, 1056, 1],
  ["lineup-tall", 540, 590, 2],
] as const) {
  const path = join(media, `${name}.webp`);
  if (!all && existsSync(path)) continue;
  const page = await open(w, h, scale);
  await at(page, 2026);
  await webp(page, await page.screenshot({ type: "png" }), path, 0.78);
  await page.close();
  console.log("poster", name, `${(statSync(path).size / 1024).toFixed(0)} KB`);
}

/** Moments in the stand's life, each with something different to see. */
const MOMENTS: Record<string, number> = {
  dawn: 2026,
  felling: 2026.5,
  thinned: 2030,
  tall: 2040.9,
  stumps: 2041.95,
  seedlings: 2045.5,
  young: 2051,
  closing: 2058,
};
const shot = (name: string) => join(art, `${name}.png`);
const missing = Object.keys(MOMENTS).filter((m) => all || !existsSync(shot(m)));
if (missing.length) {
  const page = await open(1200, 630, 1.5);
  for (const name of missing) {
    await at(page, MOMENTS[name]!);
    await page.screenshot({ path: shot(name) });
  }
  await page.close();
}

/* ---------- Cards ---------- */
const GROUP = ["#c3e069", "#c3e069", "#6cc8f7", "#6fd6a0", "#b7a2fb", "#ee9f5f", "#fb7185", "#e6cf6c", "#8fd0c4"];
/** Sections with an obvious moment. The rest take turns. */
const CAST: Record<string, string> = {
  introduction: "dawn", "1": "dawn", "5": "tall", "14": "closing", "15": "felling", "16": "stumps", "17": "felling",
  "18": "stumps", "20": "tall", "21": "stumps", "22": "tall", "27": "dawn", "28": "thinned",
};
const turn = Object.keys(MOMENTS);
interface Card {
  id: string;
  eyebrow: string;
  title: string;
  tag: string;
  numeral: string;
  colour: string;
  art: string;
}
/** Titles end where a card would have to shrink them: at a bracket, a colon or a list that runs on. */
const short = (t: string) => {
  const bare = t.replace(/ \(.+$/, "").replace(/`/g, "");
  if (bare.length <= 46) return bare;
  const cut = bare.split(/[:;]/)[0]!;
  if (cut.length <= 46 && cut.length > 7) return cut;
  return bare.split(/, | and /).slice(0, 2).join(" and ");
};
const cards: Card[] = entries.map((e, i) => ({
  id: e.id,
  eyebrow: e.group === "Overview" ? "The plan" : e.group.replace(/ \(.+\)$/, ""),
  title: e.id === "introduction" ? "The whole plan" : short(e.title),
  tag: e.id === "introduction" ? "Introduction" : e.label,
  numeral: e.id.match(/^appendix-(.)$/)?.[1]?.toUpperCase() ?? (e.id === "introduction" ? "" : e.id),
  colour: GROUP[groups.indexOf(e.group)] ?? "#c3e069",
  art: CAST[e.id] ?? turn[i % turn.length]!,
}));
cards.push(
  { id: "questions", eyebrow: "Worked examples", title: `${count} timber questions, worked through`, tag: "Questions", numeral: "", colour: "#c3e069", art: "thinned" },
  { id: "library", eyebrow: "The plan", title: "The full design, open to read", tag: "Library", numeral: "", colour: "#6fd6a0", art: "closing" },
  { id: "search", eyebrow: "Search", title: "Search the whole plan", tag: "Search", numeral: "", colour: "#6cc8f7", art: "young" },
);

const css = `@font-face{font-family:Inter;src:url(${base}/fonts/inter-latin.woff2);font-weight:100 900}@font-face{font-family:Mono;src:url(${base}/fonts/mono-latin.woff2);font-weight:100 800}
*{box-sizing:border-box;margin:0}body{width:1200px;overflow:hidden;background:#060907;color:#fff;font-family:Inter;font-optical-sizing:auto;-webkit-font-smoothing:antialiased}
.card{position:relative;width:1200px;height:var(--h);overflow:hidden}
.art{position:absolute;inset:0;width:1200px;height:100%;object-fit:cover;filter:brightness(1.12) saturate(1.06)}
.brand{position:absolute;left:64px;top:48px;display:flex;align-items:center;gap:15px;font-size:29px;font-weight:800;letter-spacing:-.03em;z-index:2}
.mark{width:46px;height:46px;fill:none;stroke-linecap:round}.mark .bark,.mark .lit{stroke:#c3e069;stroke-width:2.6}.mark .ring{stroke:#e4b45c;stroke-width:1.4}.mark .pith{fill:#e4b45c}.mark .check{stroke:#060907;stroke-width:1.6}
.eyebrow{display:flex;align-items:center;gap:13px;font:600 18px/1.2 Mono;letter-spacing:.13em;text-transform:uppercase;color:color-mix(in srgb,var(--c) 78%,#fff)}
.eyebrow::before{content:"";width:11px;height:11px;border-radius:50%;background:var(--c);box-shadow:0 0 0 5px color-mix(in srgb,var(--c) 22%,transparent)}
.line{position:absolute;inset:auto 0 0;height:7px;background:linear-gradient(90deg,#c3e069,#ee9f5f 28%,#6fd6a0 52%,#6cc8f7 76%,#b7a2fb)}
.foot{position:absolute;left:64px;bottom:48px;display:flex;gap:12px;z-index:2}
.pill{font:600 19px/1 Mono;padding:12px 17px;border-radius:13px;border:1px solid color-mix(in srgb,var(--c) 44%,transparent);background:color-mix(in srgb,var(--c) 14%,#060907);color:color-mix(in srgb,var(--c) 50%,#fff)}
.pill.b{border-color:rgb(255 255 255/.16);background:rgb(9 13 10/.82);color:#d5dccb;font-weight:500}
h1{font-weight:800;letter-spacing:-.052em;line-height:.99;padding-bottom:.08em}
h1 em{font-style:normal;background:linear-gradient(100deg,#e4f39a,#c3e069 28%,#e6b75c 62%,#d96f3d);-webkit-background-clip:text;color:transparent;padding:0 .06em .12em 0;margin-right:-.06em}`;
const pageCard = (c: Card, h: number) => `<div class="card" style="--c:${c.colour};--h:${h}px"><style>
.veil{position:absolute;inset:0;background:linear-gradient(90deg,#060907 8%,rgb(6 9 7/.9) 36%,rgb(6 9 7/.35) 62%,transparent 82%),linear-gradient(0deg,rgb(6 9 7/.75),transparent 34%)}
.num{position:absolute;right:52px;bottom:-34px;font-size:${c.numeral.length > 2 ? 250 : c.numeral.length > 1 ? 330 : 400}px;line-height:1;font-weight:800;letter-spacing:-.07em;color:color-mix(in srgb,var(--c) 26%,transparent);z-index:1}
.copy{position:absolute;left:64px;top:122px;bottom:122px;width:690px;display:flex;flex-direction:column;justify-content:center;z-index:2}
h1{margin-top:22px;text-wrap:balance}
</style><img class="art" src="${base}/.art/${c.art}.png"><div class="veil"></div>${c.numeral ? `<span class="num">${c.numeral}</span>` : ""}<div class="brand">${mark}FrankenForestry</div><div class="copy"><p class="eyebrow">${escape(c.eyebrow)}</p><h1 data-fit>${escape(c.title)}</h1></div><div class="foot"><span class="pill">${escape(c.tag)}</span><span class="pill b">franken-forestry.com</span></div><i class="line"></i></div>`;
const homeCard = (h: number) => `<div class="card" style="--c:#c3e069;--h:${h}px"><style>
.veil{position:absolute;inset:0;background:linear-gradient(90deg,#060907 3%,rgb(6 9 7/.92) 28%,rgb(6 9 7/.4) 50%,transparent 66%),linear-gradient(0deg,rgb(6 9 7/.8),transparent 30%)}
.copy{position:absolute;left:64px;top:${h > 615 ? 142 : 130}px;width:800px;z-index:2}
h1{margin-top:24px;font-size:104px;line-height:.95}
</style><img class="art" src="${base}/.art/dawn.png"><div class="veil"></div><div class="brand">${mark}FrankenForestry</div><div class="copy"><p class="eyebrow">Free timber tools</p><h1>Run the<br>numbers <em>before<br>you cut</em>.</h1></div><div class="foot"><span class="pill">Bids, hauling, mill audits, harvest timing</span><span class="pill b">franken-forestry.com</span></div><i class="line"></i></div>`;

const manifestPath = join(dir, "manifest.json");
const manifest: Record<string, string> = existsSync(manifestPath) ? JSON.parse(readFileSync(manifestPath, "utf8")) : {};
// A card is redrawn when its markup changes. A change to the scenes themselves needs --all.
const key = (html: string) => Bun.hash((css + html).replaceAll(base, "")).toString(16);
const jobs = [{ id: "home", draw: homeCard }, ...cards.map((c) => ({ id: c.id, draw: (h: number) => pageCard(c, h) }))];
const due = jobs.filter(
  ({ id, draw }) => all || manifest[id] !== key(draw(630)) || !existsSync(join(dir, `${id}.jpg`)) || !existsSync(join(dir, `${id}-wide.jpg`)),
);
const queue = [...due];
await Promise.all(
  Array.from({ length: Math.min(4, queue.length) }, async () => {
    const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
    for (let job = queue.shift(); job; job = queue.shift()) {
      for (const [suffix, h] of [["", 630], ["-wide", 600]] as const) {
        await page.setViewportSize({ width: 1200, height: h });
        await page.setContent(`<!doctype html><meta charset="utf-8"><style>${css}</style>${job.draw(h)}`, { waitUntil: "load" });
        await page.evaluate(async () => {
          await document.fonts.ready;
          await Promise.all([...document.images].map((i) => i.decode()));
          // The largest title that keeps its longest word whole and the block inside its column.
          const t = document.querySelector<HTMLElement>("[data-fit]");
          const box = t?.parentElement;
          if (t && box)
            for (let s = 112; s >= 44; s -= 2) {
              t.style.fontSize = `${s}px`;
              if (t.scrollWidth <= box.clientWidth && box.scrollHeight <= box.clientHeight) break;
            }
        });
        await page.screenshot({ path: join(dir, `${job.id}${suffix}.jpg`), type: "jpeg", quality: job.id === "home" ? 90 : 84 });
      }
      manifest[job.id] = key(job.draw(630));
    }
    await page.close();
  }),
);
writeFileSync(manifestPath, JSON.stringify(Object.fromEntries(Object.entries(manifest).sort()), null, 1) + "\n");
const size = jobs.flatMap(({ id }) => [id, `${id}-wide`]).reduce((n, id) => n + statSync(join(dir, `${id}.jpg`)).size, 0);
console.log(`${due.length * 2} cards drawn; ${jobs.length * 2} in media/share, ${(size / 1e6).toFixed(1)} MB.`);
await browser.close();
server.stop(true);
