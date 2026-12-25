import { escape } from "./html";
import { icon } from "./parts";

export { escape };
export const origin = "https://franken-forestry.com";
/** Where this build is served. Link previews are fetched from here; the canonical address is always `origin`. */
export const host = process.env.SITE_ORIGIN?.replace(/\/$/, "") || origin;
export const repo = "https://github.com/Dicklesworthstone/franken_forestry";

/** The end of a sawn log: growth rings off centre and one drying check. site.js runs a light round the bark as the
 *  page scrolls; without scripts it is whole. */
export const mark = `<svg class="mark" viewBox="0 0 34 34" aria-hidden="true"><circle class="bark" cx="17" cy="17" r="14.6"/><circle class="lit" cx="17" cy="17" r="14.6" pathLength="100"/><circle class="ring" cx="16.6" cy="17.4" r="10.9"/><circle class="ring" cx="16.1" cy="17.9" r="7.3"/><circle class="ring" cx="15.7" cy="18.3" r="3.9"/><circle class="pith" cx="15.4" cy="18.6" r="1.3"/><path class="check" d="M17.6 16.4 26.3 7.7"/></svg>`;

export interface Shell {
  title: string;
  path: string;
  body: string;
  description?: string;
  /** The middle of the header: the chapters of the home page, or the site's sections. */
  nav?: string;
  dock?: string;
  head?: string;
  solid?: boolean;
  /** The page's share card, with its content hash, and what it shows. */
  share: { src: string; wide?: string; alt: string };
  version: (file: string) => string;
}

const site = (path: string, inMenu = false) =>
  [
    ["/", "Overview"],
    ["/questions/", "Questions"],
    ["/plan/", "The plan"],
    ["/search/", "Search"],
  ]
    .filter(([to]) => !(inMenu && path === "" && to === "/"))
    .map(
      ([to, label]) =>
        `<a href="${to}"${path === to || (to === "/plan/" && path.startsWith("/plan/")) ? ' aria-current="page"' : ""}><span class="joint" aria-hidden="true"></span>${label}</a>`,
    )
    .join("");

export const DESCRIPTION =
  "Grow a real pine stand tree by tree, race 4,096 ways to manage it, cut a stem, route the trucks and audit the mill. The Rust engine runs in your browser, on public forest data.";

/** The Greek faces carry U+0370 to U+03FF alone. A browser fetches one only when its first layout meets such a letter,
 *  and once it arrives lays out and shapes the whole page again: 100 ms of CPU for the bead table, at desktop speed. A
 *  page that has such letters fetches its Greek faces from the start, the mono one for letters in code and Inter's for
 *  the rest. */
const GREEK = /[\u0370-\u03ff]/;
const fonts = (body: string) => {
  const text = body.replace(/<(script|style)\b[\s\S]*?<\/\1>/g, "");
  const code = /<code\b[^>]*>([\s\S]*?)<\/code>/g;
  const inCode = [...text.matchAll(code)].map((m) => m[1]!.replace(/<[^>]*>/g, "")).join("");
  const rest = text.replace(code, "").replace(/<[^>]*>/g, "");
  return ["inter-latin", "mono-latin", ...(GREEK.test(rest) ? ["inter-greek"] : []), ...(GREEK.test(inCode) ? ["mono-greek"] : [])]
    .map((font) => `<link rel="preload" href="/fonts/${font}.woff2" as="font" type="font/woff2" crossorigin>`)
    .join("");
};

export function shell(o: Shell) {
  const description = o.description ?? DESCRIPTION;
  const full = o.path === "/" ? o.title : `${o.title} · FrankenForestry`;
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#060907"><title>${escape(full)}</title><meta name="description" content="${escape(description)}"><link rel="canonical" href="${origin + o.path}"><meta property="og:type" content="website"><meta property="og:site_name" content="FrankenForestry"><meta property="og:title" content="${escape(full)}"><meta property="og:description" content="${escape(description)}"><meta property="og:url" content="${host + o.path}"><meta property="og:image" content="${host + o.share.src}"><meta property="og:image:type" content="image/jpeg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="${escape(o.share.alt)}"><meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="${escape(full)}"><meta name="twitter:description" content="${escape(description)}"><meta name="twitter:image" content="${host + (o.share.wide ?? o.share.src)}"><meta name="twitter:image:alt" content="${escape(o.share.alt)}"><link rel="icon" href="/icon.svg" type="image/svg+xml">${fonts(o.body)}<link rel="stylesheet" href="${o.version("/site.css")}">${o.head ?? ""}<script type="module" src="${o.version("/site.js")}"></script></head>
<body class="${[o.solid && "solid", o.dock && "docked"].filter(Boolean).join(" ")}"><a class="skip" href="#main">Skip to content</a><header class="top"><div class="bar"><a href="/" class="brand">${mark}FrankenForestry</a><nav class="chapters" aria-label="${o.nav ? "Chapters" : "Site"}">${o.nav ?? site(o.path)}</nav><div class="tools"><a class="find" href="/search/" data-palette aria-label="Search the plan">${icon("search")}<span>Search</span><kbd>/</kbd></a><a class="btn go sm" href="${repo}">GitHub${icon("out")}</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${o.nav ? o.nav + site("", true) : site(o.path, true)}<a class="btn go" href="${repo}">GitHub${icon("out")}</a></nav></details></div></div><span class="progress" aria-hidden="true"><i></i></span></header>
<main id="main">${o.body}</main><footer class="end"><div class="wrap"><a href="/" class="brand">${mark}FrankenForestry</a><span>Forest plots, county estimates and laser surveys from the US Forest Service and USGS. Roads from the Census Bureau. Timber prices from Texas A&amp;M Forest Service.</span><a href="/questions/">Questions</a><a href="/plan/">The plan</a><a href="/plan.md" download>Markdown</a><a href="${repo}">GitHub</a></div></footer>${o.dock ? `<nav class="dock" aria-label="Quick navigation"><ul>${o.dock}</ul></nav>` : ""}</body></html>`;
}
