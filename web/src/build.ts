import { blurbs } from "./blurbs";
import { calculator } from "./calculator";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { promisify } from "node:util";
import { brotliCompress, constants } from "node:zlib";
import { bytes as engineBytes, kilobytes } from "./engine/bake";
import { headline, home, homeNav } from "./home";
import { questions } from "./questions";
import { keep } from "./html";
import { origin, shell, type Shell } from "./layout";
import { bytes, definitions, entries, ref, render, version, words } from "./plan";
import { pictures } from "./pictures";
import { byContent, rename } from "./names";
import { library, missing, reader, readerDock, search } from "./reader";

const root = resolve(import.meta.dir, "..");
const standard = join(root, "out");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : standard;
// Pagefind needs a clean directory. Only the dedicated build output belongs
// to this script. Never recursively clear a path supplied by the caller.
if (out !== standard && existsSync(out) && readdirSync(out).length)
  throw Error("OUT_DIR must be empty or new");
if (out === standard && existsSync(standard)) rmSync(standard, { recursive: true, force: true });

function emit(path: string, data: string | Uint8Array) {
  const dest = join(out, path);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
}
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);
/** Files the build writes in place of their copy in static/. */
const built = new Map<string, string | Uint8Array>([[calculator.url, calculator.bytes]]);
// The home page's stylesheet, followed by each figure's own (static/fig/*.css), as one file.
const figDir = join(root, "static/fig");
built.set(
  "/home.css",
  [
    readFileSync(join(root, "static/home.css"), "utf8"),
    ...(existsSync(figDir) ? readdirSync(figDir).filter((f) => f.endsWith(".css")).sort() : []).map((f) =>
      readFileSync(join(figDir, f), "utf8"),
    ),
  ].join("\n"),
);
const versions = new Map<string, string>();
/** The address of a copy of a file in static/ or media/ (or built in its place) under /assets/, named for its content.
 *  The edge lets a browser keep anything there for a year, so a page after the first paints without asking for its
 *  stylesheet again, and since a name only ever holds one version, a deploy never mixes two. */
function asset(file: string) {
  if (!versions.has(file)) {
    const data = built.get(file) ?? readFileSync(join(root, file.startsWith("/media/") ? "" : "static", file));
    const dot = file.lastIndexOf(".");
    const path = `/assets${file.slice(0, dot)}-${hash(data)}${file.slice(dot)}`;
    emit(path, data);
    versions.set(file, path);
  }
  return versions.get(file)!;
}

/* ---------- Scripts ---------- */
const bundle = await Bun.build({
  entrypoints: [join(root, "src/client/home.ts"), join(root, "src/engine/worker.ts"), join(root, "src/figures/stepper.ts")],
  target: "browser",
  format: "esm",
  splitting: true,
  // FF_PROFILE=1 keeps names readable in a CPU profile.
  minify: !process.env.FF_PROFILE,
  naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
});
if (!bundle.success) throw new AggregateError(bundle.logs, "The figures did not bundle");
let client = "";
let worker = "";
let stepper = "";
const outputs = await Promise.all(
  bundle.outputs.map(async (file) => ({ file, name: file.path.replace(/^\.?\//, "").split("/").at(-1)!, text: await file.text() })),
);
if (outputs.some((o) => !o.name.endsWith(".js"))) throw Error("The bundle wrote something other than scripts");
// Named by content (names.ts): Bun's own names change with the folder the build runs in.
const renamed = byContent(outputs, hash);
for (const { file, name, text } of outputs) {
  const path = `/assets/${renamed.get(name)}`;
  if (file.kind === "entry-point") {
    if (path.startsWith("/assets/home-")) client = path;
    else if (path.startsWith("/assets/stepper-")) stepper = path;
    else worker = path;
  }
  emit(path, rename(text, renamed));
}
if (!client || !worker || !stepper) throw Error("Missing the home bundle, the engine's worker or the loader's");
/** The compiled Rust, under a name that changes with its contents. */
const engine = `/assets/engine-${hash(engineBytes)}.wasm`;
emit(engine, engineBytes);
/** The Rust that moves the 3D scenes. */
const machineBytes = readFileSync(join(root, "wasm/machines/ff_machines_bg.wasm"));
const machines = `/assets/machines-${hash(machineBytes)}.wasm`;
emit(machines, machineBytes);

/* ---------- Pages ---------- */
/** A page's share card, drawn by `bun run stills`. A page without one yet shows the home card. */
function share(id: string, alt: string): Shell["share"] {
  const file = (name: string) => {
    const path = `/media/share/${name}.jpg`;
    const disk = join(root, path);
    return existsSync(disk) ? `${path}?v=${hash(readFileSync(disk))}` : undefined;
  };
  const home = {
    src: file("home")!,
    wide: file("home-wide"),
    alt: `Rows of tall pines at dawn. Headline: Cut the forest here first. Beside it, a grid of 4,096 plans with the winner ringed, ${headline.race} an acre better than the usual plan.`,
  };
  if (id === "home") return home;
  const src = file(id);
  // X shows a 1200×600 card; every page has its own beside the 1200×630 one.
  return src ? { src, alt, wide: file(`${id}-wide`) } : home;
}
const page = (o: Omit<Shell, "version">) =>
  emit(`${o.path}index.html`, shell({ ...o, version: asset }));
const round = (v: number) => (Math.round(v / 1000) * 1000).toLocaleString("en-US");
// The class is set before the first paint, so that content waits for its entrance only where scripts run.
const js = `<script>document.documentElement.classList.add("js")</script>`;
// On a plain visit to the top of the home page, home.css skips laying out its far sections at first (client/home.ts).
// Not on a reload, a step back or a link to a place in the page: each goes straight to a scroll position, which sections
// still skipped would put somewhere else.
const later = `<script>try{var n=performance.getEntriesByType("navigation")[0];if(!location.hash&&n&&n.type==="navigate")document.documentElement.classList.add("later")}catch(e){}</script>`;
// The same for the text far down a section of the plan (site.css, reader.ts `far`), in Chromium only (userAgentData).
// Firefox does not scroll to a passage someone was linked to (#:~:text=) while it is skipped, and WebKit lands up to
// 4,300 px from one in a table not yet laid out; neither tells the page about such a link, so neither skips.
const laterText = later.replace('n.type==="navigate"', 'n.type==="navigate"&&navigator.userAgentData');
page({
  path: "/",
  share: share("home", ""),
  title: "FrankenForestry · Cut the forest here first",
  // The machine scenes' stills (figures/lib `rigStill`) are written into the figures' markup, which the browser runs too,
  // so they name media/ as it is; here they get the copies named for their content, which a browser keeps a year
  // instead of asking about again on each visit.
  body: keep(home({ ref, sections: entries.length - 1, words: round(words), asset })).replace(
    /\b(src|srcset)="(\/media\/[\w-]+\.(?:avif|webp))"/g,
    (_, attr: string, file: string) => `${attr}="${asset(file)}"`,
  ),
  nav: homeNav,
  head: `${js}${later}<meta name="ff-engine" content="${engine}" data-worker="${worker}"><meta name="ff-machines" content="${machines}" data-worker="${stepper}"><link rel="stylesheet" href="${asset("/home.css")}"><link rel="modulepreload" href="${client}"><script type="module" src="${client}" onerror="document.documentElement.classList.remove('js','later')"></script>`,
});
page({
  path: "/questions/",
  share: share("questions", "120 timber questions with the command to run, over a 3D scene of three mills and their trucks."),
  title: "Questions it can work through",
  description:
    "Worked examples for landowners, timber buyers, loggers, foresters and agent builders: bids, loans, dispatch, settlements, cruises, harvest timing and public forest data.",
  body: questions(),
  head: js,
  solid: true,
});
for (const entry of entries) {
  const { html, used } = render(entry);
  const cards: Record<string, [string, string]> = {};
  for (const id of used) {
    const d = definitions.get(id)!;
    cards[id] = [d.entry.label, d.text];
  }
  emit(`${entry.url}definitions.json`, JSON.stringify(cards));
  page({
    path: entry.url,
    share: share(entry.id, `${entry.label}, ${entry.title}. The section's name beside its drawing.`),
    title: `${entry.label} · ${entry.title}`,
    description: blurbs[entry.id] ?? (entry.summary || undefined),
    body: reader(entry, html),
    dock: readerDock(entry),
    head: js + laterText,
    solid: true,
  });
}
page({ path: "/plan/", share: share("library", "The full design, open to read, beside two shelves with a book for every section."), title: "The plan", description: `The full design of FrankenForestry in ${entries.length - 1} sections and appendices: tree growth, harvest schedules, mills, markets, risk, accounts and how an AI agent’s decisions would be scored.`, body: library(), head: js, solid: true });
page({ path: "/search/", share: share("search", "Search the whole plan, beside a magnifying glass over a pine in a dark forest."), title: "Search the plan", description: "Search every section of the FrankenForestry plan, from log rules and stumpage to harvest schedules and refusal codes.", body: search, head: js, solid: true });
emit("404.html", shell({ path: "/404/", share: share("home", ""), title: "Page not found", body: missing, head: js, solid: true, version: asset }));

/* ---------- Files ---------- */
for (const [path, svg] of pictures) emit(path, svg);
emit("plan.md", bytes);
// What the search palette can jump to without reading the index.
const NUMBERED = /^(\d+(?:\.\d+)+|[A-I]\.\d+(?:\.\d+)*)\.?\s+(.+)$/;
const jumps = entries.flatMap((e) => [
  [e.label, e.title, e.url],
  ...e.sub.flatMap((s) => {
    const m = s.title.match(NUMBERED);
    return m ? [[/^\d/.test(m[1]!) ? `§${m[1]}` : m[1]!, m[2]!, `${e.url}#${s.id}`]] : [];
  }),
]);
emit("jump.json", JSON.stringify({ sections: jumps, ids: Object.fromEntries([...definitions].map(([id, d]) => [id, d.href])) }));
cpSync(join(root, "static"), out, { recursive: true, filter: (from) => !from.startsWith(figDir) });
for (const [file, data] of built) emit(file, data);
if (existsSync(join(root, "media"))) cpSync(join(root, "media"), join(out, "media"), { recursive: true });
for (const [font, pkg, file] of [
  ["inter-latin", "inter", "inter-latin-opsz-normal"],
  ["inter-greek", "inter", "inter-greek-opsz-normal"],
  ["mono-latin", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
  ["mono-greek", "jetbrains-mono", "jetbrains-mono-greek-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`fonts/${font}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  if (!existsSync(join(out, `fonts/${pkg}-license.txt`))) emit(`fonts/${pkg}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
emit(
  "sitemap.xml",
  `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${[
    "/",
    "/questions/",
    "/plan/",
    "/search/",
    ...entries.map((e) => e.url),
  ]
    .map((p) => `<url><loc>${origin}${p}</loc></url>`)
    .join("")}</urlset>`,
);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
emit(
  "_headers",
  `/assets/*
  Cache-Control: public, max-age=31536000, immutable
/fonts/*
  Cache-Control: public, max-age=31536000, immutable
/assets/*.wasm
  Content-Type: application/wasm
/data/*
  Cache-Control: public, max-age=86400
/*
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
`,
);
console.log(
  `Built plan ${version}: ${entries.length} reader entries, ${definitions.size} linked identifiers, ${bytes.length} Markdown bytes, a ${kilobytes} KB engine.`,
);
if (process.argv.includes("--index")) await Bun.$`${join(root, "node_modules/.bin/pagefind")} --site ${out} --quiet`;

/* Each text file also goes out packed as tightly as brotli packs, beside it, and worker.js sends that copy to a browser
   that takes brotli. The edge packs on the fly, and less tightly: the engine goes out at 492 KB that packs to 387, the
   home page at 134 KB that packs to 100. The names must stay in step with PACKED in worker.js. */
const PACKED = /\.(html|js|css|wasm|json|svg|txt|xml|md)$/;
const pack = promisify(brotliCompress);
await Promise.all(
  [...new Bun.Glob("**/*").scanSync({ cwd: out })]
    .filter((path) => PACKED.test(path))
    .map(async (path) => {
      const raw = readFileSync(join(out, path));
      const params = { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: raw.length };
      writeFileSync(join(out, `${path}.br`), await pack(raw, { params }));
    }),
);
