/** The home page's behaviour: entrances, the chapter marker, and figures that load as they come near. */

type Figure = { default: (root: HTMLElement) => void | Promise<void> };
const figures: Record<string, () => Promise<Figure>> = {
  hero: () => import("../figures/hero"),
  bids: () => import("../figures/bids"),
  race: () => import("../figures/race"),
  rotation: () => import("../figures/rotation"),
  proof: () => import("../figures/proof"),
  stem: () => import("../figures/stem"),
  rules: () => import("../figures/rules"),
  roads: () => import("../figures/roads"),
  scale: () => import("../figures/scale"),
  attempts: () => import("../figures/attempts"),
  same: () => import("../figures/same"),
  cruise: () => import("../figures/cruise"),
  chain: () => import("../figures/chain"),
  loader: () => import("../figures/loader"),
  truck: () => import("../figures/truck"),
  haul: () => import("../figures/haul"),
  audit: () => import("../figures/audit"),
  hold: () => import("../figures/hold"),
  lidar: () => import("../figures/lidar"),
  map: () => import("../figures/map"),
  gym: () => import("../figures/gym"),
};

/** How many figures are being built. Scenes already on screen draw slowly meanwhile for a reason that has nothing to do
 *  with them; `pixels` in figures/lib reads this so that they do not take it for a slow device. */
const busy = (by: number) => {
  const html = document.documentElement;
  html.dataset.building = String(Number(html.dataset.building ?? 0) + by);
};
async function mount(el: HTMLElement) {
  const load = figures[el.dataset.fig!];
  if (!load) return;
  busy(1);
  try {
    await (await load()).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    const note = document.createElement("p");
    note.className = "noscript";
    note.textContent = "This didn’t load. Reloading the page usually brings it back.";
    el.append(note);
  } finally {
    busy(-1);
  }
}

/** Starts a figure once it comes within `margin` of the screen. */
const within = (margin: string, start: (el: HTMLElement) => void) => {
  const near = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        near.unobserve(e.target);
        start(e.target as HTMLElement);
      }
    },
    { rootMargin: `${margin} 0px` },
  );
  return near;
};
// The 3D scenes take a few seconds to build, done in short pieces so the page keeps moving, so they start further off.
/** The big scenes are built one at a time, the one nearest the middle of the screen first, so that the one in view
 *  does not share the page with one further off. */
const waiting: HTMLElement[] = [];
let making = false;
const off = (el: HTMLElement) => {
  const r = el.getBoundingClientRect();
  return Math.abs(r.top + r.height / 2 - innerHeight / 2);
};
const next = () => {
  if (making || !waiting.length) return;
  waiting.sort((a, b) => off(a) - off(b));
  making = true;
  void mount(waiting.shift()!).finally(() => {
    making = false;
    next();
  });
};
const [near, far] = [
  within("900px", (el) => void mount(el)),
  within("1800px", (el) => {
    waiting.push(el);
    queueMicrotask(next);
  }),
];
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) (["truck", "loader", "haul", "lidar"].includes(el.dataset.fig!) ? far : near).observe(el);

// Sample commands: one at a time.
for (const tabs of document.querySelectorAll<HTMLElement>("[data-tabs]"))
  tabs.addEventListener("click", (event) => {
    const picked = (event.target as Element).closest<HTMLButtonElement>("[data-tab]");
    if (!picked) return;
    for (const b of tabs.querySelectorAll("[data-tab]")) b.setAttribute("aria-pressed", String(b === picked));
    for (const run of tabs.querySelectorAll(".term-run")) run.classList.toggle("on", run.id === `run-${picked.dataset.tab}`);
  });

const shown = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      shown.unobserve(e.target);
      e.target.classList.add("seen");
    }
  },
  { rootMargin: "0px 0px -6% 0px", threshold: 0.02 },
);
for (const el of document.querySelectorAll(".reveal, .fig")) shown.observe(el);

// Marks the chapter being read, in the header and in the dock.
const spies = [...document.querySelectorAll<HTMLElement>("[data-spy]")];
const chapters = [...document.querySelectorAll<HTMLElement>("[data-chapter]")];
let current = "";
let queued = 0;
const spy = () => {
  queued = 0;
  const line = innerHeight * 0.42;
  const hit = chapters.find((c) => {
    const box = c.getBoundingClientRect();
    return box.top <= line && box.bottom > line;
  });
  const id = hit?.dataset.chapter ?? "";
  if (id === current) return;
  current = id;
  for (const a of spies) {
    if (a.dataset.spy === id) a.setAttribute("aria-current", "true");
    else a.removeAttribute("aria-current");
  }
};
addEventListener("scroll", () => (queued ||= requestAnimationFrame(spy)), { passive: true });
spy();
