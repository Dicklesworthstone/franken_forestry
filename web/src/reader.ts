import { art } from "./art";
import { blurbs } from "./blurbs";
import { escape, repo } from "./layout";
import { icon, title as heading } from "./parts";
import { picture, tint, wordmap } from "./pictures";
import { entries, groups, groupSlug, ref, version, type Entry } from "./plan";

const n = (v: number) => v.toLocaleString("en-US");
const short = (g: string) => g.split(" · ")[0]!;

/** Subsections for the contents lists. Long chapters list their top level only. */
function outline(entry: Entry) {
  const top = entry.sub.filter((s) => s.level === 2);
  const two = entry.sub.filter((s) => s.level <= 3);
  return two.length <= 60 ? two : top;
}
const contents = (entry: Entry) =>
  outline(entry)
    .map((s) => `<a href="#${s.id}"${s.level === 3 ? ' class="h3"' : ""}>${escape(s.title)}</a>`)
    .join("");

/** How tall a block of a section's text is at phone size (390 px), margins included, from its length: characters, or lines
 *  of code. Fitted to the plan's pages, with a median error of 4-9%. site.css keeps room by the same fit at each width. */
const TALL: Record<string, (length: number) => number> = {
  p: (n) => 31 + 0.68 * n,
  li: (n) => 9 + 0.77 * n,
  ol: (n) => 60 + 0.77 * n,
  table: (n) => 313 + 0.3 * n,
  code: (n) => 33 + 21.7 * n,
};
const VOID = new Set(["area", "br", "col", "hr", "img", "input", "source", "wbr"]);
const textLength = (html: string) => html.replace(/<[^>]*>/g, "").replace(/&#?\w+;/g, "x").length;

type Box = { tag: string; attrs: string; start: number; head: number; end: number; kids: Box[] };
/** The elements of well-formed markup, as a tree; null where a tag is left open or closed out of turn. */
function elements(html: string) {
  const root: Box = { tag: "", attrs: "", start: 0, head: 0, end: html.length, kids: [] };
  const open = [root];
  for (const m of html.matchAll(/<(\/?)([a-zA-Z][a-zA-Z0-9-]*)\b([^>]*)>/g)) {
    const [whole, close, tag, attrs] = m as unknown as [string, string, string, string];
    const at = m.index!;
    if (close) {
      const el = open.pop();
      if (el === root || el?.tag !== tag) return null;
      el.end = at + whole.length;
      continue;
    }
    const el: Box = { tag, attrs, start: at, head: at + 1 + tag.length, end: at + whole.length, kids: [] };
    open.at(-1)!.kids.push(el);
    if (!VOID.has(tag) && !attrs.endsWith("/")) open.push(el);
  }
  return open.length === 1 ? root.kids : null;
}

/** Gives each block of a section's text that starts more than 2,400 px down at phone size its length, as --len: each
 *  paragraph, item of a bulleted list, numbered list, table and listing, and within a long item that starts above, its
 *  own paragraphs and items. On a plain visit site.css leaves those unlaid, keeping about their room, until site.js
 *  marks them near; the blocks above are laid out with the page, as ever. Markup this cannot follow is left as it was. */
export function far(html: string) {
  const blocks = elements(html);
  if (!blocks) return html;
  const text = (el: Box) => textLength(html.slice(el.start, el.end));
  const marks: [at: number, length: number][] = [];
  let y = 0;
  const mark = (el: Box, kind: string, length: number) => {
    if (y >= 2400 && !el.attrs.includes("style=")) marks.push([el.head, length]);
    y += TALL[kind]!(length);
  };
  const items = (list: Box) => {
    y += 20;
    for (const li of list.kids) {
      if (li.tag !== "li") continue;
      const length = text(li);
      const parts = li.kids.filter((k) => k.tag === "p" || k.tag === "ul" || k.tag === "ol");
      if (y >= 2400 || TALL.li!(length) < 1200 || !parts.length) mark(li, "li", length);
      else {
        y += TALL.li!(length - parts.reduce((sum, k) => sum + text(k), 0));
        for (const k of parts) if (k.tag === "ul") items(k);
        else mark(k, k.tag, text(k));
      }
    }
  };
  for (const el of blocks) {
    if (el.tag === "ul") items(el);
    else if (el.tag === "p" || el.tag === "ol") mark(el, el.tag, text(el));
    else if (/\bclass="tablewrap\b/.test(el.attrs)) mark(el, "table", text(el));
    else if (/\bclass="code\b/.test(el.attrs)) mark(el, "code", (/<pre\b[^>]*>([\s\S]*?)<\/pre>/.exec(html.slice(el.start, el.end))?.[1] ?? "").split("\n").length);
    else y += el.tag === "h2" ? 131 : 40;
  }
  let out = "";
  let from = 0;
  for (const [at, length] of marks) {
    out += `${html.slice(from, at)} style="--len:${length}"`;
    from = at;
  }
  return out + html.slice(from);
}

export function reader(entry: Entry, html: string) {
  const i = entries.indexOf(entry);
  const before = entries[i - 1];
  const after = entries[i + 1];
  const part = entries.filter((e) => e.group === entry.group);
  const facts = [
    [entry.words, "words", "word"],
    [entry.sub.length, "subsections", "subsection"],
    [entry.tables, "tables", "table"],
    [entry.figures, "listings", "listing"],
  ] as const;
  const toc = contents(entry);
  const name = `${entry.label} · ${entry.title}`;
  const blurb = blurbs[entry.id];
  return `<header class="reader-head" style="--part:${tint(entry.group)}"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="reader-title" data-pagefind-body><nav class="crumbs" aria-label="Breadcrumb" data-pagefind-ignore><a href="/plan/">Plan library</a><span aria-hidden="true">/</span><a href="/plan/#${groupSlug(entry.group)}">${escape(short(entry.group))}</a><span aria-hidden="true">/</span><span>${escape(entry.label)}</span></nav><h1 data-pagefind-meta="title">${escape(entry.title)}</h1>${blurb ? `<p class="lede" data-pagefind-ignore>${escape(blurb)}</p>` : ""}<p class="facts" data-pagefind-ignore>${facts
    .filter(([v]) => v > 0)
    .map(([v, many, one]) => `<span><b>${n(v)}</b> ${v === 1 ? one : many}</span>`)
    .join("")}</p></div><div class="reader-art" aria-hidden="true">${art(entry.id, { colour: tint(entry.group) })}</div></div></header><div class="reader"><aside class="rail part" aria-label="This part of the plan" data-pagefind-ignore><p class="micro">${escape(entry.group)}</p><nav aria-label="Sections in this part">${part
    .map(
      (e) =>
        `<a href="${e.url}"${e === entry ? ' aria-current="page"' : ""}><b>${escape(e.label.replace("Appendix ", ""))}</b>${escape(e.title)}</a>`,
    )
    .join("")}</nav></aside>
<article class="reading" data-pagefind-body>${
    toc
      ? `<details class="inline-toc" id="contents" data-pagefind-ignore><summary>On this page<small>${outline(entry).length}</small></summary><div>${toc}</div></details>`
      : `<span id="contents"></span>`
  }<div class="prose">${far(html)}</div><nav class="neighbors" aria-label="Previous and next" data-pagefind-ignore>${
    before ? `<a class="prev" href="${before.url}" rel="prev"><small>Previous · ${escape(before.label)}</small>${escape(before.title)}</a>` : ""
  }${
    after ? `<a class="next" href="${after.url}" rel="next"><small>Next · ${escape(after.label)}</small>${escape(after.title)}</a>` : ""
  }</nav></article>${
    toc
      ? `<aside class="rail toc" aria-label="Contents" data-pagefind-ignore><p class="micro">On this page</p><nav aria-label="On this page: ${escape(name)}">${toc}</nav></aside>`
      : ""
  }</div>`;
}

export function readerDock(entry: Entry) {
  const i = entries.indexOf(entry);
  const before = entries[i - 1];
  const after = entries[i + 1];
  const step = (e: Entry | undefined, glyph: "left" | "right", label: string) =>
    e
      ? `<li><a href="${e.url}" aria-label="${label}: ${escape(`${e.label} ${e.title}`)}">${icon(glyph)}${label}</a></li>`
      : `<li><a href="/plan/">${icon("book")}Library</a></li>`;
  return `<li><a href="#contents" data-sheet>${icon("list")}Contents</a></li><li><a href="/search/" data-palette>${icon("search")}Search</a></li>${step(before, "left", "Previous")}${step(after, "right", "Next")}`;
}

const paths: [name: string, art: string, steps: [label: string, to: string][]][] = [
  ["New here", "1", [["Thesis", "1"], ["Bets", "2"], ["Readers", "3"], ["First forest", "5"]]],
  ["Growing and cutting", "15", [["Land", "13"], ["Growth", "14"], ["Regimes", "15"], ["Schedules", "16"], ["Woodflow", "17"]]],
  ["Mills, markets and value", "19", [["Mills", "18"], ["Markets", "19"], ["Valuation", "20"], ["Carbon", "22"]]],
  ["Risk, rules and the books", "21", [["Risk", "21"], ["Obligations", "23"], ["Field work", "24"], ["Accounting", "25"], ["Decisions", "26"]]],
  ["Evidence and refusals", "10", [["Claims", "7"], ["Units", "8"], ["Forecasts", "10"], ["Refusals", "11"], ["Ledger", "12"]]],
  ["Agents and engineering", "28", [["The gym", "27"], ["Authority", "28"], ["Commands", "29"], ["Crates", "31"], ["Testing", "35"]]],
];
const colourOf = (id: string) => tint(entries.find((e) => e.id === id)!.group);

/** The subsystems first, and the rules of the document last. */
const shelves = [...groups].sort((a, b) => Number(/^(Overview|Part 0)/.test(a)) - Number(/^(Overview|Part 0)/.test(b)));

export function library() {
  const total = entries.reduce((sum, e) => sum + e.words, 0);
  return `<section class="lib-head"><div class="lattice" aria-hidden="true"></div><span class="glow" style="width:40rem;height:40rem;left:-12rem;top:-14rem;background:#3f5a22" aria-hidden="true"></span><div class="wrap lib-grid"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>The plan, version ${version}</p><h1 class="d2">${heading("The *full design*.")}</h1><p class="lede">How a whole timber company can run on one engine, in ${entries.length - 1} sections and appendices: growth, harvest schedules, mills, markets, risk, law, accounts and the agents that act on them.</p><div class="cta"><a class="btn go" href="/search/" data-palette>${icon("search")}Search the text</a><a class="btn" href="/plan.md" download>Download Markdown${icon("down")}</a></div></div><div class="lib-map">${wordmap()}<p class="lib-note">One block for each section, sized by its share of ${n(total)} words.</p></div></div></section>
<div class="wrap"><h2 class="sr">Where to start</h2><div class="paths three">${paths
    .map(
      ([name, art, steps]) =>
        `<div class="path" style="--part:${colourOf(art)}"><span class="path-art">${picture(art, colourOf(art), false)}</span><div><h3>${name}</h3><p class="steps">${steps.map(([l, to]) => `<a class="tag" href="${ref(to)}">${l}</a>`).join("")}</p></div></div>`,
    )
    .join("")}</div>
<label class="filter" data-filter hidden>${icon("search")}<span class="sr">Filter sections by title</span><input type="search" placeholder="Filter by title or topic" autocomplete="off" spellcheck="false"><output aria-live="polite">${entries.length}</output></label>
<nav class="jump" aria-label="Parts">${shelves.map((g) => `<a class="tag" style="--part:${tint(g)}" href="#${groupSlug(g)}">${escape(short(g))}</a>`).join("")}</nav>${shelves
    .map((g) => {
      const list = entries.filter((e) => e.group === g);
      const [part, name] = g.split(" · ");
      return `<section class="shelf" id="${groupSlug(g)}" style="--part:${tint(g)}"><header><h2>${escape(name ?? part!)}</h2><span>${name ? `${escape(part!)} · ` : ""}${list.length} ${list.length === 1 ? "entry" : "entries"} · ${n(list.reduce((sum, e) => sum + e.words, 0))} words</span></header><div class="cards">${list
        .map(
          (e) =>
            `<a class="card drawn" href="${e.url}"><span class="card-art">${picture(e.id, tint(g))}</span><span class="row"><b>${escape(e.label)}</b><span>${n(e.words)} words</span></span><strong>${escape(e.title)}</strong><p>${escape(blurbs[e.id] ?? e.summary)}</p></a>`,
        )
        .join("")}</div></section>`;
    })
    .join("")}</div>`;
}

const ideas: [name: string, colour: string, terms: string[]][] = [
  ["Money", "#c3e069", ["stumpage", "land expectation value", "settlement", "haul cost"]],
  ["Trees", "#6fd6a0", ["site index", "thinning", "mortality", "self-thinning"]],
  ["Hazards and rules", "#fb7185", ["southern pine beetle", "wildfire", "endangered species", "buffer"]],
  ["Agents", "#b7a2fb", ["spending cap", "sealed worlds", "matched comparisons", "off switch"]],
];
// The small script runs before the first paint, so a search opened from a link never shows the suggestions first.
export const search = `<div class="wrap searchpage"><script>if(new URLSearchParams(location.search).get("q")?.trim())document.currentScript.parentNode.classList.add("asked")</script><div class="search-top"><h1 class="d2">${heading("Search *everything*.")}</h1><span class="search-art" aria-hidden="true">${art("search", { colour: "#6cc8f7" })}</span></div><form action="/search/" role="search"><div class="q">${icon("search")}<label class="sr" for="query">Search all sections and appendices</label><input type="search" id="query" name="q" placeholder="stumpage, thinning, haul, land expectation value" maxlength="240" aria-describedby="query-help" autocomplete="off" spellcheck="false" autofocus></div><small id="query-help">Put quotation marks around an exact phrase.</small></form><p id="status" role="status"></p><div id="results"></div><div class="ideas"><h2 class="sr">Searches to start from</h2>${ideas
  .map(([name, colour, terms]) => `<div style="--part:${colour}"><h3 class="micro">${name}</h3><p>${terms.map((t) => `<a class="tag" href="/search/?q=${encodeURIComponent(t).replaceAll("%20", "+")}">${t}</a>`).join("")}</p></div>`)
  .join("")}</div><noscript><p class="lede">Full-text search needs JavaScript. <a class="txt" href="/plan/">Browse the library instead.</a></p></noscript></div>`;

export const missing = `<div class="wrap simple"><p class="kick"><span class="joint" aria-hidden="true"></span>404</p><h1 class="d2">${heading("No such *page*.")}</h1><p class="lede">The address may be mistyped, or the page may have moved.</p><div class="cta"><a class="btn go" href="/">Go to the front page</a><a class="btn" href="/plan/">Open the plan</a><a class="btn" href="/search/" data-palette>${icon("search")}Search</a></div></div>`;
