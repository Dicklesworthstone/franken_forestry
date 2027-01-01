import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";
import { host, origin } from "./layout";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
const source = readFileSync(join(root, "../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md"));
assert(
  source.equals(readFileSync(join(out, "plan.md"))),
  "The Markdown download differs from the source.",
);

const pages = new Map<string, { links: Set<string>; ids: Set<string> }>();
let chapters = 0;
for (const path of new Bun.Glob("**/*.html").scanSync({ cwd: out })) {
  const url = "/" + path.replace(/index\.html$/, "");
  const links = new Set<string>();
  const ids = new Set<string>();
  const cards = new Map<string, string>();
  let titles = 0;
  let indexed = false;
  const page = new HTMLRewriter()
    .on("[id]", {
      element(el) {
        const id = el.getAttribute("id")!;
        assert(!ids.has(id), url + " repeats #" + id);
        ids.add(id);
      },
    })
    .on("[href], [src]", {
      element(el) {
        links.add((el.getAttribute("href") ?? el.getAttribute("src"))!);
      },
    })
    // A picture in media/ as it is (not a copy under /assets/ named for its content) is asked about again on each visit.
    .on("img[src], source[srcset]", {
      element(el) {
        for (const at of [el.getAttribute("src"), ...(el.getAttribute("srcset") ?? "").split(",")]) {
          const file = at?.trim().split(/\s+/)[0];
          assert(!file?.startsWith("/media/"), url + " shows " + file + " under its own name, not a copy in /assets/");
        }
      },
    })
    .on("meta[property], meta[name]", {
      element(el) {
        cards.set((el.getAttribute("property") ?? el.getAttribute("name"))!, el.getAttribute("content") ?? "");
      },
    })
    .on("h1", {
      element() {
        titles++;
      },
    })
    .on("[data-pagefind-body]", {
      element() {
        indexed = true;
      },
    })
    .transform(new Response(Bun.file(join(out, path))));
  await page.text();
  // A reader page marks both its heading and its text, and is still one entry in the index.
  if (indexed) chapters++;
  assert.equal(titles, 1, url + " needs one document title.");
  for (const key of ["og:image", "twitter:image"]) {
    const card = cards.get(key) ?? "";
    assert(card.startsWith(host + "/media/share/") && /\?v=\w+$/.test(card), url + " has no " + key);
    const bytes = readFileSync(join(out, new URL(card).pathname));
    assert(bytes.length > 20_000 && bytes[0] === 0xff && bytes[1] === 0xd8, card + " is not a JPEG");
    assert(cards.get(key + ":alt"), url + " does not describe " + key);
  }
  pages.set(url, { links, ids });
}

const kit = "/downloads/fforest-web-source.zip";
assert(pages.get("/")?.links.has(kit), "The browser client source should be downloadable from the home page.");
assert(pages.get("/")?.links.has("/downloads/ff-machines-source.zip"), "The physics source should be downloadable from the home page.");
assert(readFileSync(join(out, kit)).equals(readFileSync(join(root, "static", kit))), "Browser client source changed during the build.");

const calculator = readFileSync(join(out, "/downloads/timber-sale.zip"));
assert(calculator.length > 50_000 && calculator.toString("latin1", 0, 2) === "PK", "The calculator download is not a zip.");
assert(pages.get("/")?.links.has("/downloads/timber-sale.zip"), "The home page should offer the calculator.");

let checked = 0;
for (const [sourcePath, { links }] of pages) {
  for (const link of links) {
    const dest = new URL(link, origin + sourcePath);
    if (dest.origin !== origin) continue;
    const found = pages.get(dest.pathname);
    // The canonical on 404.html names the error route, which returns this same page.
    if (sourcePath === "/404.html" && dest.pathname === "/404/") continue;
    if (found && dest.hash) {
      assert(
        found.ids.has(decodeURIComponent(dest.hash.slice(1))),
        sourcePath + " links to missing " + dest.href,
      );
    } else if (!found) {
      assert(
        statSync(join(out, decodeURIComponent(dest.pathname)), { throwIfNoEntry: false })?.isFile(),
        sourcePath + " links to missing " + dest.href,
      );
    }
    checked++;
  }
}
const search = JSON.parse(readFileSync(join(out, "pagefind/pagefind-entry.json"), "utf8"));
assert.equal(search.languages.en.page_count, chapters, "Search missed reader entries.");
assert(chapters >= 50, "Review chapter coverage for this plan edition.");
console.log(
  "Checked " +
    chapters +
    " indexed reader entries, " +
    checked +
    " internal references and the exact Markdown download.",
);
