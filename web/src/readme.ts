/** The guide's worked examples, with the address GitHub gives each heading. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { repo } from "./layout";

export interface Example {
  title: string;
  url: string;
  /** A sentence from under the heading that states a finding, or failing that how it opens; empty when all it does is give orders. */
  text: string;
  /** What the example's commands need. */
  runs: "Python" | "Rust" | "";
}
/** In the order the questions page groups them. */
const GUIDE = ["bids-and-tracts", "loads-and-payments", "policies-and-episodes", "stands-and-property", "cruise-and-timing", "data-and-forecasts"];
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

/** Sentences that tell the reader to do something are about the command; the card wants what it found. */
const ORDER = /^(Run|Use|Assume|Ask|Append|Change|Vary|Freeze|Continue|Allow|How|Which|The median|Start|Add|Pass|Set|Keep|Save|Reuse|Repeat|Suppose|Try|Compare|Copy|Put|See|Before|After|As |For example|In the replay|This command|These|It |They |That |Its |The (following|command|calculator|tool|report|output|first run|same|file|optional))/;
function finding(paragraphs: string[]) {
  for (const p of paragraphs)
    for (const s of plain(p).split(/(?<=[.?!])\s+(?=[A-Z$])/))
      if (/\$\d|\d+(\.\d+)?%|\d[\d,]* (tons|tonnes|acres|trees|trucks|loads|days|years|counties)/.test(s) && !ORDER.test(s) && !/--|\.csv|\.json|:$/.test(s) && s.length > 40 && s.length < 190) return s;
  return "";
}

/** An opening worth quoting: plain words, and nothing for the reader to type. */
const spoken = (s: string) => (/--|\.json|\.csv|\$availability|SHA-256|worker|repository|revision|register to/.test(s) || /^(Run|Use|Add|Append|Keep|Reuse|Vary|Freeze|After a|As )/.test(s) ? "" : s);

export const examples: Example[] = [];
let open: { title: string; lines: string[] } | null = null;
let seen = new Map<string, number>();
let page = "";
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
    url: `${page}#${base}${n ? `-${n}` : ""}`,
    text: finding(prose.filter((p) => p && !/^[|>#-]/.test(p)).slice(0, 4)) || spoken(opening(plain(first).replace(/:$/, "."), 150)),
    runs: /^\s*(?:DATA=\S+\s+)?python3/m.test(body) ? "Python" : /cargo run|fforest /.test(body) ? "Rust" : "",
  });
};
for (const name of GUIDE) {
  page = `${repo}/blob/main/docs/guide/${name}.md`;
  seen = new Map();
  let fence = false;
  for (const line of readFileSync(join(import.meta.dir, `../../docs/guide/${name}.md`), "utf8").split("\n")) {
    if (line.startsWith("```")) fence = !fence;
    const heading = fence ? null : line.match(/^#{2,3} (.+)$/);
    if (heading) {
      close();
      open = { title: heading[1]!, lines: [] };
    } else open?.lines.push(line);
  }
  close();
  open = null;
}

/** The address of a guide heading. A heading that has gone stops the build. */
export function readme(title: string) {
  const found = examples.find((e) => e.title === title);
  if (!found) throw Error(`The guide has no heading “${title}”`);
  return found.url;
}
