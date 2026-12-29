import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { bucked } from "./engine/bake";
import { best, cuts, greedy } from "./figures/cut";
import { trucks } from "./figures/haul";
import { PRODUCTS, specs, start } from "./figures/stem";
import { home } from "./home";
import { escape, keep } from "./html";
import { entries, ref } from "./plan";

const page = keep(home({ ref, sections: entries.length - 1, words: "100,000", asset: (file) => file }));
const ids = [...page.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
const examples = [106, 122, 223, 703, 116, 325];
const registry = (file: string) => Bun.TOML.parse(readFileSync(join(import.meta.dir, "../../registries", file), "utf8")) as Record<string, unknown>;

test("a button or link with a spoken name says what it shows, so a reader who says what they see can press it", () => {
  // WCAG 2.5.3, as axe-core checks it: the visible words, in order, inside the name, punctuation and case aside.
  const words = (s: string) =>
    s
      .toLowerCase()
      .replace(/&(amp|lt|gt|quot|#39);/g, " ")
      .replace(/[^\p{L}\p{N}]+/gu, " ")
      .trim();
  const hidden = /<(svg|span|i|b|em|small)\b[^>]*(?:aria-hidden="true"|class="sr")[^>]*>[\s\S]*?<\/\1>/g;
  const named = [...page.matchAll(/<(button|a)\b[^>]*\saria-label="([^"]*)"[^>]*>([\s\S]*?)<\/\1>/g)];
  const wrong = named
    .map(([, , label, inner]) => [words(inner!.replace(hidden, " ").replace(/<[^>]+>/g, " ")), words(label!)])
    .filter(([seen, said]) => seen && !` ${said} `.includes(` ${seen} `));
  // The board's truck chips, each named for listeners, are among them.
  expect(named.filter(([whole]) => whole.includes(" data-load=")).length).toBe(trucks.length);
  expect(wrong).toEqual([]);
});

test("bookmarks from the earlier home page still have unique destinations", () => {
  const sections = ["cut", "rotation", "refusals", "milestones"];
  const prior = ["steps", "steps-title", ...sections.flatMap((id) => [id, `${id}-title`, `fig-${id}`]), ...examples.map((n) => `ask-${n}`)];
  expect(prior.filter((id) => ids.filter((v) => v === id).length !== 1)).toEqual([]);
  const labs = page.split('id="labs"')[1]!.split("</section>")[0]!;
  expect(labs.includes('id="steps"') && labs.includes('id="steps-title"')).toBe(true);
  expect(page.includes('id="fig-rotation" data-fig="rotation"')).toBe(true);
  expect(page.includes('id="fig-stem" data-fig="stem"')).toBe(true);
});

test("the saved optimizer keeps controls disabled and prices every sold log to the cent", () => {
  const fig = page.split('id="fig-stem"')[1]!.split("</figure>")[0]!;
  expect(fig).not.toContain("Rust, running in this page");
  const controls = fig.split("<fieldset")[1]!.split("</fieldset>")[0]!;
  expect(controls.split(">")[0]).toContain("disabled");
  expect(controls.match(/type="range"/g)?.length).toBe(5);
  const tables = fig.split("<table>").slice(1).map((s) => s.split("</table>")[0]!);
  expect(tables.length).toBe(2);
  const list = specs(start);
  for (const [i, plan] of [bucked.best, bucked.greedy].entries()) {
    const rows = tables[i]!.split("<tbody>")[1]!.split("</tbody>")[0]!.split("<tr>").slice(1);
    const logs = plan.logs.filter((log) => log.spec >= 0);
    expect(rows.length).toBe(logs.length);
    for (const [j, log] of logs.entries()) {
      const spec = list[log.spec]!;
      expect(rows[j]).toContain(`>${PRODUCTS[spec.mill]}</th><td>${spec.feet}\u00a0ft</td><td>$${(log.cents / 100).toFixed(2)}</td>`);
    }
    const cents = logs.reduce((sum, log) => sum + log.cents, 0);
    expect(cents).toBe(Math.round(plan.dollars * 100));
    expect(tables[i]!.split("<tfoot>")[1]).toContain(`<td>$${(cents / 100).toFixed(2)}</td>`);
  }
});

test("all three first cuts use the six log prices in the Rust bucking example", () => {
  const source = readFileSync(join(import.meta.dir, "../../crates/fforest-market/examples/bucking_probe.rs"), "utf8");
  const input = source.match(/\(from, to, minor\)\) in \[([^\]]+)\]/)![1]!;
  const arcs = [...input.matchAll(/\((\d+),\s*(\d+),\s*(\d+)\)/g)].map(([, from, to, price]) => [Number(from), Number(to), Number(price)]);
  const shown = cuts.flatMap((p) => p.logs.map(([from, to, dollars]) => [from, to, dollars * 100]));
  expect(shown.sort()).toEqual(arcs.sort());
  expect(cuts.map((p) => p.total)).toEqual([29, 26, 23]);
  expect([best.first, greedy.first]).toEqual([1, 3]);
  expect(page.match(/name="first-cut"/g)?.length).toBe(3);
});

test("each bookmarked request exposes the active registry fields without a script", () => {
  const rows = registry("refusals.toml").refusal as Record<string, unknown>[];
  for (const n of examples) {
    const { code, name, exit, retryable, fix_hint, fix_cmd, retired_by } = rows.find((r) => r.code === `FFOREST-REF-${n}`)!;
    expect(retired_by).toEqual([]);
    const item = page.split(`id="ask-${n}"`)[1]?.split("</li>")[0] ?? "";
    const json = JSON.stringify({ code, name, exit, retryable, fix_hint, fix_cmd }, null, 2);
    expect(item.includes("<summary>") && item.includes(escape(json)), String(code)).toBe(true);
  }
});

test("each milestone opens its own exit criteria and only the active one is marked", () => {
  const active = registry("allowlist.toml").active;
  const timeline = page.split('id="fig-milestones"')[1]?.split("</figure>")[0] ?? "";
  expect(timeline.match(/aria-current="step"/g)?.length).toBe(1);
  for (let n = 0; n < 5; n++) {
    const url = ref(`40.${n + 2}`);
    const link = timeline.split("</a>").find((a) => a.includes(`href="${url}"`)) ?? "";
    expect(link.includes(`M${n}`)).toBe(true);
    expect(link.includes('aria-current="step"')).toBe(active === `M${n}`);
  }
});
