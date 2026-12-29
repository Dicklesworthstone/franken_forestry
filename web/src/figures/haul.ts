/**
 * Twelve loaded trucks and three mills. Pick a truck, then a mill, in the scene or on the board under it.
 *
 * This file holds the state, the words and the numbers, and runs without a DOM: the build draws `shell()` with it. The
 * landscape is in basket.ts, which loads only in the browser and only shows what it is told.
 */
import { blocked, current, loads, mills, net, optimize, worth, type Plan } from "../model/dispatch";
import { change, dollars, tons } from "../model/money";
import type { Basket, Shown } from "./basket";
import { $, reduced, room } from "./lib";
import { patch } from "./patch";

export interface State {
  plan: Plan;
  /** The truck in hand, and the mill that is shut today. */
  held: string;
  shut: string;
}
const crew = current();
export const best = optimize() as { plan: Plan; net: number };
export const start = (): State => ({ plan: { ...crew }, held: "", shut: "" });

export type Kind = "saw" | "chip" | "pulp";
const PRODUCTS: [product: string, kind: Kind, name: string, one: string][] = [
  ["Sawlog", "saw", "Sawlogs", "sawlog"],
  ["ChipNSaw", "chip", "Chip-n-saw", "chip-n-saw"],
  ["Pulpwood", "pulp", "Pulpwood", "pulpwood"],
];
const about = (product: string) => PRODUCTS.find(([p]) => p === product)!;
/** What the scene needs to know about each truck. */
export const trucks: [id: string, kind: Kind][] = loads.map((l) => [l.id, about(l.product)[1]]);
export const slots: Record<string, number> = Object.fromEntries(mills.map((m) => [m.name, m.slots]));

/**
 * Where things stand, in metres: x to the right, z toward the reader. A mill's yard opens at its gate and runs `turn`
 * degrees east of north, its bays side by side, `BAY` apart, the first one `DEEP` in from the gate.
 */
export const BAY = 5.8;
export const DEEP = 19;
export const LANE = 17.5;
export interface Yard {
  name: string;
  gate: [x: number, z: number];
  turn: number;
  bays: number;
  /** Where its road leaves the main road. */
  fork: [x: number, z: number];
}
export const yards: Yard[] = [
  { name: "Ridge", gate: [-69, 7], turn: -12, bays: slots.Ridge!, fork: [-58, 33] },
  { name: "Fork", gate: [5, -18], turn: 5, bays: slots.Fork!, fork: [3, 17] },
  { name: "Valley", gate: [77, 19], turn: 12, bays: slots.Valley!, fork: [70, 41] },
];
export const mainRoad: [number, number][] = [
  [-330, 92], [-230, 72], [-150, 50], [-94, 39], [-58, 33], [-26, 23], [4, 18], [35, 22.5], [70, 41], [112, 54], [170, 56], [250, 42], [340, 30],
];
export const landing: [x: number, z: number] = [-1, 45];
export const tractRoad: [number, number][] = [[-14, 20], [-16, 29], [-12, 36.5], [-6.2, 40.9], [1, 46.3], [11.4, 54.1], [20, 60.5]];

/** The best plan for today's gates, or how many loads have nowhere to go. */
const answers = new Map<string, ReturnType<typeof optimize>>([["", best]]);
function answer(shut: string) {
  if (!answers.has(shut)) answers.set(shut, optimize({ [shut]: 0 }));
  return answers.get(shut)!;
}

/** What the held truck would do at a mill: earn this much, or be turned away for this reason. */
function offer(s: State, mill: (typeof mills)[number]): { open: boolean; why: string; earns: number } {
  const load = loads.find((l) => l.id === s.held);
  if (!load) return { open: false, why: "Pick a truck first", earns: 0 };
  const earns = worth(load.id, mill.name);
  if (s.plan[load.id] === mill.name) return { open: false, why: `${load.id} is here`, earns };
  const why = s.shut === mill.name ? "closed" : blocked(s.plan, load, mill);
  if (!why) return { open: true, why: "", earns };
  const words = why.replace(load.product, about(load.product)[3]);
  return { open: false, why: words[0]!.toUpperCase() + words.slice(1), earns };
}

const here = (s: State, mill: string) => loads.filter((l) => s.plan[l.id] === mill);
/** What a mill leaves the seller for the loads sent there, after its setup cost. */
const earned = (s: State, m: (typeof mills)[number]) => {
  const list = here(s, m.name);
  return list.length ? list.reduce((sum, l) => sum + worth(l.id, m.name), 0) - m.fixed : 0;
};

function status(s: State) {
  const top = answer(s.shut);
  const now = net(s.plan);
  const waiting = here(s, s.shut).length;
  const moved = loads.filter((l) => s.plan[l.id] !== crew[l.id]).length;
  return { top, now, waiting, moved, done: "net" in top && !waiting && now >= top.net };
}

function said(s: State) {
  const { top, now, waiting, moved } = status(s);
  if ("short" in top)
    return `<b>With ${s.shut} shut, ${loads.length - top.short} of the 12 loads fit.</b> ${top.short === 1 ? "One truck has" : `${top.short === 2 ? "Two" : top.short} trucks have`} nowhere to go. You find that out before anyone drives.`;
  if (waiting === 1) return "<b>One load needs another mill.</b> Move it yourself or show the best plan.";
  if (waiting) return `<b>${waiting} loads need another mill.</b> Move them yourself or show the best plan.`;
  if (now >= top.net)
    return `<b>No plan beats this one.</b> ${moved} trucks changed mills, and the shift nets ${change(now - net(crew))} against the crew’s list.`;
  return `<b>${dollars(top.net - now)} left to find.</b> ${moved ? `You have moved ${moved} ${moved === 1 ? "truck" : "trucks"} so far.` : "This is the crew’s list as written."}`;
}

/** The shift's total, against the best there is today. */
function total(s: State) {
  const { top, now, waiting, done } = status(s);
  const share = waiting || !("net" in top) ? 0 : Math.max(0, now / top.net);
  const vs = now - net(crew);
  return `<div class="hud-card hud-tl wb-total${done ? " done" : ""}"><p class="micro">What the shift nets</p><p class="wb-sum${waiting ? " open" : ""}"><b data-sum="${waiting ? "" : now}">${waiting ? "Unfinished" : dollars(now)}</b><span>${waiting ? `${waiting} at a closed mill` : vs ? `${change(vs, 0)} against the crew’s list` : "the crew’s list"}</span></p><div class="race"><i><i style="width:${(share * 100).toFixed(1)}%"></i></i><p><span>Your plan</span><span>${"net" in top ? `Best plan <b>${dollars(top.net)}</b>` : "No plan fits every load"}</span></p></div></div>`;
}

/** What a load of each product earns at each mill. With a truck in hand, what that truck earns. */
function table(s: State) {
  const held = loads.find((l) => l.id === s.held);
  const most = Math.max(...loads.flatMap((l) => mills.map((m) => worth(l.id, m.name))));
  const cell = (m: (typeof mills)[number], product: string) => {
    if (!m.limits[product]) return `<td class="none">not taken</td>`;
    const of = held?.product === product ? [held] : loads.filter((l) => l.product === product);
    const all = of.map((l) => worth(l.id, m.name));
    const lo = Math.min(...all);
    const hi = Math.max(...all);
    const rival = mills.filter((o) => o.limits[product]).map((o) => Math.max(...of.map((l) => worth(l.id, o.name))));
    const first = hi === Math.max(...rival);
    return `<td class="${first ? "first" : ""}"><i style="width:${((hi / most) * 100).toFixed(1)}%"></i>${lo === hi ? dollars(lo, 0) : `${dollars(lo, 0)}–${dollars(hi, 0).slice(1)}`}</td>`;
  };
  return `<div class="hud-card hud-tr wb-worth"><table><caption class="micro">${held ? `${held.id} would earn` : "What one load earns"}</caption><thead><tr><td></td>${PRODUCTS.map(([p, kind, name]) => `<th scope="col" class="${kind}${held ? (held.product === p ? " on" : " dim") : ""}">${name}</th>`).join("")}</tr></thead><tbody>${mills
    .map(
      (m) =>
        `<tr${s.shut === m.name ? ' class="shut"' : ""}><th scope="row">${m.name}</th>${PRODUCTS.map(([p, kind]) => cell(m, p).replace('class="', `class="${kind}${held && held.product !== p ? " dim" : ""} `)).join("")}</tr>`,
    )
    .join("")}</tbody></table></div>`;
}

/** The board: every truck and every slot, as buttons. */
function board(s: State) {
  const row = mills.map((m) => {
    const list = here(s, m.name);
    const shut = s.shut === m.name;
    const o = offer(s, m);
    const chips = list.map((l) => {
      const [, kind, name] = about(l.product);
      const gain = worth(l.id, m.name);
      // Spoken, it starts with what the chip shows (WCAG 2.5.3), so a reader who says what they see presses it.
      const shows = shut ? "Waiting" : dollars(gain, 0);
      const said = `${l.id} ${shows} at ${m.name}${shut ? ", closed" : ""}, ${tons(l.quantity)} tons of ${name.toLowerCase()}`;
      return `<button type="button" class="wb-truck ${kind}${s.plan[l.id] === crew[l.id] ? "" : " moved"}" data-load="${l.id}" aria-pressed="${s.held === l.id}" aria-label="${said}"><b>${l.id}</b><span>${shows}</span></button>`;
    });
    while (chips.length < m.slots) chips.push(`<i class="wb-free" aria-hidden="true"></i>`);
    const text = o.open ? `Send ${s.held} here for ${dollars(o.earns, 0)}` : o.why;
    return `<section class="wb-mill${shut ? " shut" : ""}${o.open ? " target" : ""}${s.held ? " asking" : ""}"><header><h4>${m.name}</h4><p>${shut ? "Closed today" : `${list.length} of ${m.slots} slots used`}</p><button type="button" class="wb-send" data-drop="${m.name}"${o.open ? "" : " disabled"}>${text}</button><button type="button" class="wb-gate" data-gate="${m.name}" aria-pressed="${shut}">${shut ? "Reopen" : "Close"}<span class="sr"> ${m.name}</span></button></header><div class="wb-yard">${chips.join("")}</div></section>`;
  });
  return `<div class="wb-board">${row.join("")}</div>`;
}

const REDO = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12a8 8 0 1 0 2.6-5.9M4 4v5h5"/></svg>`;

/** Everything that changes: the panels over the scene, and the strip and the board under it. */
export function view(s: State) {
  return `${total(s)}${table(s)}<div class="hud-card hud-bl wb-said"><p class="answer" aria-live="polite">${said(s)}</p></div><div class="wb-bar"><button type="button" class="btn sm go" data-best${"short" in answer(s.shut) ? " disabled" : ""}>Show the best plan</button><button type="button" class="btn sm" data-reset>${REDO}Start over</button><ul class="legend">${PRODUCTS.map(([, k, name]) => `<li class="${k}">${name}</li>`).join("")}</ul></div>${board(s)}`;
}

/** What is pinned to a mill in the scene: its name, its slots, what it earns, and what the held truck would do there. */
function tag(s: State, m: (typeof mills)[number]) {
  const list = here(s, m.name);
  const o = offer(s, m);
  const pips = Array.from({ length: m.slots }, (_, i) => `<i class="${list[i] ? about(list[i].product)[1] : ""}"></i>`).join("");
  const ask = s.held && s.shut !== m.name ? `<em class="${o.open ? "yes" : ""}">${o.open ? `${s.held} earns ${dollars(o.earns, 0)}` : o.why}</em>` : "";
  return s.shut === m.name
    ? `<strong>${m.name}</strong><b class="shut">Closed</b>${list.length ? `<small>${list.length} waiting</small>` : ""}`
    : `<strong>${m.name}</strong><b>${dollars(earned(s, m), 0)}</b><span class="pips">${pips}</span><small>${list.length} of ${m.slots}</small>${ask}`;
}
const tags = (s: State) => Object.fromEntries(mills.map((m) => [m.name, tag(s, m)]));
const truckTag = (s: State, id: string) => {
  const l = loads.find((x) => x.id === id)!;
  const mill = s.plan[id]!;
  return `<strong>${id}</strong><b>${s.shut === mill ? "Waiting" : dollars(worth(id, mill), 0)}</b>`;
};

/** A plain map of the same place, for a page without scripts or a browser without WebGL. */
export function sketch(s: State) {
  /** A smooth line through the points. */
  const path = (pts: [number, number][]) =>
    pts
      .map((p, i) => {
        if (!i) return `M${p}`;
        const [a, b, c] = [pts[i - 2] ?? pts[i - 1]!, pts[i - 1]!, pts[i + 1] ?? p];
        return `C${[b[0] + (p[0] - a[0]) / 6, b[1] + (p[1] - a[1]) / 6, p[0] - (c[0] - b[0]) / 6, p[1] - (c[1] - b[1]) / 6, ...p].map((n) => +n.toFixed(1)).join(" ")}`;
      })
      .join("");
  const plots = yards.map((y) => {
    const list = here(s, y.name);
    const wide = LANE * 2 + 8;
    const deep = DEEP + y.bays * BAY + 4;
    const bays = Array.from({ length: y.bays }, (_, i) => {
      const at = -(DEEP + (i + 0.5) * BAY);
      const l = list[i];
      return `<rect x="-10.5" y="${(at - 2.2).toFixed(1)}" width="21" height="4.4" rx="1" class="${l ? about(l.product)[1] : "free"}"/>`;
    });
    return `<path class="road" d="${path([y.fork, y.gate])}"/><g transform="translate(${y.gate}) rotate(${y.turn})"${s.shut === y.name ? ' class="shut"' : ""}><rect class="pad" x="${-wide / 2}" y="${-deep}" width="${wide}" height="${deep - 6}" rx="4"/>${bays.join("")}<text y="${-deep - 5}">${y.name}</text></g>`;
  });
  return `<svg class="wb-sketch" viewBox="-120 -110 240 200" preserveAspectRatio="xMidYMid meet" aria-hidden="true"><path class="tract" d="M-52 42L-20 34 26 42 40 96 -48 100Z"/><path class="road main" d="${path(mainRoad)}"/><path class="road dirt" d="${path(tractRoad)}"/>${plots.join("")}</svg>`;
}

/** The whole figure as the server draws it: the crew's list, every number and every button, with the map as its picture. */
export const shell = () =>
  `<div class="basket"><div class="scene-view wb-view"><canvas role="img" aria-label="A logging tract, its roads and three mills, seen from the air. Twelve loaded log trucks stand in the mills’ bays."></canvas><div data-sketch>${sketch(start())}</div><div class="wb-shade"></div><div class="scene-labels" aria-hidden="true"></div></div><div class="wb-live" data-panels>${view(start())}</div></div>`;

export default function (root: HTMLElement) {
  const panels = $(root, "[data-panels]");
  const plot = $(root, "[data-sketch]");
  let s = start();
  let scene: Basket | undefined;
  /** The truck and the mill under the pointer or the keyboard, on the board or in the scene. */
  let over = "";
  let aim = "";
  let sum = net(s.plan);

  const shown = (): Shown => ({
    plan: s.plan,
    held: s.held,
    shut: s.shut,
    over: over || s.held,
    aim,
    open: s.held ? mills.filter((m) => offer(s, m).open).map((m) => m.name) : [],
    tags: tags(s),
    tag: over || s.held ? truckTag(s, over || s.held) : "",
  });
  const tell = () => {
    if (scene) scene.show(shown());
    else patch(plot, sketch(s));
  };

  /** Runs the big number from what it was to what it is. */
  let raf = 0;
  const count = () => {
    const el = $(panels, "[data-sum]");
    const to = Number(el.dataset.sum || NaN);
    cancelAnimationFrame(raf);
    if (!Number.isFinite(to) || to === sum) return;
    const from = sum;
    sum = to;
    if (reduced) return;
    const t0 = performance.now();
    const step = (t: number) => {
      const k = Math.min(1, Math.max(0, (t - t0) / 1100));
      el.textContent = dollars(Math.round(from + (to - from) * (1 - (1 - k) ** 4)));
      if (k < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  };

  const chips = () => [...panels.querySelectorAll<HTMLElement>("[data-load]")];
  const draw = (follow = (document.activeElement as HTMLElement | null)?.dataset.load) => {
    const before = new Map(chips().map((e) => [e.dataset.load!, e.getBoundingClientRect()]));
    patch(panels, view(s));
    // Trucks are drawn mill by mill, so a move gives a truck another element. Focus follows the truck.
    if (follow) panels.querySelector<HTMLElement>(`[data-load="${follow}"]`)?.focus({ preventScroll: true });
    count();
    tell();
    if (reduced) return;
    for (const el of chips()) {
      const a = before.get(el.dataset.load!);
      const b = el.getBoundingClientRect();
      if (!a || (Math.abs(a.left - b.left) < 1 && Math.abs(a.top - b.top) < 1)) continue;
      el.animate(
        [
          { transform: `translate(${a.left - b.left}px, ${a.top - b.top}px)`, zIndex: 2 },
          { transform: "none", zIndex: 2 },
        ],
        { duration: 620, easing: "cubic-bezier(0.22, 1, 0.36, 1)" },
      );
    }
  };

  const pick = (id: string) => {
    s.held = s.held === id ? "" : id;
    aim = "";
    draw();
  };
  const send = (mill: string, follow = false) => {
    const m = mills.find((x) => x.name === mill)!;
    if (!s.held || !offer(s, m).open) return;
    const id = s.held;
    s.plan = { ...s.plan, [id]: mill };
    s.held = "";
    over = aim = "";
    draw(follow ? id : undefined);
  };
  panels.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLElement>("button");
    if (!button) return;
    const { load, drop, gate } = button.dataset;
    if (load) pick(load);
    else if (drop) send(drop, true);
    else if (gate) {
      s.shut = s.shut === gate ? "" : gate;
      s.held = aim = "";
      draw();
    } else if ("best" in button.dataset) {
      const top = answer(s.shut);
      if ("plan" in top) s.plan = { ...top.plan };
      s.held = over = aim = "";
      draw();
    } else if ("reset" in button.dataset) {
      s = start();
      over = aim = "";
      draw();
    }
  });
  const look = (event: Event) => {
    const button = (event.target as Element).closest?.<HTMLElement>("[data-load], [data-drop]");
    const on = event.type === "pointerover" || event.type === "focusin";
    const nextOver = (on && button?.dataset.load) || "";
    const nextAim = (on && button?.dataset.drop) || "";
    if (nextOver === over && nextAim === aim) return;
    over = nextOver;
    aim = nextAim;
    if (scene) tell();
  };
  for (const type of ["pointerover", "pointerout", "focusin", "focusout"]) panels.addEventListener(type, look);
  root.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && s.held) pick(s.held);
  });

  draw();
  // Under 900 px the answer stands over the board, so it keeps the room of the longest thing it can say: otherwise
  // closing a mill or showing the best plan moves the board, and the button just pressed, under one's finger.
  const states = [start(), ...mills.map((m) => ({ ...start(), shut: m.name })), { ...start(), plan: { ...best.plan } }];
  const strip = (t: string) => `<p class="answer">${t}</p>`;
  room($(panels, ".wb-said"), states.map((v) => strip(said(v))), (px) => panels.style.setProperty("--said", `${px}px`));
  void (async () => {
    try {
      const { basket } = await import("./basket");
      const built = await basket($(root, ".wb-view"), shown(), {
        pick,
        send,
        look(truck, mill) {
          if (truck === over && mill === aim) return;
          over = truck;
          aim = mill;
          tell();
        },
      });
      if (!built) {
        root.dataset.flat = "";
        return;
      }
      scene = built;
      tell();
      root.dataset.live = "";
    } catch (error) {
      // No WebGL: the map stays, and follows the board.
      console.warn("The mills are drawn as a flat map", error);
      root.dataset.flat = "";
    }
  })();
}
