/**
 * A mill's scale, watched one ticket at a time. The loads are drawn in the browser; the evidence after each one is the
 * engine's drift monitor, which may be read as often as anyone likes without raising the odds of a false alarm.
 */
import { run } from "../engine/client";
import { watchOpen, watchSee } from "../engine/jobs";
import { $, clamp, fmt, loop, onWidth, range, reduced, rng, room, seen, spent, stored } from "./lib";
import { patch } from "./patch";

/** Tons on a truck, dollars a ton, and how far two honest scales differ from load to load. */
export const TONS = 28;
export const PRICE = 38;
const NOISE = 0.012;
const PAST = 400;
/** Loads shown, and the point where the scale starts reading light. */
export const LOADS = 160;
export const FROM = 30;
export const ALARM = 20;
export const start = { light: 1.5, seed: 4 };

const normal = (u: () => number) => Math.sqrt(-2 * Math.log(1 - u())) * Math.cos(2 * Math.PI * u());
/** Past loads from when both scales agreed, and this season's, light by `light` percent from load `FROM` on. */
export function tickets(light: number, seed: number) {
  const u = rng(seed * 7919);
  const past = Array.from({ length: PAST }, () => 1 + NOISE * normal(u));
  const loads = Array.from({ length: LOADS }, (_, i) => 1 + NOISE * normal(u) - (i >= FROM ? light / 100 : 0));
  return { past, loads };
}
export interface Watched {
  loads: number[];
  evidence: ArrayLike<number>;
  alarm: number;
  light: number;
}
/** What the light scale has cost by a load, in dollars. */
export const cost = (light: number, load: number) => Math.max(0, load - FROM) * TONS * PRICE * (light / 100);
const odds = (log: number) => Math.exp(log);

/** Two strips on one line of loads: what the mill's scale read against the woods scale, and the evidence so far. */
export function chart(s: Watched, w: number, upTo = LOADS) {
  const small = w < 560;
  const h = small ? 340 : 380;
  const l = 52;
  const x = (i: number) => l + ((i + 0.5) / LOADS) * (w - l - 10);
  const mid = small ? 118 : 130;
  const y1 = (v: number) => (small ? 40 : 34) + ((1.045 - v) / 0.09) * (mid - (small ? 40 : 34));
  const base = h - 30;
  const top = Math.log(1000);
  const y2 = (log: number) => base - (clamp(log, 0, top) / top) * (base - mid - (small ? 62 : 48));
  const end = s.alarm && s.alarm <= upTo ? s.alarm : 0;
  const dots = s.loads
    .slice(0, upTo)
    .map((v, i) => `<circle class="${v < 1 ? "low" : "high"}${end && i >= end ? " after" : ""}" cx="${x(i).toFixed(1)}" cy="${y1(v).toFixed(1)}" r="${small ? 2 : 2.6}"/>`)
    .join("");
  const line = Array.from({ length: upTo }, (_, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y2(s.evidence[i] ?? 0).toFixed(1)}`).join("");
  const grid = [1, 10, 100, 1000].map((v) => `<path class="grid" d="M${l} ${y2(Math.log(v)).toFixed(1)}H${w - 10}"/><text class="t" x="${l - 8}" y="${(y2(Math.log(v)) + 4).toFixed(1)}" text-anchor="end">${fmt(v)}</text>`).join("");
  const alarm = y2(Math.log(ALARM));
  const found = end
    ? `<path class="caught" d="M${x(end - 1).toFixed(1)} 26V${base}"/><circle class="caughtdot" cx="${x(end - 1).toFixed(1)}" cy="${y2(Math.max(s.evidence[end - 1] ?? 0, Math.log(ALARM))).toFixed(1)}" r="6"/><text class="tw caughttext" x="${(x(end - 1) + (end > LOADS * 0.66 ? -9 : 9)).toFixed(1)}" y="${mid + (small ? 50 : 30)}" text-anchor="${end > LOADS * 0.66 ? "end" : "start"}">Caught at load ${end}</text>`
    : "";
  const began = s.light > 0 ? `<path class="cross" d="M${x(FROM - 0.5).toFixed(1)} 26V${mid + 4}"/><text class="t" x="${(x(FROM - 0.5) + 6).toFixed(1)}" y="${small ? 30 : 24}">the scale goes light</text>` : "";
  return `<svg class="chart watchmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="${end ? `The alarm sounds at load ${end}` : `No alarm in ${upTo} loads`}"><text class="tm" x="0" y="12">Mill weight against your own</text>${[1.03, 1, 0.97].map((v) => `<text class="t" x="${l - 8}" y="${(y1(v) + 4).toFixed(1)}" text-anchor="end">${v === 1 ? "same" : `${v > 1 ? "+" : "−"}3%`}</text>`).join("")}<path class="same" d="M${l} ${y1(1).toFixed(1)}H${w - 10}"/>${began}${dots}<text class="tm" x="0" y="${mid + 30}">Odds against an honest scale, to 1</text>${grid}<path class="alarmline" d="M${l} ${alarm.toFixed(1)}H${w - 10}"/><text class="alarmtext" x="${w - 12}" y="${(alarm - 7).toFixed(1)}" text-anchor="end">alarm at ${ALARM} to 1</text><path class="evidence" d="${line}"/>${found}${[1, 40, 80, 120, 160].map((k) => `<text class="t" x="${x(k - 1).toFixed(1)}" y="${h - 8}" text-anchor="middle">${k === 1 ? "load 1" : k}</text>`).join("")}</svg>`;
}
function words(s: Pick<Watched, "light" | "alarm">) {
  if (!s.light) return s.alarm ? `<b>A false alarm at load ${s.alarm}.</b> The monitor allows one in twenty honest scales, however often you look.` : "<b>An honest scale, and no alarm.</b> You can check after every load all year. The chance of a false alarm never passes one in twenty.";
  const year = 1200;
  if (!s.alarm) return `<b>Not caught in ${LOADS} loads.</b> A ${s.light}% error is hidden in ordinary scatter for longer. Keep feeding it tickets, or draw another season.`;
  if (s.alarm <= FROM) return `<b>A false alarm at load ${s.alarm}, before the scale changed.</b> The monitor allows this in one honest season in twenty. Draw another.`;
  return `<b>Caught ${s.alarm - FROM} loads after it went light.</b> By then it had cost $${fmt(cost(s.light, s.alarm))}. Left alone for ${fmt(year)} loads it would cost $${fmt(cost(s.light, year + FROM))}.`;
}
/** The answer, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (s: Pick<Watched, "light" | "alarm">) => `<span>${words(s)}</span>`;
/** The answer for every error the slider gives and every load the alarm can sound at, or none. */
export const answers = () =>
  Array.from({ length: 41 }, (_, i) => i / 10).flatMap((light) => Array.from({ length: LOADS + 1 }, (_, alarm) => said({ light, alarm })));
export const reads = (s: Watched) => {
  const best = Math.max(0, ...Array.from(s.evidence));
  return `<div class="read"><small>Strongest odds, to 1</small><b>${best > Math.log(1e6) ? "1,000,000+" : fmt(odds(best), best < Math.log(10) ? 1 : 0)}</b></div><div class="read"><small>Short on each load</small><b>$${((TONS * PRICE * s.light) / 100).toFixed(2)}</b></div>`;
};

export default async function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const answer = $(root, "[data-said]");
  const figures = $(root, "[data-reads]");
  const took = $(root, "[data-took]");
  // The answer keeps the room of the tallest it can give, so that a new season does not move the page under it.
  room(answer, stored(answer));
  const o = { ...start };
  let w = 0;
  let now: Watched | undefined;
  let upTo = 0;
  let turn = 0;
  const draw = () => {
    if (now && w) patch(host, chart(now, w, Math.max(1, Math.floor(upTo))));
  };
  const anim = loop(root, (dt) => {
    if (upTo >= LOADS) {
      anim.running = false;
      return;
    }
    upTo = Math.min(LOADS, upTo + dt * 55);
    draw();
    if (upTo >= LOADS) tell();
  }, false);
  const tell = () => {
    if (!now) return;
    patch(answer, said(now));
    patch(figures, reads(now));
  };
  const go = async (replay: boolean) => {
    const mine = ++turn;
    const t = tickets(o.light, o.seed);
    await run(watchOpen(t.past));
    if (mine !== turn) return;
    const { value, took: ms } = await run(watchSee(t.loads));
    if (mine !== turn) return;
    now = { loads: t.loads, light: o.light, evidence: value.evidence, alarm: value.alarm };
    root.dataset.alarm = String(value.alarm);
    took.textContent = `${LOADS} tickets weighed up in ${spent(ms)}`;
    if (replay && !reduced) {
      upTo = 1;
      anim.running = true;
    } else {
      upTo = LOADS;
      anim.running = false;
      draw();
    }
    tell();
  };
  range(root, "light", (v) => (v ? `${v}% light` : "honest"), (v) => {
    o.light = v;
    void go(false);
  });
  $(root, "[data-again]").addEventListener("click", () => {
    o.seed++;
    void go(true);
  });
  onWidth(host, (v) => {
    w = v;
    draw();
  });
  await go(false);
  if (!reduced) seen(host, () => void go(true));
}
