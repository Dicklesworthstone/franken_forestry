import { expect, test } from "bun:test";
import { entries, render } from "./plan";
import { far } from "./reader";

const pages = entries.map((entry) => ({ entry, html: render(entry).html }));
const LEN = / style="--len:(\d+)"/g;

test("far gives a length only to text blocks well down a long section, and changes nothing else", () => {
  let long = 0;
  for (const { html } of pages) {
    const out = far(html);
    expect(out.replace(LEN, "")).toBe(html);
    const marked = [...out.matchAll(/<([a-z]+) style="--len:\d+"([^>]*)>/g)];
    for (const [, tag, attrs] of marked) expect(tag === "p" || tag === "li" || tag === "ol" || /^ class="(tablewrap|code)\b/.test(attrs!)).toBe(true);
    // The first screens are laid out with the page.
    if (marked.length) {
      long++;
      expect(out.indexOf(' style="--len:')).toBeGreaterThan(1500);
    }
    if (html.length > 100_000) expect(marked.length).toBeGreaterThan(20);
  }
  expect(long).toBeGreaterThan(30);
});

test("far marks the items of a bulleted list one by one and a numbered list whole", () => {
  const filler = `<p>${"word ".repeat(900)}</p>\n`.repeat(2);
  const out = far(`${filler}<ul>\n<li>one <b>bold</b></li>\n<li>two<ul><li>inner</li></ul></li>\n</ul>\n<ol>\n<li>first</li>\n</ol>\n`);
  expect(out).toContain('<li style="--len:8">one <b>bold</b></li>');
  expect(out).toContain('<li style="--len:8">two<ul><li>inner</li></ul></li>');
  expect(out).toContain('<ol style="--len:');
  expect(out).not.toContain("<ul style=");
  expect(out).toContain("<li>inner</li>");
});

test("far marks the parts of a long item that starts in the first screens, not the item", () => {
  const before = `<p>${"word ".repeat(560)}</p>\n`; // about 1,900 px at phone size
  const nested = Array.from({ length: 10 }, (_, i) => `<li>item ${i} ${"word ".repeat(60)}</li>`).join("\n");
  const out = far(`${before}<ul>\n<li>A long item<ul>\n${nested}\n</ul></li>\n</ul>\n`);
  expect(out).toContain("<li>A long item<ul>");
  expect(out).toContain("<li>item 0 ");
  expect(out).toMatch(/<li style="--len:\d+">item 9 /);
});

test("far leaves markup it cannot follow as it was", () => {
  const filler = `<p>${"word ".repeat(900)}</p>\n`.repeat(2);
  for (const broken of [`${filler}<p>open<p>`, `${filler}</div><p>x</p>`, `${filler}<ul><li>x</ul>`]) expect(far(broken)).toBe(broken);
});
