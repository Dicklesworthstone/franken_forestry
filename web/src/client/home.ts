/** The home page's behaviour: entrances, the chapter marker, and figures that load as they come near. */

type Figure = { default: (root: HTMLElement) => void | Promise<void> };
const figures: Record<string, () => Promise<Figure>> = {
  hero: () => import("../figures/hero"),
  bids: () => import("../figures/bids"),
  race: () => import("../figures/race"),
  rotation: () => import("../figures/rotation"),
  biophysical: () => import("../figures/biophysical"),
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
/** The figures drawn with WebGL. */
const drawnWithWebGL = new Set(["hero", "loader", "truck", "haul", "lidar", "biophysical"]);
/** A phone can take a page's WebGL contexts away, as when its tab sits in the background, and give them back empty:
 *  the scene's pictures and baked textures go with them. Meanwhile a lost canvas showed white, and once given back
 *  black or washed out. So when a context goes, the canvas makes way for the still under it; when it comes back, the
 *  figure starts again on a fresh copy of what the server drew, once it is near the screen. */
function recover(el: HTMLElement) {
  const drawn = el.cloneNode(true) as HTMLElement;
  el.addEventListener(
    "webglcontextlost",
    (event) => {
      (event.target as HTMLElement).style.visibility = "hidden";
      for (const x of [el, ...el.querySelectorAll<HTMLElement>("[data-live]")]) delete x.dataset.live;
    },
    true,
  );
  el.addEventListener(
    "webglcontextrestored",
    (event) => {
      // three.js would set itself up again on the context given back, without the scene's baked textures. The fresh
      // copy opens a context of its own, so this one is let go.
      event.stopPropagation();
      (event.target as HTMLCanvasElement).getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext();
      restart(el, drawn);
    },
    { capture: true, once: true },
  );
}
async function mount(el: HTMLElement) {
  const load = figures[el.dataset.fig!];
  if (!load) return;
  if (drawnWithWebGL.has(el.dataset.fig!)) recover(el);
  busy(1);
  try {
    await (await load()).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    // home.css then gives back what the server drew all its height.
    el.dataset.failed = "";
    const note = document.createElement("p");
    note.className = "noscript";
    note.textContent = "This didn’t load. Reloading the page usually brings it back.";
    el.append(note);
  } finally {
    busy(-1);
  }
}

/* ---------- Sections far from the screen ---------- */
// On a plain visit to the top (`later`, set in the head), home.css skips laying out these sections until they are
// marked near. Each is marked as it comes within 2400 px of the screen, before a figure in it can start (1800 px off at
// most); every one up to the target of an in-page link before the link jumps, so that it lands on the true place; and
// the rest one at a time once the page is idle, so that it soon has its true length.
const skipped = new Set<HTMLElement>(
  document.documentElement.classList.contains("later") ? document.querySelectorAll<HTMLElement>(".chapter > section, #main > .versus, #main > .libcta") : [],
);
const page = document.documentElement;
const main = document.getElementById("main");
/** What the reader's place is taken from: the block in the middle of the screen. */
const BLOCK = "p, li, dt, dd, h1, h2, h3, h4, figure, figcaption, canvas, svg, img, table, pre, blockquote, button, label, section, div";
// A section laid out above the reader changes the height of everything above them: the race's by 1,770 px at phone
// size. Browsers keep the reader's place by moving the scroll as much (scroll anchoring), and at once, but not always:
// Chrome lets it go while a block on screen is still sliding into place, and Firefox missed it too; and one that
// straddles the top of the screen is the browser's own anchor while skipped, so that what it grows by below its top is
// never made up. A passage opened from a search result's link (#:~:text=) left the screen a second later, as the
// sections above it were laid out: 6 of 8 in Chrome, 8 of 8 in Firefox. So where a section starts above the screen, the
// block in the middle of the screen is put back where it was, which is nothing where the browser has kept the place.
const bring = (el: HTMLElement) => {
  if (!skipped.delete(el)) return;
  approach.unobserve(el);
  const ref = el.getBoundingClientRect().top < 0 ? document.elementFromPoint(page.clientWidth / 2, innerHeight / 2)?.closest(BLOCK) : null;
  const top = ref && main?.contains(ref) && !ref.contains(el) && !el.contains(ref) ? ref.getBoundingClientRect().top : null;
  el.classList.add("near");
  if (top === null) return;
  const by = ref!.getBoundingClientRect().top - top;
  if (Math.abs(by) >= 1) scrollBy({ top: by, behavior: "instant" });
};
const approach = new IntersectionObserver(
  (entries) => {
    for (const e of entries) if (e.isIntersecting) bring(e.target as HTMLElement);
  },
  { rootMargin: "2400px 0px" },
);
const upTo = (target: Element) => {
  for (const el of skipped) if (el.contains(target) || el.compareDocumentPosition(target) & Node.DOCUMENT_POSITION_FOLLOWING) bring(el);
};
const named = (hash: string) => {
  try {
    return hash.length > 1 ? document.getElementById(decodeURIComponent(hash.slice(1))) : null;
  } catch {
    return null;
  }
};
for (const el of skipped) approach.observe(el);
// A jump far down the page (a passage opened from a search result's link, the find bar, a dragged scroll bar) lands
// among sections still skipped. Chrome lays out those within a screen or so of the view itself, in the next frame, and
// the approach above is a task that came after it in 2 of 3 tries, so that the straddling section's growth went
// uncorrected and the passage fell 746 px, off the screen. So on a jump the sections near the view are brought at once,
// in the scroll's own event.
let at = scrollY;
const jumped = () => {
  if (!skipped.size) return removeEventListener("scroll", jumped);
  if (Math.abs(scrollY - at) >= innerHeight)
    for (const el of [...skipped]) {
      const r = el.getBoundingClientRect();
      if (r.bottom > -2400 && r.top < innerHeight + 2400) bring(el);
    }
  at = scrollY;
};
addEventListener("scroll", jumped, { passive: true });

/* ---------- Jumps ---------- */
// A link to another place in the page scrolls the reader past figures that would start as they came near. They wait
// until the scroll ends, for they cannot be seen, and a figure that changes height as it starts moves the place the
// scroll is going to: the browser keeps the reader's place by moving the scroll, and WebKit then ends a smooth scroll
// where it is, thousands of pixels short.
let jumping = false;
let settle: ReturnType<typeof setTimeout> | undefined;
const passed = new Map<Element, IntersectionObserver>();
const ends = "onscrollend" in window;
const land = () => {
  if (!jumping) return;
  jumping = false;
  clearTimeout(settle);
  // Watched again, each starts at once if it is near where the reader landed.
  for (const [el, watch] of passed) watch.observe(el);
  passed.clear();
};
// A jump ends at `scrollend`, or where that is missing once a quarter of a second passes without a scroll; one that
// never scrolls, a second after the click.
addEventListener(
  "scroll",
  () => {
    if (!jumping) return;
    clearTimeout(settle);
    settle = setTimeout(land, ends ? 3000 : 250);
  },
  { passive: true },
);
addEventListener("scrollend", land);
addEventListener(
  "click",
  (event) => {
    const link = event.target instanceof Element ? event.target.closest<HTMLAnchorElement>("a[href^='#']") : null;
    const target = link && named(link.hash);
    if (!target) return;
    upTo(target);
    jumping = true;
    clearTimeout(settle);
    settle = setTimeout(land, 1000);
  },
  true,
);
// Safari has no idle callback: there each is laid out just after a frame is drawn, the longest wait before the next.
const idle = (fn: (deadline?: IdleDeadline) => void) =>
  "requestIdleCallback" in window ? requestIdleCallback(fn, { timeout: 1500 }) : requestAnimationFrame(() => setTimeout(fn, 0));
const rest = (deadline?: IdleDeadline) => {
  // Each is laid out here, in time the page has spare, rather than in the next frame, where it would hold a scene. The
  // biggest takes about 15 ms at phone size, under the 23 ms the scenes keep their steps to.
  while (skipped.size && (!deadline || deadline.didTimeout || deadline.timeRemaining() > 6)) {
    const [el] = skipped;
    bring(el!);
    void el!.offsetHeight;
    if (!deadline || deadline.didTimeout) break;
  }
  if (skipped.size) idle(rest);
};
addEventListener("load", () => setTimeout(() => idle(rest), 1000), { once: true });

/** Starts a figure once it comes within `margin` of the screen, unless a link is only taking the reader past it. */
const within = (margin: string, start: (el: HTMLElement) => void) => {
  const near = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        near.unobserve(e.target);
        if (jumping) passed.set(e.target, near);
        else start(e.target as HTMLElement);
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
const big = (el: HTMLElement) => ["truck", "loader", "haul", "lidar", "biophysical"].includes(el.dataset.fig!);
const [near, far] = [
  within("900px", (el) => void mount(el)),
  within("1800px", (el) => {
    waiting.push(el);
    queueMicrotask(next);
  }),
];
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) (big(el) ? far : near).observe(el);

/** Puts a fresh copy of what the server drew in place of a figure whose graphics context was given back empty, to start
 *  as the first did once it is near the screen. Out of the page, the old scene's loops stop (figures/lib `loop`). */
function restart(old: HTMLElement, drawn: HTMLElement) {
  const fresh = drawn.cloneNode(true) as HTMLElement;
  // Already shown, it does not come in again.
  if (old.classList.contains("seen")) fresh.classList.add("seen");
  else entrance(fresh);
  old.replaceWith(fresh);
  (big(fresh) ? far : near).observe(fresh);
}

// Sample commands: one at a time.
for (const tabs of document.querySelectorAll<HTMLElement>("[data-tabs]"))
  tabs.addEventListener("click", (event) => {
    const picked = (event.target as Element).closest<HTMLButtonElement>("[data-tab]");
    if (!picked) return;
    for (const b of tabs.querySelectorAll("[data-tab]")) b.setAttribute("aria-pressed", String(b === picked));
    for (const run of tabs.querySelectorAll(".term-run")) run.classList.toggle("on", run.id === `run-${picked.dataset.tab}`);
  });

/* ---------- Entrances ---------- */
// Each block rises into place as it comes in (home.css `.reveal`), over 0.9 s, which suits a reader moving at reading
// pace. A flick crosses more than a phone's screen in that time, and the observer that starts it waits on the main
// thread, frames late while scenes are being built: blocks came in blank and crossed the screen half faded. Scrolling
// the whole page in Chrome at phone size at 1,400 px/s, as a finger does, up to half the screen's rows were blank at
// places the same scroll a second time showed full. So while the page scrolls faster than reading, a block within a
// screen of the view is put in place at once, before it gets there: those already that close when the scroll turns
// fast as well, for they come in no later than the rest.
const FAST = 900;
const marks: [number, number][] = [];
/** How fast the page has scrolled over the last 150 ms, in pixels a second: nothing once it has stopped. */
const pace = () => {
  const now = performance.now();
  const recent = marks.filter(([t]) => now - t < 150);
  if (recent.length < 2) return 0;
  const [t0, y0] = recent[0]!;
  const [t1, y1] = recent.at(-1)!;
  return t1 > t0 ? (Math.abs(y1 - y0) * 1000) / (t1 - t0) : 0;
};
/** Blocks not yet shown within a screen of the view. */
const nearby = new Set<Element>();
addEventListener(
  "scroll",
  () => {
    marks.push([performance.now(), scrollY]);
    if (marks.length > 24) marks.shift();
    if (nearby.size && pace() > FAST) for (const el of [...nearby]) show(el, true);
  },
  { passive: true },
);
const show = (el: Element, now: boolean) => {
  shown.unobserve(el);
  ahead.unobserve(el);
  nearby.delete(el);
  if (now) el.classList.add("swift");
  el.classList.add("seen");
};
const shown = new IntersectionObserver(
  (entries) => {
    for (const e of entries) if (e.isIntersecting) show(e.target, pace() > FAST);
  },
  { rootMargin: "0px 0px -6% 0px", threshold: 0.02 },
);
const ahead = new IntersectionObserver(
  (entries) => {
    const fast = pace() > FAST;
    for (const e of entries)
      if (!e.isIntersecting) nearby.delete(e.target);
      else if (fast) show(e.target, true);
      else nearby.add(e.target);
  },
  { rootMargin: "100% 0px" },
);
function entrance(el: Element) {
  shown.observe(el);
  ahead.observe(el);
}
for (const el of document.querySelectorAll(".reveal, .fig")) entrance(el);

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

/* ---------- The reader's place when the width changes ---------- */
// Turning a phone or resizing a window reflows everything above the reader, the page about 15% shorter or longer, and
// browsers keep the scroll offset in pixels: Chrome, WebKit and Firefox all left the reader two to nine screens from
// the figure they had been looking at. The block in the middle of the screen is noted as the reader scrolls, and when
// the width changes the page scrolls to put the same point of it back in the middle. Where the browser has already
// kept the place, that scroll is nothing. The page goes on changing after the resize event: figures redraw their
// charts for the new width a frame or two later (`onWidth`), and in Firefox and WebKit a frame then can take a third of
// a second, and a figure can settle its height a fifth of a second after that. So the place is held for at least
// 0.6 s, until the page has kept its height and the point its place for 3 frames (2 s at most), and not a moment after the reader touches, clicks, scrolls a wheel or presses a key, or after anything else
// takes the page elsewhere: a script, the find bar, a dragged scroll bar. `seen` is the scroll offset as this code
// last saw it; a page much further from it than a turn moves the scroll was moved by something else.
let wide = page.clientWidth;
let place: { el: Element; at: number } | null = null;
let noting = 0;
let seen = scrollY;
let turning: { first: number; last: number; tall: number; still: number } | null = null;
const note = () => {
  noting = 0;
  // Taken at the old width, the note is what the resize below needs; while the place is held, it stands.
  if (turning || page.clientWidth !== wide) return;
  const mid = innerHeight / 2;
  const el = document.elementFromPoint(page.clientWidth / 2, mid)?.closest(BLOCK);
  // At the very top the reader stays at the top; over the header, the dock or a dialog, the last note stands.
  seen = scrollY;
  if (scrollY < 8) place = null;
  else if (el && main?.contains(el)) {
    const box = el.getBoundingClientRect();
    place = { el, at: (mid - box.top) / Math.max(box.height, 1) };
  }
};
/** How far the noted point is below the middle of the screen. */
const drift = () => {
  if (!place?.el.isConnected) return 0;
  const box = place.el.getBoundingClientRect();
  return box.top + place.at * box.height - innerHeight / 2;
};
const end = () => {
  turning = null;
  noting ||= requestAnimationFrame(note);
};
const keep = () => {
  const t = turning;
  if (!t) return;
  const by = drift();
  // The browser moves the scroll only to make up for the page changing above what it keeps in place, by about as much as
  // the page changed (Firefox, 1,140 px as the charts above a figure redrew). A jump half a screen beyond that, with the
  // point gone from the screen, was something else.
  const jump = Math.abs(scrollY - seen) - Math.abs(page.scrollHeight - t.tall);
  if (jump > innerHeight / 2 && Math.abs(by) > innerHeight / 2) return end();
  if (Math.abs(by) >= 1) scrollBy({ top: by, behavior: "instant" });
  t.still = Math.abs(by) < 1 && page.scrollHeight === t.tall ? t.still + 1 : 0;
  [t.tall, seen] = [page.scrollHeight, scrollY];
  const now = performance.now();
  if ((t.still >= 3 && now > t.first) || now > t.last) return end();
  requestAnimationFrame(keep);
};
addEventListener("scroll", () => (noting ||= requestAnimationFrame(note)), { passive: true });
addEventListener("resize", () => {
  if (page.clientWidth === wide) return;
  wide = page.clientWidth;
  const by = drift();
  // A script that scrolled after the width changed, before this event came (WebKit sends it a frame late), wins.
  if (Math.abs(scrollY - seen) > innerHeight && Math.abs(by) > innerHeight / 2) return end();
  if (Math.abs(by) >= 1) scrollBy({ top: by, behavior: "instant" });
  seen = scrollY;
  if (!turning) requestAnimationFrame(keep);
  const now = performance.now();
  turning = { first: now + 600, last: now + 2000, tall: page.scrollHeight, still: 0 };
});
for (const kind of ["wheel", "touchstart", "pointerdown", "keydown"]) addEventListener(kind, () => void (turning &&= null), { capture: true, passive: true });
note();
