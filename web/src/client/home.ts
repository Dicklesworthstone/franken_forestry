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
  truck: () => import("../figures/truck"),
  haul: () => import("../figures/haul"),
  audit: () => import("../figures/audit"),
  hold: () => import("../figures/hold"),
  lidar: () => import("../figures/lidar"),
  map: () => import("../figures/map"),
  gym: () => import("../figures/gym"),
};

async function mount(el: HTMLElement) {
  const load = figures[el.dataset.fig!];
  if (!load) return;
  try {
    await (await load()).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    const note = document.createElement("p");
    note.className = "noscript";
    note.textContent = "This didn’t load. Reloading the page usually brings it back.";
    el.append(note);
  }
}

const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      near.unobserve(e.target);
      void mount(e.target as HTMLElement);
    }
  },
  { rootMargin: "900px 0px" },
);
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) near.observe(el);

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
