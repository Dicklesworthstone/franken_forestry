/** Harvest now or hold: the price and the second payment day, on one map of the answer. */
import { discounted, factor } from "../model/hold";
import { change, dollars } from "../model/money";
import { $, clamp, longest, onWidth, range, room } from "./lib";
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
const FAR = 900_827;
const NEAR = 847_272;
/** The price at which an end of the interval reaches `margin` cents, for payments on these days. */
const edge = (fixed: number, first: number, day: number, margin = 0) => (fixed + margin) / (1600 * (factor(first) + factor(day)));
const tall = (w: number) => (w < 560 ? 320 : 430);

export function map(s: State, width: number) {
  const w = width;
  const h = tall(w);
  const l = 46;
  const b = h - 34;
  const x = (d: number) => l + (d / DAYS) * (w - l - 4);
  const y = (p: number) => 6 + ((HIGH - p) / (HIGH - LOW)) * (b - 6);
  const n = (v: number) => v.toFixed(1);
  const curve = (fixed: number, margin = 0) =>
    Array.from({ length: 37 }, (_, i) => {
      const d = (i / 36) * DAYS;
      return `${n(x(d))} ${n(clamp(y(edge(fixed, s.first, d, margin)), 6, b))}`;
    });
  const top = curve(FAR);
  const low = curve(NEAR);
  const right = n(x(DAYS));
  const mid = (FAR + NEAR) / 2;
  const at = discounted(s.price, s.first, s.second);
  // Each step away from the line is another $1,000 for one side or the other.
  const steps = [1, 2, 3].flatMap((k) =>
    [k, -k].map((v) => {
      const line = curve(mid, v * 100_000);
      const close = v > 0 ? `L${right} 6H${l}Z` : `L${right} ${b}H${l}Z`;
      const label = y(edge(mid, s.first, DAYS * 0.56, v * 100_000));
      return `<path class="${v > 0 ? "cutstep" : "holdstep"}" d="M${line.join("L")}${close}"/>${label > 18 && label < b - 8 ? `<text class="iso" x="${n(x(DAYS * 0.56))}" y="${n(label - 4)}" text-anchor="middle">${v > 0 ? "cut" : "hold"} by $${k},000</text>` : ""}`;
    }),
  );
  const grid = [250, 300, 350, 400].map(
    (p) => `<path class="grid" d="M${l} ${n(y(p))}H${right}"/><text x="${l - 8}" y="${n(y(p) + (p === 400 ? 9 : 4))}" text-anchor="end">$${(p / 100).toFixed(2)}</text>`,
  );
  const days = [0, 183, 365, 548, 730].map((d, i) =>
    w < 600 && i % 2 ? "" : `<text x="${n(x(d))}" y="${h - 12}" text-anchor="${d ? (d === DAYS ? "end" : "middle") : "start"}">${d ? `day ${d}` : "paid at once"}</text>`,
  );
  return `<svg class="chart holdmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Which choice wins at each price and second payment day"><path class="cutzone" d="M${l} 6H${right}V${top.at(-1)!.split(" ")[1]}L${[...top].reverse().join("L")}Z"/><path class="holdzone" d="M${low.join("L")}V${b}H${l}Z"/>${steps.join("")}<path class="tiezone" d="M${top.join("L")}L${[...low].reverse().join("L")}Z"/>${grid.join("")}${days.join("")}<path class="edge" d="M${top.join("L")}"/><path class="edge" d="M${low.join("L")}"/><text class="label" x="${l + 16}" y="34">Cut and replant</text><text class="label" x="${n(w - 18)}" y="${b - 18}" text-anchor="end">Hold</text><path class="cross" d="M${n(x(s.second))} 6V${b}M${l} ${n(y(s.price))}H${right}"/><circle class="here ${at.outcome}" cx="${n(x(s.second))}" cy="${n(y(s.price))}" r="9"/></svg>`;
}

/** Where the answer falls: the whole interval, against the point where the two choices are equal. */
export function gauge(s: State, w: number) {
  const { low, high, outcome } = discounted(s.price, s.first, s.second);
  const span = 400_000;
  const x = (c: number) => 4 + ((clamp(c, -span, span) + span) / (2 * span)) * (w - 8);
  const n = (v: number) => v.toFixed(1);
  const ticks = [-4, -2, 0, 2, 4].map(
    (k) => `<path class="grid" d="M${n(x(k * 100_000))} 26v22"/><text class="t" x="${n(x(k * 100_000))}" y="66" text-anchor="${k === -4 ? "start" : k === 4 ? "end" : "middle"}">${k ? `$${Math.abs(k)}k` : "equal"}</text>`,
  );
  return `<svg class="chart gaugemap" viewBox="0 0 ${w} 72" height="72" role="img" aria-label="Cutting against holding: ${change(low)} to ${change(high)}"><text class="tm hold" x="0" y="13">holding wins</text><text class="tm cut" x="${w}" y="13" text-anchor="end">cutting wins</text><path class="axis" d="M4 37H${w - 4}"/>${ticks.join("")}<rect class="span ${outcome}" x="${n(x(low))}" y="29" width="${n(Math.max(6, x(high) - x(low)))}" height="16" rx="6"/></svg>`;
}

function words(s: State) {
  const at = discounted(s.price, s.first, s.second);
  const cut = Math.ceil(edge(FAR, s.first, s.second));
  const hold = Math.floor(edge(NEAR, s.first, s.second));
  const flip = `On these payment days, cutting wins from ${dollars(cut)} a tonne and holding wins at ${dollars(hold)} or less.`;
  if (at.outcome === "harvest") return `<b>Cut and replant.</b> It beats holding by ${dollars(at.low)} to ${dollars(at.high)}. ${flip}`;
  if (at.outcome === "hold") return `<b>Hold.</b> Cutting would leave you ${dollars(-at.high)} to ${dollars(-at.low)} worse off. ${flip}`;
  return `<b>Too close to call.</b> Cutting comes out anywhere from ${change(at.low)} to ${change(at.high)} against holding, so the tool names no winner. ${flip}`;
}
/** The answer, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (s: State) => `<span>${words(s)}</span>`;
/** The longest answers of each kind, from prices $0.05 apart and payment days at once, in a year and in two. */
export function answers() {
  const days = [1, 365, 730];
  const prices = Array.from({ length: (HIGH - LOW) / 5 + 1 }, (_, i) => LOW + i * 5);
  const all = prices.flatMap((price) => days.flatMap((first) => days.map((second) => said({ price, first, second }))));
  return longest(all, 3, (t) => t.match(/<b>(\w+)/)?.[1] ?? "");
}
/** The prices that settle it when both lots are paid on day 61. */
export const flips = { cut: Math.ceil(edge(FAR, 61, 61)), hold: Math.floor(edge(NEAR, 61, 61)) };

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const text = $(root, "[data-said]");
  const dial = $(root, "[data-gauge]");
  const s = { ...start };
  let width = 900;
  let side = 320;
  const draw = () => {
    patch(host, map(s, width));
    patch(dial, gauge(s, side));
    patch(text, said(s));
  };
  // The answer keeps the room of the longest it can give, so that dragging a slider across a band does not move the map.
  room(text, answers());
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
    s.second = Math.round(clamp((event.clientX - box.left - 46) / (box.width - 50), 0, 1) * DAYS) || 1;
    s.price = Math.round(HIGH - clamp((event.clientY - box.top - 6) / (tall(width) - 40), 0, 1) * (HIGH - LOW));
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
  onWidth(dial, (w) => {
    side = w;
    draw();
  });
}
