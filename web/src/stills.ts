/**
 * Renders the pictures that have to exist before a browser can draw anything: the hero's first frame, the truck's and
 * the loader's, and one share card per page. The forest in them is the site's own stand at different years,
 * photographed in Chrome from a build.
 *
 *   OUT_DIR=<build> bun src/stills.ts          # whatever is missing or whose text has changed
 *   OUT_DIR=<build> bun src/stills.ts --all    # everything, scenes photographed again
 */
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { art as draw } from "./art";
import * as bake from "./engine/bake";
import { cell } from "./figures/race";
import { tint } from "./pictures";
import { escape, mark } from "./layout";
import { entries } from "./plan";
import { count } from "./questions";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
// MEDIA_DIR tries the pictures out somewhere else.
const media = process.env.MEDIA_DIR ? resolve(process.env.MEDIA_DIR) : join(root, "media");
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
const HIDE = `header.top,.dock,.hero-copy,.console-wrap,.lineup::before,.lineup::after,.hero::after,.hero::before,.skip,.hud-card,.lineup img,.label3d{display:none!important}html{scroll-behavior:auto!important}body::before,body::after{display:none!important}.lineup canvas{opacity:1!important;transition:none!important}`;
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
/** The same photograph as AVIF, for the browsers that show it. Each poster's quality is the lowest that keeps it as close
 *  to the photograph as its WebP or closer, by ImageMagick's SSIM: 0.0395 against 0.0396 for the tall one, with 29% fewer
 *  bytes, and 0.0497 against 0.0515 for the wide one, with 17% fewer. Side by side it keeps bark the WebP smears. */
const avif = async (png: Buffer, path: string, quality: number) => {
  const run = Bun.spawn(["magick", "png:-", "-quality", String(quality), `avif:${path}`], { stdin: new Uint8Array(png), stderr: "pipe" });
  if (await run.exited) throw new Error(`ImageMagick could not write ${path}: ${await new Response(run.stderr).text()}`);
};
/** A copy of a still `width` pixels wide, which the home page blurs where the still will be until it has loaded. */
const tiny = async (poster: string, path: string, width: number) => {
  const page = await browser.newPage();
  const data = await page.evaluate(
    async ([src, w]) => {
      const img = new Image();
      img.src = `data:image/webp;base64,${src}`;
      await img.decode();
      const c = document.createElement("canvas");
      c.width = w;
      c.height = Math.round((w * img.height) / img.width);
      const g = c.getContext("2d")!;
      g.imageSmoothingQuality = "high";
      g.drawImage(img, 0, 0, c.width, c.height);
      return c.toDataURL("image/webp", 0.7).split(",")[1]!;
    },
    [readFileSync(poster).toString("base64"), width] as const,
  );
  // Chrome writes the canvas's sRGB profile into the file, half of it at this size, and a picture without a profile is
  // read as sRGB. Only the picture itself is kept.
  const file = Buffer.from(data, "base64");
  for (let i = 12; i < file.length; ) {
    const n = file.readUInt32LE(i + 4);
    const end = i + 8 + n + (n & 1);
    if (file.toString("latin1", i, i + 4) === "VP8 ") {
      const plain = Buffer.alloc(12 + end - i);
      plain.write("RIFFxxxxWEBP", "latin1");
      plain.writeUInt32LE(plain.length - 8, 4);
      file.copy(plain, 12, i, end);
      writeFileSync(path, plain);
      break;
    }
    i = end;
  }
  if (!existsSync(path)) throw new Error(`No picture in the copy of ${poster}`);
  await page.close();
};
/** The hero as it goes live, with no animation frame let run after that and nothing over it. Its stills are not loaded,
 *  so that its camera starts with its own lens. On a desktop the hero is made the window's height. */
async function first(w: number, h: number, scale: number) {
  const tall = w < 1000;
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: scale, isMobile: tall, hasTouch: tall });
  page.on("pageerror", (e) => console.log("pageerror:", String(e).slice(0, 200)));
  await page.route(/lineup[^/]*\.(webp|avif)$/, (r) => r.abort());
  await page.addInitScript((css) => {
    const next = window.requestAnimationFrame.bind(window);
    let held = false;
    window.requestAnimationFrame = (draw) => next((now) => (held ? undefined : draw(now)));
    new MutationObserver(() => (held ||= !!document.getElementById("fig-hero")?.hasAttribute("data-live"))).observe(document, {
      subtree: true,
      attributes: true,
      attributeFilter: ["data-live"],
    });
    const style = () => document.head.append(Object.assign(document.createElement("style"), { textContent: css }));
    document.addEventListener("readystatechange", style, { once: true });
  }, HIDE + (tall ? "" : FULL(h)));
  await page.goto(base, { waitUntil: "load" });
  await page.waitForSelector("#fig-hero[data-live]", { state: "attached", timeout: 120_000 });
  await page.waitForTimeout(400);
  return page;
}
// The hero's stills are its first frame, so that the canvas fades in over the same picture. Under 1000 px its box is
// always 1.02 times as wide as it is high, with the same camera at any width, so the one still taken in that box fits
// every phone. A desktop's box is the hero, which takes the window's height; its still is taken at 1920 x 1056, and a
// box of another shape starts with the lens that still was taken with (settle and lens in figures/lib.ts).
for (const [name, w, h, scale, small, quality] of [
  ["lineup", 1920, 1056, 1, 64, 62],
  ["lineup-tall", 561, 900, 2, 40, 55],
] as const) {
  const path = join(media, `${name}.webp`);
  const also = join(media, `${name}.avif`);
  const blur = join(media, `${name}-tiny.webp`);
  // Both come from one photograph, so a browser shows the same moment whichever it takes.
  const made = all || !existsSync(path) || !existsSync(also);
  if (made) {
    const page = await first(w, h, scale);
    const png = await page.locator(".lineup canvas").screenshot({ type: "png" });
    await webp(page, png, path, 0.78);
    await avif(png, also, quality);
    await page.close();
    console.log("poster", name, `${(statSync(path).size / 1024).toFixed(0)} KB, AVIF ${(statSync(also).size / 1024).toFixed(0)} KB`);
  }
  if (made || !existsSync(blur)) {
    await tiny(path, blur, small);
    console.log("poster", `${name}-tiny`, `${statSync(blur).size} bytes`);
  }
}

/* ---------- The machines, as they first appear ---------- */
// The truck's and the loader's scenes fade in over a still, and any other picture shows through the fade as a second
// machine out of place. So each still is the scene's own first frame, the one it draws as it goes live, kept on screen
// by letting no animation frame run after that. The wide ones are taken where the scene is widest, 2:1 at 1440 px; a
// narrower desktop box crops their sides, and so does the camera, which keeps its height of view there. Under 1000 px
// the scenes plant a lighter forest, so the middle ones are taken at 999 px and cropped the same way down to 768. The
// tall ones are taken at 440 px, the widest phone at which the camera stands as far back as it goes and so the same as
// on any narrower phone, which crops their sides too. The figures' markup (rigStill) takes the tall ones up to 500 px,
// as far as the camera keeps its view for a narrow box (from 442 px it stands nearer, by up to 11% at 500), and the
// middle ones up to 999. Between 501 and 767 the camera stands up to a third farther back than in the middle ones.
/** A photograph, `width` pixels wide. */
const shrink = async (png: Buffer, width: number) => {
  const run = Bun.spawn(["magick", "png:-", "-resize", `${width}x`, "png:-"], { stdin: new Uint8Array(png), stdout: "pipe", stderr: "pipe" });
  const data = Buffer.from(await new Response(run.stdout).arrayBuffer());
  if (await run.exited) throw new Error(`ImageMagick could not shrink a photograph: ${await new Response(run.stderr).text()}`);
  return data;
};
// Each AVIF's quality is the lowest that keeps it as close to the photograph as its WebP or closer, as for the posters:
// 23 to 25% fewer bytes for the truck, 16 to 18% for the loader.
for (const [fig, name, w, h, scale, width, quality] of [
  ["truck", "truck", 1440, 900, 1.5, 1600, 60],
  ["truck", "truck-mid", 999, 900, 1.75, 1600, 60],
  ["truck", "truck-tall", 440, 844, 1.75, 0, 60],
  ["loader", "loader", 1440, 900, 1.5, 1600, 60],
  ["loader", "loader-mid", 999, 900, 1.75, 1600, 60],
  ["loader", "loader-tall", 440, 844, 1.75, 0, 63],
] as const) {
  const path = join(media, `${name}.webp`);
  const also = join(media, `${name}.avif`);
  if (!all && existsSync(path) && existsSync(also)) continue;
  const tall = w < 640;
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: scale, isMobile: tall, hasTouch: tall });
  page.on("pageerror", (e) => console.log("pageerror:", String(e).slice(0, 200)));
  await page.addInitScript((id) => {
    const next = window.requestAnimationFrame.bind(window);
    let held = false;
    window.requestAnimationFrame = (draw) => next((now) => (held ? undefined : draw(now)));
    new MutationObserver(() => (held ||= !!document.getElementById(id)?.hasAttribute("data-live"))).observe(document, {
      subtree: true,
      attributes: true,
      attributeFilter: ["data-live"],
    });
  }, `fig-${fig}`);
  await page.goto(`${base}/#fig-${fig}`, { waitUntil: "load" });
  await page.addStyleTag({
    content: `html{scroll-behavior:auto!important}header.top,.dock,.hud-card,.rig-rate,.rig-still{visibility:hidden!important}#fig-${fig} .rig-view>canvas{opacity:1!important;transition:none!important}`,
  });
  await page.locator(`#fig-${fig} .rig-view`).scrollIntoViewIfNeeded();
  await page.waitForSelector(`#fig-${fig}[data-live]`, { state: "attached", timeout: 120_000 });
  await page.waitForTimeout(400);
  const frame = await page.locator(`#fig-${fig} .rig-view > canvas`).screenshot({ type: "png" });
  const png = width ? await shrink(frame, width) : frame;
  await webp(page, png, path, 0.78);
  await avif(png, also, quality);
  writeFileSync(join(art, `${name}.png`), png);
  await page.close();
  console.log("still", name, `${(statSync(path).size / 1024).toFixed(0)} KB, AVIF ${(statSync(also).size / 1024).toFixed(0)} KB`);
}

/** The two scenes the cards use: the stand at dawn, and the wood basket with its best plan under way. */
const shot = (name: string) => join(art, `${name}.png`);
if (all || !existsSync(shot("dawn"))) {
  const page = await open(1200, 630, 1.5);
  await at(page, 2022.4);
  await page.screenshot({ path: shot("dawn") });
  await page.close();
}
if (all || !existsSync(shot("basket"))) {
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 }, deviceScaleFactor: 1.5 });
  await page.goto(base, { waitUntil: "load" });
  await page.addStyleTag({
    content: `html{scroll-behavior:auto!important}header.top,.basket .hud-card,.wb-tag,.label3d{display:none!important}#fig-haul{border:0!important;border-radius:0!important}.wb-view{width:1200px!important;height:660px!important}`,
  });
  await page.evaluate(() => document.querySelector("#fig-haul .wb-view")!.scrollIntoView({ block: "start" }));
  await page.waitForSelector("#fig-haul[data-live]", { state: "attached" });
  await page.waitForTimeout(3500);
  await page.locator("#fig-haul .wb-view canvas").first().screenshot({ path: shot("basket") });
  await page.close();
}

/* ---------- Cards ---------- */
interface Card {
  id: string;
  eyebrow: string;
  title: string;
  tag: string;
  facts: string;
  colour: string;
}
/** Titles end where a card would have to shrink them: at a bracket, a colon or a list that runs on. */
const short = (t: string) => {
  const bare = t.replace(/ \(.+$/, "").replace(/`/g, "");
  if (bare.length <= 46) return bare;
  const cut = bare.split(/[:;]/)[0]!;
  if (cut.length <= 46 && cut.length > 7) return cut;
  return bare.split(/, | and /).slice(0, 2).join(" and ");
};
const words = (v: number) => `${v.toLocaleString("en-US")} words`;
const cards: Card[] = entries.map((e) => ({
  id: e.id,
  eyebrow: e.group === "Overview" ? "The plan" : e.group.replace(/ \(.+\)$/, ""),
  title: e.id === "introduction" ? "The whole plan" : short(e.title),
  tag: e.id === "introduction" ? "Introduction" : e.label,
  facts: e.id === "introduction" ? `${entries.length - 1} sections and appendices` : words(e.words),
  colour: tint(e.group),
}));
cards.push({ id: "library", eyebrow: "The plan", title: "The full design, open to read", tag: `${entries.length - 1} sections`, facts: words(Math.round(entries.reduce((n, e) => n + e.words, 0) / 1000) * 1000), colour: "#6fd6a0" });
cards.push({ id: "search", eyebrow: "Search", title: "Search the whole plan", tag: `${entries.length - 1} sections`, facts: "Runs in your browser", colour: "#6cc8f7" });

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
.site{padding:12px 6px;font:600 20px/1 Mono;color:#fff}
h1{font-weight:800;letter-spacing:-.052em;line-height:.99;padding-bottom:.08em}
h1 em{font-style:normal;background:linear-gradient(100deg,#e4f39a,#c3e069 28%,#e6b75c 62%,#d96f3d);-webkit-background-clip:text;color:transparent;padding:0 .06em .12em 0;margin-right:-.06em}`;
const foot = (...pills: string[]) => `<div class="foot">${pills.map((p, i) => `<span class="pill${i ? " b" : ""}">${escape(p)}</span>`).join("")}<span class="site">franken-forestry.com</span></div>`;
/** A section's own drawing fills the right of its card, in the colour of its part. */
const pageCard = (c: Card, h: number) => `<div class="card" style="--c:${c.colour};--h:${h}px"><style>
.back{position:absolute;inset:0;background:radial-gradient(620px 520px at 75% 48%,color-mix(in srgb,var(--c) 26%,transparent),transparent 72%),radial-gradient(900px 500px at 8% 112%,color-mix(in srgb,var(--c) 11%,transparent),transparent 70%)}
.grid{position:absolute;inset:0;background-image:linear-gradient(rgb(255 255 255/.045) 1px,transparent 1px),linear-gradient(90deg,rgb(255 255 255/.045) 1px,transparent 1px);background-size:60px 60px;mask-image:radial-gradient(760px 520px at 76% 48%,#000,transparent 78%)}
.drawing{position:absolute;right:16px;top:50%;width:${h > 615 ? 704 : 680}px;transform:translateY(-52%)}
.drawing svg{display:block;width:100%;height:auto;overflow:visible}
.veil{position:absolute;inset:0;background:linear-gradient(90deg,#060907 34%,rgb(6 9 7/.8) 46%,transparent 58%)}
.copy{position:absolute;left:64px;top:128px;bottom:128px;width:540px;display:flex;flex-direction:column;justify-content:center;z-index:2}
h1{margin-top:22px;text-wrap:balance}
</style><i class="back"></i><i class="grid"></i><div class="drawing">${draw(c.id, { colour: c.colour })}</div><div class="veil"></div><div class="brand">${mark}FrankenForestry</div><div class="copy"><p class="eyebrow">${escape(c.eyebrow)}</p><h1 data-fit>${escape(c.title.replace(/"([^"]+)"/g, "“$1”"))}</h1></div>${foot(c.tag, c.facts)}<i class="line"></i></div>`;
/** The home card: the headline over the dawn stand, and the engine's own race in the corner with the winner ringed. */
const [wx, wy] = cell(bake.race.finalists[0]!).map((v) => ((v + 0.5) / 64) * 100);
const gain = `+$${Math.round(bake.race.freshGain).toLocaleString("en-US")}`;
const homeCard = (h: number) => `<div class="card" style="--c:#c3e069;--h:${h}px"><style>
.art{width:1290px;max-width:none;left:-24px;height:${h + 26}px;filter:brightness(1.22) saturate(1.12) contrast(1.04)}
.sun{position:absolute;inset:0;mix-blend-mode:screen;background:radial-gradient(330px 220px at 71% 57%,rgb(255 178 84/.3),rgb(238 140 60/.1) 48%,transparent 76%)}
.veil{position:absolute;inset:0;background:linear-gradient(90deg,rgb(6 9 7/.95) 6%,rgb(6 9 7/.78) 34%,rgb(6 9 7/.18) 62%,transparent 76%),linear-gradient(0deg,rgb(6 9 7/.9),transparent 34%),linear-gradient(180deg,rgb(6 9 7/.55),transparent 22%)}
.copy{position:absolute;left:64px;top:${h > 615 ? 136 : 110}px;width:860px;z-index:2}
h1{margin-top:22px;font-size:122px;line-height:.94;text-shadow:0 6px 50px rgb(6 9 7/.7)}
h1 em{text-shadow:none}
.lead{margin-top:20px;font-size:29px;font-weight:550;line-height:1.28;letter-spacing:-.022em;color:#eef2e6;text-shadow:0 2px 18px #060907}
.plans{position:absolute;right:52px;bottom:44px;display:grid;grid-template-columns:150px auto;gap:20px;align-items:center;padding:14px 26px 14px 14px;border:1.5px solid rgb(195 224 105/.5);border-radius:28px;background:rgb(7 10 7/.84);box-shadow:0 30px 80px -10px #000;z-index:3}
.wall{position:relative;height:150px}
.wall img{display:block;width:100%;height:100%;border-radius:17px;image-rendering:pixelated;filter:brightness(1.35)}
.wall i{position:absolute;left:${wx!.toFixed(2)}%;top:${wy!.toFixed(2)}%;width:30px;height:30px;margin:-15px;border:4px solid #fff;border-radius:50%;box-shadow:0 0 0 4px rgb(6 9 7/.55),0 0 34px 8px rgb(233 242 143/.9)}
.plans b{display:block;font-size:64px;font-weight:800;line-height:.95;letter-spacing:-.055em;color:#e4f39a}
.plans span{display:block;margin-top:9px;font-size:22px;font-weight:550;line-height:1.24;letter-spacing:-.015em;color:#e9eee0}
</style><img class="art" src="${base}/.art/dawn.png"><div class="sun"></div><div class="veil"></div><div class="brand">${mark}FrankenForestry</div><div class="copy"><p class="eyebrow">A Rust engine for timberland</p><h1>Cut the forest<br><em>here first</em>.</h1><p class="lead">Grow it, thin it, sell it and haul it,<br>all in your browser.</p></div><div class="plans"><div class="wall"><img src="${bake.grid}"><i></i></div><div><b>${gain}</b><span>an acre, for the best<br>of 4,096 plans</span></div></div><div class="foot"><span class="site" style="padding-left:0">franken-forestry.com</span></div><i class="line"></i></div>`;
const asks = ["Which bid leaves the most cash?", "Which loads go to which mill?", "Did the mill pay for every truck?"];
const questionsCard = (h: number) => `<div class="card" style="--c:#ee9f5f;--h:${h}px"><style>
.art{width:1296px;max-width:none}
.veil{position:absolute;inset:0;background:linear-gradient(90deg,#060907 6%,rgb(6 9 7/.93) 32%,rgb(6 9 7/.45) 54%,transparent 74%),linear-gradient(0deg,rgb(6 9 7/.9),transparent 32%)}
.copy{position:absolute;left:64px;top:${h > 615 ? 126 : 112}px;width:640px;z-index:2}
h1{margin-top:18px;font-size:92px;line-height:.94}
.asks{display:grid;gap:9px;justify-items:start;margin-top:18px}
.asks span{padding:8px 16px;border:1.5px solid rgb(255 255 255/.2);border-radius:14px;background:rgb(8 11 8/.8);font-size:23px;font-weight:600;letter-spacing:-.02em;color:#f3f6ec}
</style><img class="art" src="${base}/.art/basket.png"><div class="veil"></div><div class="brand">${mark}FrankenForestry</div><div class="copy"><p class="eyebrow">With the command to run</p><h1><em>${count}</em> timber<br>questions</h1><div class="asks">${asks.map((a) => `<span>${a}</span>`).join("")}</div></div><div class="foot"><span class="site">franken-forestry.com/questions</span></div><i class="line"></i></div>`;

const manifestPath = join(dir, "manifest.json");
const manifest: Record<string, string> = existsSync(manifestPath) ? JSON.parse(readFileSync(manifestPath, "utf8")) : {};
// A card is redrawn when its markup changes. A change to the scenes themselves needs --all.
const key = (html: string) => Bun.hash((css + html).replaceAll(base, "")).toString(16);
const jobs = [{ id: "home", draw: homeCard }, { id: "questions", draw: questionsCard }, ...cards.map((c) => ({ id: c.id, draw: (h: number) => pageCard(c, h) }))];
const due = jobs.filter(
  ({ id, draw }) => all || manifest[id] !== key(draw(630)) || !existsSync(join(dir, `${id}.jpg`)) || !existsSync(join(dir, `${id}-wide.jpg`)),
);
const queue = [...due];
await Promise.all(
  Array.from({ length: Math.min(4, queue.length) }, async () => {
    // A page for each size: Chrome can be caught halfway through a resize, with the picture repeated down the card.
    const sizes = await Promise.all(
      ([["", 630], ["-wide", 600]] as const).map(async ([suffix, h]) => ({
        suffix,
        h,
        page: await browser.newPage({ viewport: { width: 1200, height: h }, deviceScaleFactor: 1 }),
      })),
    );
    for (let job = queue.shift(); job; job = queue.shift()) {
      for (const { suffix, h, page } of sizes) {
        await page.setContent(`<!doctype html><meta charset="utf-8"><style>${css}</style>${job.draw(h)}`, { waitUntil: "load" });
        await page.evaluate(async () => {
          await document.fonts.ready;
          await Promise.all([...document.images].map((i) => i.decode()));
          // The largest title that keeps its longest word whole and the block inside its column.
          const t = document.querySelector<HTMLElement>("[data-fit]");
          const box = t?.parentElement;
          if (t && box)
            for (let s = 100; s >= 40; s -= 2) {
              t.style.fontSize = `${s}px`;
              if (t.scrollWidth <= box.clientWidth && box.scrollHeight <= box.clientHeight) break;
            }
        });
        const quality = job.id === "home" || job.id === "questions" ? 90 : 86;
        const take = () => page.screenshot({ type: "jpeg", quality });
        let last = await take();
        for (let tries = 0; ; tries++) {
          const next = await take();
          if (next.equals(last)) break;
          if (tries > 5) throw Error(`The ${job.id} card never settles`);
          last = next;
        }
        writeFileSync(join(dir, `${job.id}${suffix}.jpg`), last);
      }
      manifest[job.id] = key(job.draw(630));
    }
    await Promise.all(sizes.map(({ page }) => page.close()));
  }),
);
writeFileSync(manifestPath, JSON.stringify(Object.fromEntries(Object.entries(manifest).sort()), null, 1) + "\n");
const size = jobs.flatMap(({ id }) => [id, `${id}-wide`]).reduce((n, id) => n + statSync(join(dir, `${id}.jpg`)).size, 0);
console.log(`${due.length * 2} cards drawn; ${jobs.length * 2} in media/share, ${(size / 1e6).toFixed(1)} MB.`);
await browser.close();
server.stop(true);
