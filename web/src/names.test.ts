import { expect, test } from "bun:test";
import { byContent, rename, type Script } from "./names";

const hash = (text: string) => Bun.hash(text).toString(16).padStart(16, "0").slice(0, 10);
/** The same three scripts as Bun names them in one folder: an entry, a chunk it imports and a chunk that imports back. */
const built = (tag: string, leaf = "export const b = 41;"): Script[] => [
  { name: `home-e${tag}.js`, text: `import { b } from "./home-c${tag}.js"; import("./hero-h${tag}.js"); console.log(b);` },
  { name: `home-c${tag}.js`, text: leaf },
  { name: `hero-h${tag}.js`, text: `import { b } from "./home-c${tag}.js"; import("./home-e${tag}.js"); export const h = b;` },
];
const final = (scripts: Script[]) => {
  const renamed = byContent(scripts, hash);
  return scripts.map((s) => [renamed.get(s.name)!, rename(s.text, renamed)]);
};

test("the same scripts get the same names and bytes whatever Bun called them", () => {
  expect(final(built("aaaaaaa"))).toEqual(final(built("bbbbbbb")));
  const [entry, text] = final(built("aaaaaaa"))[0]!;
  expect(entry).toMatch(/^home-[0-9a-f]{10}\.js$/);
  expect(text).not.toContain("aaaaaaa");
});

test("a change in a chunk renames it and everything that reaches it, and nothing else", () => {
  const before = final(built("aaaaaaa")).map(([n]) => n);
  const after = final(built("aaaaaaa", "export const b = 42;")).map(([n]) => n);
  expect(after.every((n, i) => n !== before[i])).toBe(true);
  // A script that reaches nothing that changed keeps its name.
  const lone = (leaf: string) => byContent([...built("aaaaaaa", leaf), { name: "worker-wwwwwww.js", text: "onmessage = () => 0;" }], hash).get("worker-wwwwwww.js");
  expect(lone("export const b = 42;")).toBe(lone("export const b = 41;"));
});

test("every reference to a renamed script is rewritten", () => {
  const scripts = built("aaaaaaa");
  const renamed = byContent(scripts, hash);
  const entry = rename(scripts[0]!.text, renamed);
  expect(entry).toContain(`./${renamed.get("home-caaaaaaa.js")}`);
  expect(entry).toContain(`./${renamed.get("hero-haaaaaaa.js")}`);
});
