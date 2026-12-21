/** Twelve loaded trucks and three mills. Tap a truck, then a mill. */
import { blocked, current, loads, mills, net, optimize, worth, type Plan } from "../model/dispatch";
import { change, dollars, tons } from "../model/money";
import { $, reduced } from "./lib";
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
const NAMES: Record<string, [string, string]> = {
  Sawlog: ["saw", "Sawlogs"],
  ChipNSaw: ["chip", "Chip-n-saw"],
  Pulpwood: ["pulp", "Pulpwood"],
};
const TOP = 1_000_000;

/** The answer for today's gates: a plan, or how many loads have nowhere to go. */
const answers = new Map<string, ReturnType<typeof optimize>>([["", best]]);
function answer(shut: string) {
  if (!answers.has(shut)) answers.set(shut, optimize({ [shut]: 0 }));
  return answers.get(shut)!;
}

function drop(s: State, mill: (typeof mills)[number]): [text: string, open: boolean] {
  const load = loads.find((l) => l.id === s.held);
  if (!load) return ["Pick a truck first", false];
  if (s.plan[load.id] === mill.name) return [`${load.id} is here`, false];
  const why = s.shut === mill.name ? "closed" : blocked(s.plan, load, mill);
  if (!why) return [`Send ${load.id} here for ${dollars(worth(load.id, mill.name), 0)}`, true];
  const words = why.replace("ChipNSaw", "chip-n-saw").replace("Sawlog", "sawlog").replace("Pulpwood", "pulpwood");
  return [words[0]!.toUpperCase() + words.slice(1), false];
}

export function view(s: State) {
  const top = answer(s.shut);
  const now = net(s.plan);
  const waiting = loads.filter((l) => s.plan[l.id] === s.shut).length;
  const moved = loads.filter((l) => s.plan[l.id] !== crew[l.id]).length;

  const yards = mills.map((m) => {
    const here = loads.filter((l) => s.plan[l.id] === m.name);
    const shut = s.shut === m.name;
    const [text, open] = drop(s, m);
    const trucks = here.map((l) => {
      const [kind, name] = NAMES[l.product]!;
      const gain = worth(l.id, m.name);
      return `<button type="button" class="truck ${kind}${s.plan[l.id] === crew[l.id] ? "" : " moved"}" data-load="${l.id}" aria-pressed="${s.held === l.id}" aria-label="${l.id}, ${name}, ${tons(l.quantity)} tons, earns ${dollars(gain)} at ${m.name}"><b>${l.id}</b><span>${dollars(gain, 0)}</span></button>`;
    });
    return `<section class="mill${shut ? " shut" : ""}${open ? " target" : ""}" data-mill="${m.name}"><header><h4>${m.name}</h4><p>${shut ? "Closed today" : `${here.length} of ${m.slots} slots used`}</p><button type="button" class="gate" data-gate="${m.name}" aria-pressed="${shut}">${shut ? "Reopen" : "Close"}<span class="sr"> ${m.name}</span></button></header><div class="yard">${trucks.join("")}</div><button type="button" class="drop" data-drop="${m.name}"${open ? "" : " disabled"}>${text}</button></section>`;
  });

  const said =
    "short" in top
      ? `<b>With ${s.shut} shut, ${loads.length - top.short} of the 12 loads fit.</b> ${top.short === 1 ? "One truck has" : `${top.short === 2 ? "Two" : top.short} trucks have`} nowhere to go. You find that out before anyone drives.`
      : waiting
        ? `<b>${waiting} loads need another mill.</b> Move them yourself or show the best plan.`
        : now >= top.net
          ? `<b>No plan beats this one.</b> ${moved} trucks changed mills, and the shift nets ${change(now - net(crew))} against the crew’s list.`
          : `<b>${dollars(top.net - now)} left to find.</b> ${moved ? `You have moved ${moved} ${moved === 1 ? "truck" : "trucks"} so far.` : "This is the crew’s list as written."}`;
  const wide = (cents: number) => `${((Math.max(0, cents) / TOP) * 100).toFixed(1)}%`;
  return `<div class="mills">${yards.join("")}</div><ul class="legend">${Object.values(NAMES)
    .map(([k, label]) => `<li class="${k}">${label}</li>`)
    .join("")}</ul><div class="race"><p${"net" in top && !waiting && now >= top.net ? ' class="done"' : ""}><span>Your plan</span><i style="width:${waiting ? 0 : wide(now)}"></i><b>${waiting ? "Unfinished" : dollars(now)}</b></p><p><span>Best plan</span><i style="width:${"net" in top ? wide(top.net) : 0}"></i><b>${"net" in top ? dollars(top.net) : "None fits"}</b></p></div><p class="answer">${said}</p>`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  let s = start();
  const trucks = () => [...host.querySelectorAll<HTMLElement>("[data-load]")];
  const draw = (follow = (document.activeElement as HTMLElement | null)?.dataset.load) => {
    const before = new Map(trucks().map((e) => [e.dataset.load!, e.getBoundingClientRect()]));
    patch(host, view(s));
    // Trucks are drawn mill by mill, so a move gives a truck another element. Focus follows the truck.
    if (follow) host.querySelector<HTMLElement>(`[data-load="${follow}"]`)?.focus({ preventScroll: true });
    if (reduced) return;
    for (const el of trucks()) {
      const a = before.get(el.dataset.load!);
      const b = el.getBoundingClientRect();
      if (!a || (Math.abs(a.left - b.left) < 1 && Math.abs(a.top - b.top) < 1)) continue;
      el.animate(
        [
          { transform: `translate(${a.left - b.left}px, ${a.top - b.top}px)`, zIndex: 2 },
          { transform: "none", zIndex: 2 },
        ],
        { duration: 520, easing: "cubic-bezier(0.22, 1, 0.36, 1)" },
      );
    }
  };
  host.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLElement>("button");
    if (!button) return;
    const { load, drop: mill, gate } = button.dataset;
    if (load) s.held = s.held === load ? "" : load;
    else if (mill && s.held) {
      const id = s.held;
      s.plan = { ...s.plan, [id]: mill };
      s.held = "";
      return draw(id);
    } else if (gate) {
      s.shut = s.shut === gate ? "" : gate;
      s.held = "";
    }
    draw();
  });
  $(root, "[data-best]").addEventListener("click", () => {
    const top = answer(s.shut);
    if ("plan" in top) s.plan = { ...top.plan };
    s.held = "";
    draw();
  });
  $(root, "[data-reset]").addEventListener("click", () => {
    s = start();
    draw();
  });
  draw();
}
