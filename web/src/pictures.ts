/** The plan's illustrations as files of their own, so that a page of sixty loads only the ones on screen; and the plan drawn by length. */
import { art, ART_BOX } from "./art";
import { escape } from "./layout";
import { entries, groups, type Entry } from "./plan";

/** Every picture a page has asked for, by the address it is served at. The build writes them out. */
export const pictures = new Map<string, string>();

const COLOURS = ["#c3e069", "#8fd0c4", "#c3e069", "#6cc8f7", "#6fd6a0", "#b7a2fb", "#ee9f5f", "#fb7185", "#e6cf6c", "#e4b45c"];
if (groups.length !== COLOURS.length) throw Error("Every part of the plan needs a colour");
/** One colour for each part of the plan. */
export const tint = (group: string) => COLOURS[groups.indexOf(group)]!;

export function picture(id: string, colour: string, lazy = true) {
  const svg = art(id, { colour, detail: "thumb" });
  if (!svg.includes("xmlns=")) throw Error(`The picture for ${id} cannot stand alone`);
  const path = `/assets/art/${id}-${Bun.hash(svg).toString(16).slice(0, 10)}.svg`;
  pictures.set(path, svg);
  return `<img src="${path}" width="${ART_BOX.w}" height="${ART_BOX.h}" alt=""${lazy ? ' loading="lazy"' : ""} decoding="async">`;
}

/* ---------- The plan by length ---------- */
interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}
/** A squarified treemap: rows are filled while that keeps their blocks closer to square. */
function squarify<T>(items: [T, number][], box: Box): [T, Box][] {
  const out: [T, Box][] = [];
  const list = [...items].sort((a, b) => b[1] - a[1]);
  let { x, y, w, h } = box;
  const scale = (w * h) / list.reduce((s, [, v]) => s + v, 0);
  const worst = (row: number[], side: number) => {
    const sum = row.reduce((s, v) => s + v, 0);
    return Math.max(...row.map((v) => Math.max((side * side * v) / (sum * sum), (sum * sum) / (side * side * v))));
  };
  while (list.length) {
    const side = Math.min(w, h);
    const row: [T, number][] = [];
    while (list.length) {
      const next = list[0]![1] * scale;
      const now = row.map(([, v]) => v);
      if (row.length && worst([...now, next], side) > worst(now, side)) break;
      row.push([list.shift()![0], next]);
    }
    const thick = row.reduce((s, [, v]) => s + v, 0) / side;
    let along = 0;
    for (const [item, v] of row) {
      const long = v / thick;
      out.push([item, w >= h ? { x, y: y + along, w: thick, h: long } : { x: x + along, y, w: long, h: thick }]);
      along += long;
    }
    if (w >= h) [x, w] = [x + thick, w - thick];
    else [y, h] = [y + thick, h - thick];
  }
  return out;
}

/** What a block has room to say. */
const name = (e: Entry) =>
  e.title
    .replace(/ \(.+$/, "")
    .replace(/`/g, "")
    .split(/[:;,]/)[0]!;
/** Each block is a section, its area the section's words. The cards under it say the same things in order, so readers and keyboards skip it. */
export function wordmap() {
  const W = 150;
  const H = 100;
  const parts = groups.map((g) => [g, entries.filter((e) => e.group === g)] as const);
  const outer = squarify(
    parts.map(([g, list]) => [g, list.reduce((s, e) => s + e.words, 0)] as [string, number]),
    { x: 0, y: 0, w: W, h: H },
  );
  return `<div class="wordmap" aria-hidden="true">${outer
    .map(([g, box]) =>
      squarify(
        parts.find(([p]) => p === g)![1].map((e) => [e, e.words] as [Entry, number]),
        box,
      )
        .map(([e, b]) => {
          const area = b.w * b.h;
          const said = area > 330 && b.w > 17 ? `<b>${escape(e.label.replace("Appendix ", ""))}</b><span>${escape(name(e))}</span>` : area > 60 && b.w > 6 && b.h > 7 ? `<b>${escape(e.label.replace("Appendix ", ""))}</b>` : "";
          const room = [area > 700 && "roomy", b.w < 8 && "slim"].filter(Boolean).join(" ");
          return `<a${room ? ` class="${room}"` : ""} tabindex="-1" href="${e.url}" title="${escape(`${e.label} ${e.title}, ${e.words.toLocaleString("en-US")} words`)}" style="--k:${tint(g)};left:${((b.x / W) * 100).toFixed(2)}%;top:${b.y.toFixed(2)}%;width:${((b.w / W) * 100).toFixed(2)}%;height:${b.h.toFixed(2)}%">${said}</a>`;
        })
        .join(""),
    )
    .join("")}</div>`;
}
