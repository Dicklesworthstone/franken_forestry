import { expect, test } from "bun:test";
import { escape } from "./layout";
import { count, ids, LEADS, questions } from "./questions";

const cards = (html: string) => [...html.matchAll(/<a class="card ask"[^>]*><h3 id="([^"]+)">[^<]*<\/h3>(?:<p>([^<]*)<\/p>)?<\/a>/g)];

test("no card on the questions page opens by saying no", () => {
  const found = cards(questions());
  expect(found.length).toBe(count);
  // A card whose example only gives orders has no lead.
  const leads = found.map((m) => m[2]).filter((l): l is string => !!l);
  expect(leads.filter((l) => /^(No|Not)\b|^(Never|Nothing|None)\b/i.test(l))).toEqual([]);
  for (const lead of Object.values(LEADS)) expect(leads).toContain(escape(lead));
});

test("each question carries its own id, for search to open the page at it", () => {
  const found = cards(questions()).map((m) => m[1]!);
  expect(new Set(found).size).toBe(count);
  expect(found).toEqual([...ids.values()]);
  for (const id of found) expect(id).toMatch(/^q-[a-z0-9]+(-[a-z0-9]+)*$/);
  expect(ids.get("Which timber bid leaves the most cash?")).toBe("q-which-timber-bid-leaves-the-most-cash");
});
