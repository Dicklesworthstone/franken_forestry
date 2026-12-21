import { expect, test } from "bun:test";
import { ART_BOX, art, hasArt } from "./art";
import { entries } from "./plan";

const pages = [...entries.map(({ id }) => id), "library", "questions", "search"];

test("each plan entry and index has a full drawing and a thumbnail", () => {
  for (const id of pages) {
    expect(hasArt(id), id).toBe(true);
    for (const detail of ["full", "thumb"] as const) {
      const svg = art(id, { detail });
      expect(svg, id).toContain('viewBox="0 0 ' + ART_BOX.w + " " + ART_BOX.h + '"');
      expect(svg, id).toContain('aria-hidden="true"');
      expect(svg, id).not.toMatch(/NaN|Infinity|undefined/);
    }
  }
});

test("drawings can share a page without reusing another drawing's SVG definitions", () => {
  const pageIds = new Set<string>();
  for (const id of pages) {
    const full = art(id);
    for (const svg of [full, art(id, { detail: "thumb" })]) {
      const local = new Set<string>();
      for (const [, key] of svg.matchAll(/\bid="([^"]+)"/g)) {
        expect(pageIds.has(key!), id + " repeats " + key).toBe(false);
        pageIds.add(key!);
        local.add(key!);
      }
      for (const [, key] of svg.matchAll(/(?:url\(#|href="#)([^)"]+)/g)) {
        expect(local.has(key!), id + " refers to " + key).toBe(true);
      }
    }
    // A thumbnail uses different coordinate precision. It cannot change the next full render.
    expect(art(id), id).toEqual(full);
  }
});
