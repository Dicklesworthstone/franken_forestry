/**
 * bun src/carry.ts [SITE] : run after the build and before `wrangler deploy`. A deploy serves exactly the files in out/,
 * and nearly every script's name changes with each build (a name carries a hash of the file, and so of the names of the
 * files it imports). A page opened before a deploy then finds the scripts of the figures it has not yet shown gone:
 * each such figure said "This didn't load" when scrolled to. This copies into out/ every file the live site's pages
 * use, directly or through the scripts they load, that has a hashed name this build lacks, with its packed copy, so a
 * page opened before the deploy keeps working after it. Carried files are used only by the version before, so the next
 * deploy does not carry them again: a page two deploys old is not covered.
 */
import { brotliDecompressSync } from "node:zlib";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { origin } from "./layout";

/** A file named by its contents, as the build names scripts, styles, WebAssembly and pictures: `name-hash.ext`. Only
 *  these are carried. Any other file of the same name in this build is its new version. */
const HASHED = /-[0-9a-z]{8,10}\.(js|css|wasm|avif|webp|png|jpg|svg|json|woff2)$/;
/** Files that name others. */
const TEXT = /\.(html|js|css|json)$/;
/** What the build also writes packed with brotli (build.ts, PACKED). */
const PACKED = /\.(html|js|css|wasm|json|svg|txt|xml|md)$/;
/** A path in a page, script or style: quoted, in a `url()`, or one of a `srcset`'s list. */
const REF = /["'(,\s](\.{0,2}\/[^"'()\s?#,]+)/g;

/** The files a text names, as paths on the site, resolved from where it is served. */
export function named(text: string, at: string, site: string) {
  const base = new URL(at, site);
  const paths = new Set<string>();
  for (const [, ref] of text.matchAll(REF)) {
    let url: URL;
    try {
      url = new URL(ref!, base);
    } catch {
      continue;
    }
    if (url.origin === base.origin && HASHED.test(url.pathname)) paths.add(url.pathname);
  }
  return paths;
}

/** Whether `packed` is `body` packed with brotli. */
function packs(packed: Uint8Array, body: Uint8Array) {
  try {
    return Buffer.from(brotliDecompressSync(packed)).equals(Buffer.from(body));
  } catch {
    return false;
  }
}

/** Copies into `out` what the pages at `site` use that `out` lacks; returns the paths carried. */
export async function carry(site: string, out: string, say: (line: string) => void = () => {}) {
  const get = async (path: string) => {
    const response = await fetch(new URL(path, site), { headers: { "user-agent": "franken-forestry-deploy" } });
    return response.ok ? new Uint8Array(await response.arrayBuffer()) : undefined;
  };
  const pages = [...new Bun.Glob("**/*.html").scanSync({ cwd: out })].map((p) => "/" + p.replace(/(^|\/)index\.html$/, "$1"));
  const wanted: string[] = [];
  const seen = new Set<string>();
  const want = (paths: Set<string>) => {
    for (const p of paths)
      if (!seen.has(p)) {
        seen.add(p);
        wanted.push(p);
      }
  };
  for (const page of pages) {
    const body = await get(page);
    if (body) want(named(new TextDecoder().decode(body), page, site));
  }
  const carried: string[] = [];
  while (wanted.length) {
    const path = wanted.shift()!;
    const file = join(out, decodeURIComponent(path));
    // Same name, same bytes: this build has it, and every file it names.
    if (existsSync(file)) continue;
    const body = await get(path);
    if (!body) {
      say(`not on ${site}: ${path}`);
      continue;
    }
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, body);
    carried.push(path);
    if (PACKED.test(path)) {
      // The packed copy goes too, if it is the same file.
      const packed = await get(path + ".br");
      if (packed && packs(packed, body)) writeFileSync(file + ".br", packed);
      else say(`no packed copy of ${path}`);
    }
    if (TEXT.test(path)) want(named(new TextDecoder().decode(body), path, site));
  }
  return carried;
}

if (import.meta.main) {
  const site = (process.argv[2] ?? origin).replace(/\/$/, "");
  const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : resolve(import.meta.dir, "../out");
  const carried = await carry(site, out, console.log);
  console.log(`Carried ${carried.length} files from ${site} into ${out}.`);
}
