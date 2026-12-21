/** Harvest now or hold: the price and the second payment day, on one map of the answer. */
import { discounted, factor } from "../model/hold";
import { change, dollars } from "../model/money";
import { $, clamp, onWidth, range } from "./lib";
import { patch } from "./patch";

export interface State {
  price: number;
  first: number;
  second: number;
}
export const start: State = { price: 300, first: 61, second: 61 };
const DAYS = 730;
const LOW = 220;
const HIGH = 400;
/** The price at which an end of the interval reaches zero, for payments on these days. */
const edge = (fixed: number, first: number, day: number) => fixed / (1600 * (factor(first) + factor(day)));
const FAR = 900_827;
const NEAR = 847_272;

export function map(s: State, width: number) {
  const w = width;
  const h = w < 560 ? 300 : 340;
  const l = 46;
  const b = h - 34;
  const x = (d: number) => l + (d / DAYS) * (w - l - 4);
  const y = (p: number) => 6 + ((HIGH - p) / (HIGH - LOW)) * (b - 6);
  const curve = (fixed: number) =>
    Array.from({ length: 37 }, (_, i) => {
      const d = (i / 36) * DAYS;
      return `${x(d).toFixed(1)} ${y(edge(fixed, s.first, d)).toFixed(1)}`;
    });
  const top = curve(FAR);
  const low = curve(NEAR);
  const right = x(DAYS).toFixed(1);
  const mid = (fixed: number, d: number) => y(edge(fixed, s.first, d));
  const at = discounted(s.price, s.first, s.second);
  const grid = [250, 300, 350, 400].map(
    (p) => `<path class="grid" d="M${l} ${y(p).toFixed(1)}H${right}"/><text x="${l - 8}" y="${(y(p) + 4).toFixed(1)}" text-anchor="end">$${(p / 100).toFixed(2)}</text>`,
  );
  const days = [0, 183, 365, 548, 730].map(
    (d, i) => w < 600 && i % 2 ? "" : `<text x="${x(d).toFixed(1)}" y="${h - 12}" text-anchor="${d ? (d === DAYS ? "end" : "middle") : "start"}">${d ? `day ${d}` : "day 0"}</text>`,
  );
  return `<svg class="chart holdmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Which choice wins at each price and second payment day"><path class="cutzone" d="M${l} 6H${right}V${top.at(-1)!.split(" ")[1]}L${[...top].reverse().join("L")}Z"/><path class="tiezone" d="M${top.join("L")}L${[...low].reverse().join("L")}Z"/><path class="holdzone" d="M${low.join("L")}V${b}H${l}Z"/>${grid.join("")}${days.join("")}<path class="edge" d="M${top.join("L")}"/><path class="edge" d="M${low.join("L")}"/><text class="label" x="${l + 16}" y="${(Math.max(28, mid(FAR, 40) - 46)).toFixed(1)}">Cut and replant</text><text class="label" x="${(w - 18).toFixed(1)}" y="${(Math.min(b - 16, mid(NEAR, 690) + 44)).toFixed(1)}" text-anchor="end">Hold</text><path class="cross" d="M${x(s.second).toFixed(1)} 6V${b}M${l} ${y(s.price).toFixed(1)}H${right}"/><circle class="here ${at.outcome}" cx="${x(s.second).toFixed(1)}" cy="${y(s.price).toFixed(1)}" r="9"/></svg>`;
}

export function said(s: State) {
  const at = discounted(s.price, s.first, s.second);
  const span = `${change(at.low)} to ${change(at.high)}`;
  const cut = Math.ceil(edge(FAR, s.first, s.second));
  const hold = Math.floor(edge(NEAR, s.first, s.second));
  const flip = `On these payment days, cutting wins from ${dollars(cut)} a tonne and holding wins at ${dollars(hold)} or less.`;
  if (at.outcome === "harvest") return `<b>Cut and replant.</b> It beats holding by ${dollars(at.low)} to ${dollars(at.high)}. ${flip}`;
  if (at.outcome === "hold") return `<b>Hold.</b> Cutting would leave you ${dollars(-at.high)} to ${dollars(-at.low)} worse off. ${flip}`;
  return `<b>Too close to call.</b> Cutting comes out anywhere from ${span} against holding, so the tool names no winner. ${flip}`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const text = $(root, "[data-said]");
  const s = { ...start };
  let width = 900;
  const draw = () => {
    patch(host, map(s, width));
    patch(text, said(s));
  };
  const price = range(root, "price", (v) => `${dollars(v)} a tonne`, (v) => {
    s.price = v;
    draw();
  });
  range(root, "first", (v) => `day ${v}`, (v) => {
    s.first = v;
    draw();
  });
  const second = range(root, "second", (v) => `day ${v}`, (v) => {
    s.second = v;
    draw();
  });
  // The map is a control too: press or drag to put the point there.
  const move = (event: PointerEvent) => {
    const box = host.getBoundingClientRect();
    const h = width < 560 ? 300 : 340;
    s.second = Math.round(clamp((event.clientX - box.left - 46) / (box.width - 50), 0, 1) * DAYS) || 1;
    s.price = Math.round(HIGH - clamp((event.clientY - box.top - 6) / (h - 40), 0, 1) * (HIGH - LOW));
    price.set(s.price);
    second.set(s.second);
    draw();
  };
  host.addEventListener("pointerdown", (event) => {
    if (event.pointerType === "touch") return move(event);
    host.setPointerCapture(event.pointerId);
    move(event);
  });
  host.addEventListener("pointermove", (event) => {
    if (host.hasPointerCapture(event.pointerId)) move(event);
  });
  onWidth(host, (w) => {
    width = w;
    draw();
  });
}
