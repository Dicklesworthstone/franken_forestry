import { expect, test } from "bun:test";
import { escape } from "./layout";
import { count, LEADS, questions } from "./questions";

test("no card on the questions page opens by saying no", () => {
  const html = questions();
  const cards = [...html.matchAll(/<a class="card ask"[^>]*><strong>[^<]*<\/strong>(?:<p>([^<]*)<\/p>)?<\/a>/g)];
  expect(cards.length).toBe(count);
  // A card whose example only gives orders has no lead.
  const leads = cards.map((m) => m[1]).filter((l): l is string => !!l);
  expect(leads.filter((l) => /^(No|Not|Never|Nothing|None)\b/i.test(l))).toEqual([]);
  for (const lead of Object.values(LEADS)) expect(leads).toContain(escape(lead));
});
