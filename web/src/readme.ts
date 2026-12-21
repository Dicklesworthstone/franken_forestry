/** The README's worked examples, with the address GitHub gives each heading. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { repo } from "./layout";

export interface Example {
  title: string;
  url: string;
  /** The first sentence or two under the heading, as plain text. */
  text: string;
  /** What the example's commands need. */
  runs: "Python" | "Rust" | "";
}
const source = readFileSync(join(import.meta.dir, "../../README.md"), "utf8");
const slug = (s: string) =>
  s
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s/g, "-");
const plain = (s: string) =>
  s
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/[`*]/g, "")
    .replace(/\s+/g, " ")
    .trim();
/** Whole sentences up to `n` characters, or the first one cut at a word. */
function opening(s: string, n: number) {
  let out = "";
  for (const part of s.split(/(?<=[.?!])\s+(?=[A-Z])/)) {
    if (out && out.length + part.length + 1 > n) break;
    out = out ? `${out} ${part}` : part;
  }
  return out.length <= n * 1.35 ? out : `${out.slice(0, out.lastIndexOf(" ", n))}…`;
}

export const examples: Example[] = [];
let fence = false;
let open: { title: string; lines: string[] } | null = null;
const seen = new Map<string, number>();
const close = () => {
  if (!open) return;
  const body = open.lines.join("\n");
  const prose = body.replace(/```[\s\S]*?```/g, "").split(/\n\s*\n/).map((p) => p.trim());
  const first = prose.find((p) => p && !/^[|>#-]/.test(p)) ?? "";
  const base = slug(open.title);
  const n = seen.get(base) ?? 0;
  seen.set(base, n + 1);
  examples.push({
    title: plain(open.title),
    url: `${repo}#${base}${n ? `-${n}` : ""}`,
    text: opening(plain(first).replace(/:$/, "."), 190),
    runs: /^\s*(?:DATA=\S+\s+)?python3/m.test(body) ? "Python" : /cargo run|fforest /.test(body) ? "Rust" : "",
  });
};
for (const line of source.split("\n")) {
  if (line.startsWith("```")) fence = !fence;
  const heading = fence ? null : line.match(/^#{2,4} (.+)$/);
  if (heading) {
    close();
    open = { title: heading[1]!, lines: [] };
  } else open?.lines.push(line);
}
close();

/** The address of a README heading. A heading that has gone stops the build. */
export function readme(title: string) {
  const found = examples.find((e) => e.title === title);
  if (!found) throw Error(`The README has no heading “${title}”`);
  return found.url;
}
