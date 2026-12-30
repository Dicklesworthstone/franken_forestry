/** Small shared pieces for the figures: a frame loop that sleeps off screen, canvases that fit, and controls. */
import type { PerspectiveCamera } from "three";
import { keep } from "../html";
import { grouped } from "../model/money";

// The figures are also imported by tests and by the stills script, where there is no window.
export const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

export const $ = <T extends Element = HTMLElement>(root: ParentNode, selector: string): T => {
  const el = root.querySelector<T>(selector);
  if (!el) throw Error("Missing " + selector);
  return el;
};
export const $$ = <T extends Element = HTMLElement>(root: ParentNode, selector: string): T[] => [
  ...root.querySelectorAll<T>(selector),
];
export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (t: number) => {
  const c = clamp(t, 0, 1);
  return c * c * (3 - 2 * c);
};
/** Minus signs and grouping the way the text around the figures sets them. */
export const fmt = (v: number, digits = 0) => grouped(v, digits).replace("-", "−");

/** A length of time from milliseconds, in the unit that suits it. */
export const spent = (ms: number) =>
  ms < 1 ? `${Math.max(1, Math.round(ms * 1000))} µs` : ms < 1000 ? `${fmt(ms, ms < 10 ? 1 : 0)} ms` : `${(ms / 1000).toFixed(1)} s`;

/** Letters with a hat or a dot, which the web font has no glyph for, as markup that draws the mark. */
export const marks = (s: string) =>
  s.replace(
    /([A-Za-z])([\u0302\u0307])/g,
    (_, letter: string, mark: string) => `<span class="over" data-o="${mark === "\u0302" ? "ˆ" : "˙"}">${letter}</span>`,
  );

/** mulberry32: the figures that draw lots are repeatable from their seed. */
/** Runs a builder written as steps (a generator) to the end, all at once. */
export function finish<T>(steps: Generator<unknown, T>): T {
  for (;;) {
    const r = steps.next();
    if (r.done) return r.value;
  }
}

/** When work that paused for the page last let the browser draw. */
let drawnAt = 0;
/**
 * Gives the page a moment: input gets a turn, then the work goes on at the same priority. `scheduler.yield` alone hands
 * the work back before the browser draws again, so a long build would hold every scene and every entrance on the page
 * still for a tenth of a second at a time. After about a frame and a half of work, it waits for a frame to be drawn.
 */
export const breathe = (): Promise<void> => {
  if (typeof requestAnimationFrame === "function" && typeof document === "object" && document.visibilityState === "visible" && performance.now() - drawnAt > 24)
    return new Promise((res) =>
      requestAnimationFrame(() => {
        drawnAt = performance.now();
        setTimeout(res, 0);
      }),
    );
  const s = (globalThis as { scheduler?: { yield?: () => Promise<void> } }).scheduler;
  return s?.yield ? s.yield() : new Promise((res) => setTimeout(res, 0));
};

/** Gives input a turn and goes straight on, without waiting for a frame: for work done before anything on the page
 *  moves, where waiting for frames only puts off the moment it starts to. */
export const soon = (): Promise<void> => {
  const s = (globalThis as { scheduler?: { yield?: () => Promise<void> } }).scheduler;
  if (s?.yield) return s.yield();
  return new Promise((res) => {
    const c = new MessageChannel();
    c.port1.onmessage = () => res();
    c.port2.postMessage(0);
  });
};

/** Runs a builder written as steps, pausing for the page whenever a stretch of steps has taken more than `budget` ms,
 *  so a big scene never holds the page in one long task. The steps and their results are the same as `finish`. */
export async function pace<T>(steps: Generator<unknown, T>, budget = 16, rest = breathe): Promise<T> {
  let start = performance.now();
  for (;;) {
    const r = steps.next();
    if (r.done) return r.value;
    if (performance.now() - start > budget) {
      await rest();
      start = performance.now();
    }
  }
}

export function rng(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Runs `fn` the first time half of `el`, or half a screen of it, is in view. */
export function seen(el: Element, fn: () => void) {
  const watch = new IntersectionObserver(
    (list) => {
      const e = list.at(-1)!;
      if (!e.isIntersecting || (e.intersectionRatio < 0.5 && e.intersectionRect.height < innerHeight * 0.5)) return;
      watch.disconnect();
      fn();
    },
    // Fine steps at the low end, so an element several screens tall still reports as it scrolls in.
    { threshold: [0, 0.02, 0.05, 0.1, 0.15, 0.2, 0.25, 0.5, 0.75, 1] },
  );
  watch.observe(el);
}

export interface Loop {
  running: boolean;
  /** Draws one frame soon, whether or not the loop is running. */
  poke(): void;
}

/** Calls draw on every frame while `root` is on screen and the page is visible. */
export function loop(root: Element, draw: (dt: number, now: number) => void, running = !reduced): Loop {
  let raf = 0;
  let last = 0;
  let shown = false;
  let once = false;
  let placed = false;
  const tick = (now: number) => {
    raf = 0;
    once = false;
    const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
    last = now;
    draw(dt, now);
    if (running) wake();
  };
  const wake = () => {
    // A figure started again on a fresh copy (client/home.ts) leaves this one out of the page, and its loop lets go.
    if (root.isConnected) placed = true;
    else if (placed) return void (document.removeEventListener("visibilitychange", wake), watch.disconnect());
    if (raf || document.hidden || !shown || !(running || once)) return;
    if (!last || performance.now() - last > 100) last = performance.now() - 16;
    raf = requestAnimationFrame(tick);
  };
  const watch = new IntersectionObserver(
    ([entry]) => {
      shown = entry!.isIntersecting;
      if (!shown && raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
      wake();
    },
    { rootMargin: "60px" },
  );
  watch.observe(root);
  document.addEventListener("visibilitychange", wake);
  return {
    get running() {
      return running;
    },
    set running(v) {
      running = v;
      wake();
    },
    poke() {
      once = true;
      wake();
    },
  };
}

/** Whether the page is building a figure (client/home.ts counts them). */
const busy = () => Number(document.documentElement.dataset.building ?? 0) > 0;

/**
 * Says when a scene should draw fewer pixels: never fewer parts. It looks at stretches of `window` frames and lowers the
 * share by `step` when the middle frame of a stretch took longer than `slow` seconds. A stretch that overlaps a figure
 * being built, or the first frames, which compile shaders, counts for nothing, and the middle frame ignores the odd frame
 * held up by other work. Each step is tried: when the next stretch is not fast enough, and its frames are not a tenth
 * faster on average, it is the processor that cannot keep up, and fewer pixels would only blur the picture, so the share
 * goes back to where it was and stays. (On average, since a frame takes a whole number of screen refreshes: a step can
 * make some slow frames fast without moving the middle one. Frames come capped at 50 ms, so a stall weighs little.)
 * Calls `slower` with the new share, or with the same share once the floor is reached or a step was taken back.
 */
export function pixels(slower: (share: number) => void, { window = 45, slow = 0.026, step = 0.78, floor = 0.5 } = {}) {
  let share = 1;
  let skip = 20;
  let spoiled = false;
  // The average frame before the last step, and the share it was taken from, until a stretch says whether it helped.
  let before = 0;
  let was = 1;
  let held = false;
  const took: number[] = [];
  return (dt: number) => {
    if (skip > 0) return void skip--;
    if (busy()) spoiled = true;
    took.push(dt);
    if (took.length < window) return;
    const mean = took.reduce((a, b) => a + b, 0) / took.length;
    took.sort((a, b) => a - b);
    const middle = took[took.length >> 1]!;
    took.length = 0;
    if (spoiled) return void (spoiled = false);
    if (before && middle > slow && mean > 0.9 * before) {
      before = 0;
      held = true;
      share = was;
      return void slower(share);
    }
    before = 0;
    if (middle <= slow) return;
    if (held || share === floor) return void slower(share);
    before = mean;
    was = share;
    share = Math.max(floor, share * step);
    slower(share);
  };
}

/** A machine scene's picture until it is live: the scene's own first frame, which stills.ts photographs wide, in the
 *  lighter forest a screen under 1000 px gets, and tall for a phone up to 500 px. */
export const rigStill = (name: string) =>
  `<picture>${[
    ["(max-width: 500px)", "-tall"],
    ["(max-width: 999px)", "-mid"],
  ]
    .map(([media, size]) => `<source media="${media}" type="image/avif" srcset="/media/${name}${size}.avif"><source media="${media}" srcset="/media/${name}${size}.webp">`)
    .join("")}<source type="image/avif" srcset="/media/${name}.avif"><img class="rig-still" src="/media/${name}.webp" alt="" width="1600" height="800" loading="lazy" decoding="async"></picture>`;

/** Starts a scene's camera where its still was taken, so the canvas fades in over the same picture, and eases it back to
 *  its own place once the fade is over. Between the sizes the stills are taken at, a narrow screen's camera stands
 *  farther back than the still's. The still was taken with the camera a box of its own shape gets, and fills this box
 *  (object-fit: cover) by height when this box is narrower: the same camera then shows it. When this box is wider, it
 *  fills it by width, cropping top and bottom: the same camera then shows it with a view that much shorter. `reach` is
 *  where the camera stands for a box of a given shape. `k` multiplies this box's distance and `z` the height of its
 *  view (narrow). With motion turned off, or no still showing, both stay 1. `fade` is how long the canvas takes to fade
 *  in, in seconds. */
export function settle(view: Element, aspect: number, reach: (aspect: number) => number, fade = 0.8) {
  const still = view.querySelector<HTMLImageElement>("picture img");
  const shot = !reduced && still?.complete && still.naturalWidth ? still.naturalWidth / still.naturalHeight : 0;
  let k = shot ? reach(shot) / reach(aspect) : 1;
  let z = shot ? Math.min(1, shot / aspect) : 1;
  const from = performance.now();
  return {
    get k() {
      return k;
    },
    get z() {
      return z;
    },
    /** Waits out the canvas's fade, then eases at the rate a change of view does. */
    step(dt: number) {
      if ((k === 1 && z === 1) || performance.now() - from < fade * 1000) return;
      const t = 1 - Math.exp(-dt * 3.4);
      [k, z] = [mix(k, 1, t), mix(z, 1, t)];
      if (Math.abs(k - 1) < 5e-4 && Math.abs(z - 1) < 5e-4) k = z = 1;
    },
    drop() {
      k = z = 1;
    },
  };
}

/** A camera's field of view, in degrees, with its height multiplied by `z`. */
export const narrow = (fov: number, z: number) => (z === 1 ? fov : (360 / Math.PI) * Math.atan(Math.tan((fov * Math.PI) / 360) * z));

/** Sets a camera's lens for a box `w` by `h`: `fov` degrees high, its picture moved by `x` of the box's width and `y` of
 *  its height. `k` and `z` come from `settle` with a box's shape as its reach. While they are not 1, the lens shows what
 *  a still taken by the same lens in a box of another shape shows here: in a box narrower than the still's the picture
 *  is moved by a share of the still's width, and in a wider one it is cropped top and bottom about the still's middle. */
export function lens(camera: PerspectiveCamera, w: number, h: number, fov: number, x = 0, y = 0, k = 1, z = 1) {
  camera.aspect = w / h;
  if (x || y) camera.setViewOffset(w, h, w * x * Math.max(1, k), (h * y) / z, w, h);
  else camera.clearViewOffset();
  camera.fov = narrow(fov, z);
  camera.updateProjectionMatrix();
}

/** Keeps a canvas at its displayed size. Calls back with CSS pixels after every change. */
export function fit(
  canvas: HTMLCanvasElement,
  onSize: (w: number, h: number, ratio: number) => void,
  maxRatio = 2,
  // When a WebGL renderer sizes the canvas in `onSize`, sizing it here first made each new buffer twice: where the
  // ratio is not a whole number this rounds and the renderer floors, so the two never agree.
  own = false,
) {
  let last = "";
  const apply = () => {
    const { clientWidth: w, clientHeight: h } = canvas;
    // A window can report itself a pixel square for a moment (Chrome did, while a screenshot resized it). A renderer
    // at less than full resolution floors that to a drawing buffer of no pixels, every drawing into it then fails, and
    // the hero takes the odd shape for a new one and drops the still's lens. The figure keeps the size it had.
    if (w < 2 || h < 2) return;
    const ratio = Math.min(maxRatio, devicePixelRatio || 1);
    const pw = Math.round(w * ratio);
    const ph = Math.round(h * ratio);
    if (!own && (canvas.width !== pw || canvas.height !== ph)) {
      canvas.width = pw;
      canvas.height = ph;
    }
    // An observer reports the size its canvas already has when it starts to watch. Drawing a whole figure again for it
    // took up to 127 ms at phone size with the processor slowed four times, for a picture the same as the one on show.
    const size = [w, h, ratio].join();
    if (size === last) return;
    last = size;
    onSize(w, h, ratio);
  };
  new ResizeObserver(apply).observe(canvas);
  apply();
}

/** Calls back with the width of an element, so that drawn text keeps its size on a phone. */
export function onWidth(el: Element, draw: (w: number) => void) {
  let last = 0;
  const apply = () => {
    const w = Math.max(280, Math.round(el.clientWidth));
    if (w === last) return;
    last = w;
    draw(w);
  };
  // Redrawing an SVG can change this same element's height. Wait until the
  // observer has finished delivering the current set of measurements.
  new ResizeObserver(() => requestAnimationFrame(apply)).observe(el);
  apply();
}

/**
 * The shapes of `texts`: each with every digit a 4, the widest digit in the page's type (in its monospace they are all
 * as wide), so a shape is at least as wide as any text it stands for. Thousands of answers come to a few dozen shapes,
 * which the build stores in the page for `room`.
 */
export const shapes = (texts: string[]) => [...new Set(texts.map((t) => t.replace(/\d/g, "4")))];
/** The texts the build stored on `el` for `room`. */
export const stored = (el: HTMLElement, name = "room") => JSON.parse(el.dataset[name] ?? "[]") as string[];

/**
 * Keeps the room the tallest of `texts` would take in `el`, so that new text in it does not move what lies under it.
 * At every new width, and again when the page's fonts come if they have not, it lays them out together on hidden, silent copies
 * of `el` beside it, as the page shows text (`keep` in html.ts), and hands the tallest to `hold`: by default `el`'s
 * own least height. One layout measures them all, so a long list should come as its shapes. `texts` can be a function,
 * asked again each time, for texts that depend on how the page's type sets them.
 */
export function room(el: HTMLElement, texts: string[] | (() => string[]), hold: (px: number) => void = (px) => {
  el.style.minHeight = `${px}px`;
}) {
  let last = -1;
  const measure = () => {
    const { width } = el.getBoundingClientRect();
    if (!width || Math.abs(width - last) < 0.5) return;
    last = width;
    const copies = (typeof texts === "function" ? texts() : texts).map((t) => {
      const copy = el.cloneNode(false) as HTMLElement;
      for (const name of ["id", "aria-live", "data-room"]) copy.removeAttribute(name);
      copy.setAttribute("aria-hidden", "true");
      copy.style.cssText = `position:absolute;visibility:hidden;pointer-events:none;min-height:0;width:${width}px`;
      copy.innerHTML = keep(t);
      return copy;
    });
    el.after(...copies);
    const most = Math.max(0, ...copies.map((c) => c.getBoundingClientRect().height));
    for (const c of copies) c.remove();
    hold(Math.ceil(most));
  };
  new ResizeObserver(() => requestAnimationFrame(measure)).observe(el);
  measure();
  if (document.fonts && document.fonts.status !== "loaded")
    void document.fonts.ready.then(() => {
      last = -1;
      measure();
    });
}

/**
 * Keeps `el` at the tallest it has been since its width last changed, while `when` holds: a part that comes and goes
 * with a control then does not move or resize what stands beside or under it each time.
 */
export function grown(el: HTMLElement, when: () => boolean = () => true) {
  let width = -1;
  let most = 0;
  const hold = (h: number) => {
    most = h;
    el.style.minHeight = `${h}px`;
  };
  new ResizeObserver(() => {
    const { width: w, height: h } = el.getBoundingClientRect();
    if (when() && Math.abs(w - width) < 0.5) {
      // Kept at once at the height it has, to the fraction: nothing the observer could see changes.
      if (h > most + 0.5) hold(h);
      return;
    }
    // A new width, or none to keep: let go a frame later, outside the observer's turn, so that the observer is not
    // left with a change it cannot deliver, and keep the height it then takes.
    width = w;
    requestAnimationFrame(() => {
      el.style.minHeight = "";
      most = 0;
      if (when()) hold(el.getBoundingClientRect().height);
    });
  }).observe(el);
}

export interface Slider {
  value: number;
  set(v: number): void;
}
/** Binds a range control: keeps its fill and its readout in step with its value. */
export function range(
  root: ParentNode,
  name: string,
  shown: (v: number) => string,
  onInput: (v: number) => void,
): Slider {
  const label = $(root, `[data-range="${name}"]`);
  const input = $<HTMLInputElement>(label, "input");
  const output = $<HTMLOutputElement>(label, "output");
  const paint = () => {
    const lo = Number(input.min);
    const hi = Number(input.max);
    const v = Number(input.value);
    input.style.setProperty("--p", `${((v - lo) / (hi - lo)) * 100}%`);
    const text = shown(slider.value);
    // A slider the years move is painted every frame; the same words written again would lay the page out again.
    if (output.textContent !== text) output.textContent = text;
    if (input.getAttribute("aria-valuetext") !== text) input.setAttribute("aria-valuetext", text);
  };
  const slider: Slider = {
    value: Number(input.value),
    /** The readout keeps exact values that the slider's own steps cannot hold. */
    set(v) {
      slider.value = v;
      input.value = String(v);
      paint();
    },
  };
  input.addEventListener("input", () => {
    slider.value = Number(input.value);
    paint();
    onInput(slider.value);
  });
  paint();
  return slider;
}

export function seg(root: ParentNode, name: string, onPick: (v: string) => void) {
  const group = $(root, `[data-seg="${name}"]`);
  const buttons = $$<HTMLButtonElement>(group, "button");
  const state = {
    value: buttons.find((b) => b.getAttribute("aria-pressed") === "true")?.dataset.v ?? "",
    set(v: string) {
      state.value = v;
      for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.v === v));
    },
  };
  group.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("button");
    if (!button) return;
    state.set(button.dataset.v!);
    onPick(state.value);
  });
  return state;
}

export function toggle(root: ParentNode, name: string, onChange: (on: boolean) => void) {
  const button = $(root, `[data-toggle="${name}"]`);
  const state = { on: button.getAttribute("aria-pressed") === "true" };
  button.addEventListener("click", () => {
    state.on = !state.on;
    button.setAttribute("aria-pressed", String(state.on));
    onChange(state.on);
  });
  return state;
}

export const line = (pts: [number, number][]) =>
  pts.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(2)} ${y.toFixed(2)}`).join("");

/** Exact fractions, for the figures whose answers are exact. */
export class Q {
  readonly n: bigint;
  readonly d: bigint;
  constructor(n: bigint | number, d: bigint | number = 1n) {
    let a = BigInt(n);
    let b = BigInt(d);
    if (b === 0n) throw Error("Division by zero");
    if (b < 0n) [a, b] = [-a, -b];
    let x = a < 0n ? -a : a;
    let y = b;
    while (y) [x, y] = [y, x % y];
    const g = x || 1n;
    this.n = a / g;
    this.d = b / g;
  }
  add = (o: Q) => new Q(this.n * o.d + o.n * this.d, this.d * o.d);
  sub = (o: Q) => new Q(this.n * o.d - o.n * this.d, this.d * o.d);
  mul = (o: Q) => new Q(this.n * o.n, this.d * o.d);
  div = (o: Q) => new Q(this.n * o.d, this.d * o.n);
  cmp = (o: Q) => {
    const v = this.n * o.d - o.n * this.d;
    return v < 0n ? -1 : v > 0n ? 1 : 0;
  };
  get value() {
    return Number(this.n) / Number(this.d);
  }
  toString() {
    const s = this.d === 1n ? `${this.n}` : `${this.n}/${this.d}`;
    return s.replace("-", "−");
  }
}
export const q = (n: number | bigint, d: number | bigint = 1) => new Q(n, d);
