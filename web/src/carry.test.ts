import { afterAll, beforeAll, expect, test } from "bun:test";
import { brotliCompressSync } from "node:zlib";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { carry, named } from "./carry";

/** The site as the last deploy left it. */
const live: Record<string, string> = {
  "/index.html": `<link rel="stylesheet" href="/assets/site-aaaaaaaa11.css"><script type="module" src="/assets/site-bbbbbbbb22.js"></script>
    <img srcset="/assets/media/a-cccccccc33.avif 1x, /assets/media/a-dddddddd44.avif 2x"><a href="/plan.md">plan</a><a href="https://elsewhere.example/x-eeeeeeee55.js">x</a>`,
  "/plan/index.html": `<script type="module" src="/assets/site-bbbbbbbb22.js"></script>`,
  "/assets/site-aaaaaaaa11.css": `@font-face { src: url(/fonts/inter-ffffffff66.woff2) }`,
  "/assets/site-bbbbbbbb22.js": `import("./hero-gggggggg.js"); import("./kept-hhhhhhhh.js");`,
  "/assets/hero-gggggggg.js": `new URL("./machines-iiiiiiii77.wasm", import.meta.url); import("../assets/gone-jjjjjjjj.js");`,
  "/assets/kept-hhhhhhhh.js": `import("./only-kept-kkkkkkkk.js");`,
  "/assets/only-kept-kkkkkkkk.js": `the new build has kept-hhhhhhhh.js, so this is never asked for`,
  "/assets/machines-iiiiiiii77.wasm": "\0asm",
  "/assets/media/a-cccccccc33.avif": "small",
  "/assets/media/a-dddddddd44.avif": "large",
  "/fonts/inter-ffffffff66.woff2": "font",
  "/plan.md": "the plan",
};
/** Packed copies the site serves, one of them not of its file. */
const packed: Record<string, Uint8Array> = {
  "/assets/site-bbbbbbbb22.js.br": brotliCompressSync(live["/assets/site-bbbbbbbb22.js"]!),
  "/assets/hero-gggggggg.js.br": brotliCompressSync("something else"),
  "/assets/machines-iiiiiiii77.wasm.br": brotliCompressSync(live["/assets/machines-iiiiiiii77.wasm"]!),
};
const asked: string[] = [];
let server: ReturnType<typeof Bun.serve>;
let site = "";
let out = "";
let log: string[] = [];
let carried: string[] = [];

beforeAll(async () => {
  server = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    fetch(r) {
      const path = new URL(r.url).pathname;
      asked.push(path);
      const file = path.endsWith("/") ? path + "index.html" : path;
      const zipped = packed[file];
      if (zipped) return new Response(Buffer.from(zipped));
      const body = live[file];
      return body === undefined ? new Response("missing", { status: 404 }) : new Response(body);
    },
  });
  site = `http://127.0.0.1:${server.port}`;
  // The new build: its own pages and scripts, with one file of the old version's name already in it.
  out = mkdtempSync(join(tmpdir(), "carry-"));
  for (const [path, body] of Object.entries({
    "index.html": `<script type="module" src="/assets/site-zzzzzzzz99.js"></script>`,
    "plan/index.html": "",
    "assets/site-zzzzzzzz99.js": "new",
    "assets/kept-hhhhhhhh.js": `import("./only-kept-kkkkkkkk.js");`,
    "plan.md": "the new plan",
  })) {
    mkdirSync(dirname(join(out, path)), { recursive: true });
    writeFileSync(join(out, path), body);
  }
  log = [];
  carried = await carry(site, out, (line) => log.push(line));
});

afterAll(() => {
  server.stop();
  rmSync(out, { recursive: true, force: true });
});

test("every hashed file the live pages use, directly or through what they load, comes into the new build", () => {
  expect(carried.sort()).toEqual(
    [
      "/assets/hero-gggggggg.js",
      "/assets/machines-iiiiiiii77.wasm",
      "/assets/media/a-cccccccc33.avif",
      "/assets/media/a-dddddddd44.avif",
      "/assets/site-aaaaaaaa11.css",
      "/assets/site-bbbbbbbb22.js",
      "/fonts/inter-ffffffff66.woff2",
    ].sort(),
  );
  for (const path of carried) expect(readFileSync(join(out, path), "utf8")).toBe(live[path]!);
});

test("what the new build has is left as it is, and not followed", () => {
  expect(readFileSync(join(out, "plan.md"), "utf8")).toBe("the new plan");
  expect(readFileSync(join(out, "assets/site-zzzzzzzz99.js"), "utf8")).toBe("new");
  expect(asked).not.toContain("/assets/kept-hhhhhhhh.js");
  expect(asked).not.toContain("/assets/only-kept-kkkkkkkk.js");
  expect(asked).not.toContain("/plan.md");
});

test("a packed copy comes along only if it is of the same file", () => {
  expect(existsSync(join(out, "assets/site-bbbbbbbb22.js.br"))).toBe(true);
  expect(existsSync(join(out, "assets/machines-iiiiiiii77.wasm.br"))).toBe(true);
  expect(existsSync(join(out, "assets/hero-gggggggg.js.br"))).toBe(false);
  expect(existsSync(join(out, "assets/site-aaaaaaaa11.css.br"))).toBe(false);
  expect(log).toContain("no packed copy of /assets/hero-gggggggg.js");
});

test("a file the site no longer has is reported, not carried", () => {
  expect(log).toContain(`not on ${site}: /assets/gone-jjjjjjjj.js`);
  expect(existsSync(join(out, "assets/gone-jjjjjjjj.js"))).toBe(false);
});

test("paths are read from quotes, url(), srcset lists and relative imports, on the same site only", () => {
  const at = "/assets/x-12345678.js";
  const text = `a "./b-abcdefgh.js" url(/fonts/f-abcdefgh12.woff2) srcset="/m/p-abcdefgh.avif 1x, /m/q-abcdefgh.avif 2x"
    "../top-abcdefgh.css" "https://other.example/o-abcdefgh.js" "//other.example/p-abcdefgh.js" "/plain.js" "./unhashed.js"`;
  expect([...named(text, at, "https://franken-forestry.com")].sort()).toEqual(
    ["/assets/b-abcdefgh.js", "/fonts/f-abcdefgh12.woff2", "/m/p-abcdefgh.avif", "/m/q-abcdefgh.avif", "/top-abcdefgh.css"].sort(),
  );
});
