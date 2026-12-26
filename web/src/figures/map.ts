/** Every county in the Forest Service's timberland inventory, lit where its sampling error is small enough. */
import { $, $$, breathe, fit, fmt, onWidth, pace, range, seg } from "./lib";
import { patch } from "./patch";

/** Name, state, four estimates each followed by its sampling error in percent, and the outline. */
type Row = [name: string, state: string, values: (number | null)[] | 0, rings: number[][]];
const W = 970;
const H = 680;
export const MEASURES = [
  ["Timberland", "acres"],
  ["Standing wood", "ft³"],
  ["Net growth", "ft³ a year"],
  ["Removals", "ft³ a year"],
] as const;
/** Reporting areas that pass at 20% for each measure. The build writes them; the figure counts for itself. */
export const AT_TWENTY = [1277, 883, 437, 14];
export const AREAS = 2748;

export function said(measure: number, limit: number, pass: number) {
  const what = ["timberland acres", "standing wood", "annual net growth", "annual removals"][measure]!;
  return `<b>${fmt(pass)} of ${fmt(AREAS)} reporting areas</b> have an estimate of ${what} with a sampling error of ${limit}% or less.`;
}
/** How many reporting areas fall at each sampling error, with the ones inside the limit lit. */
export function spread(errors: number[], limit: number, w: number) {
  const h = 190;
  const bins = new Array<number>(21).fill(0);
  // Five points to a bar. An error on a boundary belongs to the bar that ends there, and the last bar holds the rest.
  for (const e of errors) bins[Math.min(20, Math.max(0, Math.ceil(e / 5) - 1))]!++;
  const most = Math.max(1, ...bins);
  const wide = w / bins.length;
  const b = h - 24;
  const bars = bins.map((v, i) => {
    const tall = (v / most) * (b - 26);
    return `<rect class="${(i + 1) * 5 <= limit && i < 20 ? "in" : ""}" x="${(i * wide + 1).toFixed(1)}" y="${(b - tall).toFixed(1)}" width="${(wide - 2).toFixed(1)}" height="${Math.max(v ? 1.5 : 0, tall).toFixed(1)}" rx="2"/>`;
  });
  const x = (limit / 5) * wide;
  return `<svg class="chart spreadmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Reporting areas by sampling error">${bars.join("")}<path class="limit" d="M${x.toFixed(1)} 4V${b}"/><text class="t" x="0" y="${h - 6}">0%</text><text class="t" x="${(10 * wide).toFixed(1)}" y="${h - 6}" text-anchor="middle">50%</text><text class="t" x="${w}" y="${h - 6}" text-anchor="end">over 100%</text></svg>`;
}
const big = (v: number) => (v >= 1e9 ? `${fmt(v / 1e9, 2)} billion` : v >= 1e6 ? `${fmt(v / 1e6, 1)} million` : fmt(v));

/** Each county's outline and the box around it, a county a step. */
function* outlines(counties: Row[]) {
  const made: { name: string; state: string; values: (number | null)[] | null; path: Path2D; box: number[]; drawn: boolean }[] = [];
  for (const [name, state, values, rings] of counties) {
    const path = new Path2D();
    const box = [Infinity, Infinity, -Infinity, -Infinity];
    for (const ring of rings) {
      let x = 0;
      let y = 0;
      for (let i = 0; i < ring.length; i += 2) {
        x += ring[i]! / 2;
        y += ring[i + 1]! / 2;
        if (i) path.lineTo(x, y);
        else path.moveTo(x, y);
        box[0] = Math.min(box[0]!, x);
        box[1] = Math.min(box[1]!, y);
        box[2] = Math.max(box[2]!, x);
        box[3] = Math.max(box[3]!, y);
      }
      path.closePath();
    }
    made.push({ name, state, values: values || null, path, box, drawn: rings.length > 0 });
    yield;
  }
  return made;
}

export default async function (root: HTMLElement) {
  const response = await fetch("/data/counties.json");
  if (!response.ok) throw Error(`County data: ${response.status}`);
  const { counties } = (await response.json()) as { counties: Row[] };
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const g = canvas.getContext("2d")!;
  const answer = $(root, "[data-said]");
  const card = $(root, "[data-card]");
  const bars = $(root, "[data-spread]");
  const tally = $(root, "[data-tally]");
  let side = 320;

  // A turn at a time: all 2,748 outlines at once took about 110 ms at phone size with the processor slowed four times.
  const shapes = await pace(outlines(counties));
  const s = { measure: 0, limit: 20, over: -1 };
  let scale = 1;
  let left = 0;
  let top = 0;
  let ratio = 1;
  const error = (c: (typeof shapes)[number]) => c.values?.[s.measure * 2 + 1] ?? null;

  let queued = 0;
  const draw = () => {
    // This draws the state as it is now, so a frame already asked for has nothing left to do.
    if (queued) cancelAnimationFrame(queued);
    queued = 0;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, canvas.width, canvas.height);
    g.setTransform(ratio * scale, 0, 0, ratio * scale, ratio * left, ratio * top);
    let pass = 0;
    g.lineWidth = 0.45;
    g.strokeStyle = "#060907";
    for (const c of shapes) {
      const e = error(c);
      const ok = e !== null && e <= s.limit;
      if (ok) pass++;
      if (!c.drawn) continue;
      if (ok) {
        // Brighter where the estimate is firmer.
        const t = 1 - e / Math.max(s.limit, 20);
        g.fillStyle = `rgb(${46 + 150 * t} ${118 + 118 * t} ${160 + 88 * t})`;
      } else g.fillStyle = e === null ? "#0f1511" : "#2b3a30";
      g.fill(c.path);
      g.stroke(c.path);
    }
    const c = shapes[s.over];
    if (c?.drawn) {
      g.lineWidth = 1.8;
      g.strokeStyle = "#fff";
      g.stroke(c.path);
    }
    patch(answer, said(s.measure, s.limit, pass));
    tally.textContent = fmt(pass);
    patch(bars, spread(shapes.map(error).filter((e) => e !== null), s.limit, side));
  };
  const soon = () => (queued ||= requestAnimationFrame(() => ((queued = 0), draw())));

  const show = (i: number) => {
    s.over = i;
    const c = shapes[i];
    card.hidden = !c;
    if (c)
      patch(
        card,
        `<p class="micro">${c.name}, ${c.state}</p>${
          c.values
            ? `<dl>${MEASURES.map(([label, unit], m) => {
                const v = c.values![m * 2];
                const e = c.values![m * 2 + 1];
                return `<div class="${m === s.measure ? "on" : ""}"><dt>${label}</dt><dd>${v === null || v === undefined ? "No estimate" : `${big(v)} ${unit}`}</dd><dd class="${e !== null && e !== undefined && e <= s.limit ? "pass" : "miss"}">${e === null || e === undefined ? "" : `±${fmt(e, 1)}%`}</dd></div>`;
              }).join("")}</dl>`
            : "<p>No timberland estimate.</p>"
        }`,
      );
    soon();
  };
  const hit = (event: PointerEvent) => {
    const box = canvas.getBoundingClientRect();
    const x = (event.clientX - box.left - left) / scale;
    const y = (event.clientY - box.top - top) / scale;
    g.setTransform(1, 0, 0, 1, 0, 0);
    return shapes.findIndex((c) => c.drawn && x >= c.box[0]! && x <= c.box[2]! && y >= c.box[1]! && y <= c.box[3]! && g.isPointInPath(c.path, x, y, "evenodd"));
  };
  canvas.addEventListener("pointermove", (event) => {
    if (event.pointerType !== "mouse") return;
    const i = hit(event);
    if (i !== s.over && i >= 0) show(i);
  });
  canvas.addEventListener("pointerdown", (event) => show(hit(event)));

  // Find a county by name: the list is filled here, so the page does not carry it, and only once the field is used,
  // since its 2,748 names took about 40 ms of the figure's first task at phone size with the processor slowed four times.
  const field = $<HTMLInputElement>(root, "[data-county]");
  const names = new Map(shapes.map((c, i) => [`${c.name}, ${c.state}`.toLowerCase(), i] as const).filter(([, i]) => shapes[i]!.values));
  const list = $(root, "datalist");
  const fill = () => {
    if (list.childElementCount) return;
    list.append(
      ...[...names.values()].map((i) => {
        const o = document.createElement("option");
        o.value = `${shapes[i]!.name}, ${shapes[i]!.state}`;
        return o;
      }),
    );
  };
  for (const type of ["focus", "pointerdown"]) field.addEventListener(type, fill);
  field.addEventListener("input", () => {
    const i = names.get(field.value.trim().toLowerCase());
    if (i !== undefined) show(i);
  });
  // Enter takes the first county that starts with what was typed.
  field.addEventListener("keydown", (event) => {
    const typed = field.value.trim().toLowerCase();
    if (event.key !== "Enter" || !typed) return;
    const all = [...names];
    const found = all.find(([name]) => name.startsWith(typed)) ?? all.find(([name]) => name.includes(typed));
    if (!found) return;
    field.value = `${shapes[found[1]]!.name}, ${shapes[found[1]]!.state}`;
    show(found[1]);
  });

  await breathe();
  onWidth(bars, (w) => {
    side = w;
    soon();
  });
  range(root, "limit", (v) => `${v}%`, (v) => {
    s.limit = v;
    if (s.over >= 0) show(s.over);
    soon();
  });
  seg(root, "measure", (v) => {
    s.measure = Number(v);
    if (s.over >= 0) show(s.over);
    soon();
  });
  // Open on the county that the survey above was flown in.
  const home = names.get("sabine, tx") ?? names.get("sabine, texas");
  if (home === undefined) throw Error("Sabine County is missing");
  show(home);
  // Drawing every county takes 30 to 70 ms at phone size with the processor slowed four times. The county is shown
  // before the map is first sized, so that first drawing has it and the one asked for above is not needed.
  fit(canvas, (w, h, r) => {
    ratio = r;
    scale = Math.min(w / W, h / H);
    left = (w - W * scale) / 2;
    top = (h - H * scale) / 2;
    draw();
  });
  for (const el of $$(root, "[data-wait]")) el.removeAttribute("data-wait");
}
