/**
 * One illustration per plan entry. Pure strings: runs in Bun at build time, no DOM.
 * Every drawing states something its section says; numbers and names come from that section.
 */
export const ART_BOX = { w: 640, h: 480 };

const INK = "#060907";
const TEXT = "#eff3e8";
const SOFT = "#ced7c4";
const MUTED = "#a0ad98";
const FAINT = "#5b6a58";
const LIFE = "#c3e069";
const WOOD = "#e4b45c";
const BARK = "#ee9f5f";
const LEAF = "#6fd6a0";
const SKY = "#6cc8f7";
const VIOLET = "#b7a2fb";
const CORAL = "#fb7185";

// A bare var() that is not defined cancels the whole list, so each carries its own fallback.
const SANS = "Inter, var(--sans, sans-serif), sans-serif";
const MONO = "Mono, var(--mono, monospace), ui-monospace, monospace";

/* ---------- Numbers and paths ---------- */
type P = [number, number];
const TAU = Math.PI * 2;
/** Tenths of a unit in the full drawing, whole units in a thumbnail. */
let unit = 10;
const r1 = (v: number) => Math.round(v * unit) / unit;
const n = (v: number) => String(r1(v) || 0).replace(/^(-?)0\./, "$1.");
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const ease = (t: number) => t * t * (3 - 2 * t);
const range = (count: number) => Array.from({ length: count }, (_, i) => i);
const polar = (x: number, y: number, r: number, a: number): P => [x + r * Math.cos(a), y + r * Math.sin(a)];
const rad = (deg: number) => (deg * Math.PI) / 180;

/** Straight segments, written as short relative steps. */
function poly(ps: P[], close = false) {
  let [x, y] = [r1(ps[0]![0]), r1(ps[0]![1])];
  let s = `M${n(x)} ${n(y)}l`;
  for (const [px, py] of ps.slice(1)) {
    s += `${n(px - x)} ${n(py - y)} `;
    x = r1(px);
    y = r1(py);
  }
  return s.trimEnd() + (close ? "z" : "");
}
/** A Catmull-Rom curve through every point. The S command's mirrored handle is exactly the next tangent. */
function curve(ps: P[], close = false) {
  const m = ps.length;
  const at = (i: number) => ps[close ? (i + m) % m : clamp(i, 0, m - 1)]!;
  const h = (i: number): P => [(at(i + 1)[0] - at(i - 1)[0]) / 6, (at(i + 1)[1] - at(i - 1)[1]) / 6];
  const p = at(0);
  let s = `M${n(p[0])} ${n(p[1])}`;
  for (let i = 1; i < m + (close ? 1 : 0); i++) {
    const [q, t] = [at(i), h(i)];
    if (i === 1) s += `C${n(p[0] + h(0)[0])} ${n(p[1] + h(0)[1])} `;
    else s += "S";
    s += `${n(q[0] - t[0])} ${n(q[1] - t[1])} ${n(q[0])} ${n(q[1])}`;
  }
  return s + (close ? "z" : "");
}
const line = (x1: number, y1: number, x2: number, y2: number) => `M${n(x1)} ${n(y1)}L${n(x2)} ${n(y2)}`;
const box = (x: number, y: number, w: number, h: number) => `M${n(x)} ${n(y)}h${n(w)}v${n(h)}h${n(-w)}z`;
const disc = (x: number, y: number, r: number, ry = r) => {
  const w = r1(r);
  return `M${n(x - w)} ${n(y)}a${n(w)} ${n(ry)} 0 1 0 ${n(2 * w)} 0a${n(w)} ${n(ry)} 0 1 0 ${n(-2 * w)} 0`;
};
const arc = (x: number, y: number, r: number, a0: number, a1: number) => {
  const [p, q] = [polar(x, y, r, a0), polar(x, y, r, a1)];
  return `M${n(p[0])} ${n(p[1])}A${n(r)} ${n(r)} 0 ${Math.abs(a1 - a0) > Math.PI ? 1 : 0} ${a1 > a0 ? 1 : 0} ${n(q[0])} ${n(q[1])}`;
};
/** A broad leaf from its stalk at (x, y), pointing along `a`. */
const leaf = (x: number, y: number, a: number, len: number) => {
  const [t, p, q] = [polar(x, y, len, a), polar(x, y, len * 0.6, a - 0.55), polar(x, y, len * 0.6, a + 0.55)];
  return `M${n(x)} ${n(y)}Q${n(p[0])} ${n(p[1])} ${n(t[0])} ${n(t[1])}Q${n(q[0])} ${n(q[1])} ${n(x)} ${n(y)}`;
};
/** A growth ring: a circle pulled slightly out of round. */
const ring = (x: number, y: number, r: number, rnd: () => number, wobble = 0.03, points = 8) => {
  const [a, b] = [rnd() * TAU, rnd() * TAU];
  return curve(
    range(points).map((i) => {
      const t = (i / points) * TAU;
      return polar(x, y, r * (1 + wobble * (0.6 * Math.cos(2 * t + a) + 0.4 * Math.cos(3 * t + b))), t);
    }),
    true,
  );
};

/** Contour lines of a height field over a rectangle, chained from marching squares and smoothed. */
function contours(f: (x: number, y: number) => number, levels: number[], x0: number, y0: number, w: number, h: number, nx: number, ny: number, to = (p: P) => p) {
  const [dx, dy] = [w / nx, h / ny];
  const v = range(ny + 1).map((j) => range(nx + 1).map((i) => f(x0 + i * dx, y0 + j * dy)));
  return levels.map((z) => {
    // Every crossing sits on one grid edge, so the edge's name joins neighbouring cells.
    const next = new Map<string, string[]>();
    const spot = new Map<string, P>();
    const edge = (i: number, j: number, across: boolean) => {
      const [a, b] = [v[j]![i]!, across ? v[j]![i + 1]! : v[j + 1]![i]!];
      if (a > z === b > z) return;
      const t = (z - a) / (b - a);
      const id = `${i},${j},${across}`;
      spot.set(id, across ? [x0 + (i + t) * dx, y0 + j * dy] : [x0 + i * dx, y0 + (j + t) * dy]);
      return id;
    };
    for (let j = 0; j < ny; j++)
      for (let i = 0; i < nx; i++) {
        const hit = [edge(i, j, true), edge(i + 1, j, false), edge(i, j + 1, true), edge(i, j, false)].filter((e) => e !== undefined);
        for (let q = 0; q + 1 < hit.length; q += 2) {
          const [a, b] = [hit[q]!, hit[q + 1]!];
          (next.get(a) ?? next.set(a, []).get(a)!).push(b);
          (next.get(b) ?? next.set(b, []).get(b)!).push(a);
        }
      }
    const used = new Set<string>();
    let d = "";
    const walk = (start: string) => {
      const chain = [start];
      used.add(start);
      for (let at: string | undefined = start; at; ) {
        at = next.get(at)?.find((e) => !used.has(e));
        if (at) {
          chain.push(at);
          used.add(at);
        }
      }
      const loop = chain.length > 3 && !!next.get(chain.at(-1)!)?.includes(start);
      const pts = chain.map((e) => to(spot.get(e)!)).filter((_, i, all) => i % 2 === 0 || (!loop && i === all.length - 1));
      if (pts.length > 2) d += curve(pts, loop);
    };
    for (const [e, to] of next) if (to.length === 1 && !used.has(e)) walk(e);
    for (const e of next.keys()) if (!used.has(e)) walk(e);
    return d;
  });
}

/* ---------- Colour ---------- */
const mix = (a: string, b: string, t: number) => {
  const c = (h: string, i: number) => parseInt(h.slice(i, i + 2), 16);
  return `#${[1, 3, 5].map((i) => Math.round(lerp(c(a, i), c(b, i), t)).toString(16).padStart(2, "0")).join("")}`;
};
const hot = (c: string, t = 0.55) => mix(c, "#ffffff", t);
const deep = (c: string, t = 0.16) => mix(INK, c, t);

/* ---------- The drawing kit ---------- */
interface TextStyle {
  size?: number;
  fill?: string;
  anchor?: "start" | "middle" | "end";
  sans?: boolean;
  weight?: number;
  /** Large enough to survive at thumbnail size. */
  keep?: boolean;
  turn?: number;
}
/** `up` is the direction the tree grows, straight up unless given. */
interface Tree {
  x: number;
  y: number;
  h: number;
  up?: number;
}
type Stop = [offset: number, colour: string, opacity: number];

class Kit {
  private body: string[] = [];
  private defs: string[] = [];
  private words: string[] = [];
  private seen = new Map<string, string>();
  readonly rnd: () => number;
  constructor(
    readonly c: string,
    readonly t: boolean,
    private readonly key: string,
    seed: string,
  ) {
    let h = 2166136261;
    for (const ch of seed) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
    this.rnd = () => {
      h = (h + 0x6d2b79f5) | 0;
      let t = Math.imul(h ^ (h >>> 15), 1 | h);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  /** Picks between the full drawing and its thumbnail. */
  pick<T>(full: T, thumb: T) {
    return this.t ? thumb : full;
  }
  jit(v: number) {
    return (this.rnd() * 2 - 1) * v;
  }
  private def(make: (id: string) => string) {
    const probe = make("@");
    let id = this.seen.get(probe);
    if (!id) {
      id = `${this.key}${this.seen.size}`;
      this.seen.set(probe, id);
      this.defs.push(make(id));
    }
    return `url(#${id})`;
  }
  private stops(s: Stop[]) {
    return s.map(([o, c, a]) => `<stop offset="${n2(o)}" stop-color="${c}" stop-opacity="${n2(a)}"/>`).join("");
  }
  lin(x1: number, y1: number, x2: number, y2: number, s: Stop[]) {
    return this.def(
      (id) =>
        `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${n(x1)}" y1="${n(y1)}" x2="${n(x2)}" y2="${n(y2)}">${this.stops(s)}</linearGradient>`,
    );
  }
  radial(x: number, y: number, r: number, s: Stop[]) {
    return this.def(
      (id) =>
        `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="${n(x)}" cy="${n(y)}" r="${n(r)}">${this.stops(s)}</radialGradient>`,
    );
  }
  raw(s: string) {
    this.body.push(s);
  }
  /** A stroked path. */
  s(d: string, colour = this.c, width = 2, a = 1, dash = "") {
    const w = this.t ? Math.max(width * 1.8, 2.4) : width;
    this.raw(
      `<path d="${d}" stroke="${colour}" stroke-width="${n2(w)}"${a < 1 ? ` opacity="${n2(a)}"` : ""}${dash ? ` stroke-dasharray="${this.t ? dash.replace(/[\d.]+/g, (v) => n(+v * 1.7)) : dash}"` : ""}/>`,
    );
  }
  /** A stroke whose width is part of the geometry, so a thumbnail does not thicken it. */
  band(d: string, colour: string, width: number, a = 1, butt = false) {
    this.raw(
      `<path d="${d}" stroke="${colour}" stroke-width="${n2(width)}"${a < 1 ? ` opacity="${n2(a)}"` : ""}${butt ? ' stroke-linecap="butt"' : ""}/>`,
    );
  }
  /** A filled path. */
  f(d: string, colour = this.c, a = 1) {
    this.raw(`<path d="${d}" fill="${colour}"${a < 1 ? ` opacity="${n2(a)}"` : ""}/>`);
  }
  /** A filled path with an edge, used for anything that must hide what is behind it. */
  b(d: string, fill: string, edge = this.c, width = 1.6, a = 1) {
    const w = this.t ? Math.max(width * 1.8, 2.2) : width;
    this.raw(`<path d="${d}" fill="${fill}" stroke="${edge}" stroke-width="${n2(w)}"${a < 1 ? ` opacity="${n2(a)}"` : ""}/>`);
  }
  /** Many dots in one path: a zero-length segment with a round cap is a circle. */
  dots(ps: P[], r: number, colour = this.c, a = 1) {
    if (!ps.length) return;
    let s = "";
    for (const [x, y] of ps) s += `M${n(x)} ${n(y)}h0`;
    this.raw(
      `<path d="${s}" stroke="${colour}" stroke-width="${n2(r * 2)}"${a < 1 ? ` opacity="${n2(a)}"` : ""}/>`,
    );
  }
  halo(x: number, y: number, r: number, colour = this.c, a = 0.4, ry = r) {
    const fill = this.def(
      (id) =>
        `<radialGradient id="${id}">${this.stops([
          [0, colour, 1],
          [0.35, colour, 0.42],
          [0.7, colour, 0.1],
          [1, colour, 0],
        ])}</radialGradient>`,
    );
    this.raw(`<ellipse cx="${n(x)}" cy="${n(y)}" rx="${n(r)}" ry="${n(ry)}" fill="${fill}" opacity="${n2(a)}"/>`);
  }
  private inside(draw: () => void) {
    const before = this.body;
    this.body = [];
    draw();
    const inner = this.body.join("");
    this.body = before;
    return inner;
  }
  group(attrs: string, draw: () => void) {
    this.raw(`<g ${attrs}>${this.inside(draw)}</g>`);
  }
  /** The focal element. The full drawing blooms; a thumbnail relies on halos and stays cheap to paint. */
  glow(draw: () => void, size = 7) {
    if (this.t) return draw();
    const f = this.def(
      (id) =>
        `<filter id="${id}" filterUnits="userSpaceOnUse" x="0" y="0" width="640" height="480" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="${n(size)}" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>`,
    );
    this.group(`filter="${f}"`, draw);
  }
  /** Background work that dissolves toward the edges, the left one most of all. */
  fade(draw: () => void, x = 390, y = 240, rx = 330, ry = 270) {
    const g = this.def(
      (id) =>
        `<radialGradient id="${id}"><stop offset=".35" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>`,
    );
    const m = this.def(
      (id) =>
        `<mask id="${id}" maskUnits="userSpaceOnUse" x="0" y="0" width="640" height="480"><ellipse cx="${n(x)}" cy="${n(y)}" rx="${n(rx)}" ry="${n(ry)}" fill="${g}"/></mask>`,
    );
    this.group(`mask="${m}"`, draw);
  }
  clip(d: string, draw: () => void) {
    const c = this.def((id) => `<clipPath id="${id}"><path d="${d}"/></clipPath>`);
    this.group(`clip-path="${c}"`, draw);
  }
  grid(step = 32, colour = "#8fa88a", a = 0.13) {
    if (this.t) return;
    this.fade(() => {
      let d = "";
      for (let x = step; x < 640; x += step) d += `M${x} 0v480`;
      for (let y = step; y < 480; y += step) d += `M0 ${y}h640`;
      this.s(d, colour, 1, a);
    });
  }
  ground(y: number, x0 = 60, x1 = 640, colour = this.c, a = 0.7) {
    this.band(`M${n(x0)} ${n(y)}L${n(x1)} ${n(y + 0.1)}`, this.lin(x0, 0, x1, 0, [
      [0, colour, 0],
      [0.3, colour, a],
      [0.8, colour, a],
      [1, colour, 0],
    ]), this.pick(1.6, 3));
  }
  text(x: number, y: number, s: string, o: TextStyle = {}) {
    if (this.t && !o.keep) return;
    const a = `${o.size && o.size !== 13 ? ` font-size="${o.size}"` : ""}${o.fill && o.fill !== SOFT ? ` fill="${o.fill}"` : ""}${
      o.anchor && o.anchor !== "start" ? ` text-anchor="${o.anchor}"` : ""
    }${o.sans ? ` font-family="${SANS}" letter-spacing="-.02em"` : ""}${o.weight ? ` font-weight="${o.weight}"` : ""}${
      o.turn ? ` transform="rotate(${n(o.turn)} ${n(x)} ${n(y)})"` : ""
    }`;
    // "x^T and more" sets the T as a superscript.
    const set = s
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/\^(\w)(.*)$/, `<tspan dy="-9" font-size="${n((o.size ?? 13) * 0.62)}">$1</tspan><tspan dy="9">$2</tspan>`);
    this.words.push(`<text x="${n(x)}" y="${n(y)}"${a}>${set}</text>`);
  }
  svg() {
    const words = this.words.length
      ? `<g font-family="${MONO}" font-size="13" fill="${SOFT}" stroke="${INK}" stroke-width="4" paint-order="stroke">${this.words.join("")}</g>`
      : "";
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 480" fill="none" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${
      this.defs.length ? `<defs>${this.defs.join("")}</defs>` : ""
    }${this.body.join("")}${words}</svg>`;
  }

  /* ---------- Shared subjects ---------- */
  /** A southern pine: a long clear bole under a tiered crown. Drawn in the order given, each hiding what is behind it. */
  pines(trees: Tree[], c = this.c, o: { a?: number; tiers?: number; lit?: number } = {}) {
    const body = mix(INK, c, 0.3);
    const edge = mix(c, "#ffffff", o.lit ?? 0);
    const draw = (list: Tree[], size: number) => {
      let bole = "";
      let crown = "";
      let sprays = "";
      for (const { x, y, h, up = -Math.PI / 2 } of list) {
        const [ux, uy] = [Math.cos(up), Math.sin(up)];
        const at = (side: number, along: number): P => [x + ux * along - uy * side, y + uy * along + ux * side];
        const w = Math.max(0.7, h * 0.016);
        bole += poly([at(-w, 0), at(-w * 0.5, h * 0.6), at(w * 0.5, h * 0.6), at(w, 0)], true);
        const tiers = size < 30 ? 2 : size < 80 ? 4 : (o.tiers ?? this.pick(6, 5));
        const half = (s: 1 | -1) => {
          const out: P[] = [];
          for (let i = 1; i <= tiers; i++) {
            const t = i / tiers;
            const along = h * (0.97 - 0.55 * t);
            const reach = s * h * 0.17 * t ** 0.75 * (0.86 + this.rnd() * 0.28);
            out.push(at(reach, along - h * 0.022));
            if (i < tiers) out.push(at(reach * 0.46, along + h * 0.018));
            // Needles catch the light along the upper side of each tier.
            if (size >= 80) sprays += line(...at(reach * 0.14, along + h * 0.05), ...at(reach * 0.66, along + h * 0.006));
          }
          return out;
        };
        const right = half(1);
        crown += poly([at(0, h), ...right, at(0, h * 0.44), ...half(-1).reverse()], true);
      }
      this.f(bole, mix(BARK, INK, 0.3));
      this.b(crown, body, edge, clamp(size * 0.011, 0.8, 2.2));
      if (sprays) this.s(sprays, edge, clamp(size * 0.009, 0.8, 2), 0.55);
    };
    const all = () => {
      // Neighbours of a similar size share one path.
      for (let i = 0; i < trees.length; ) {
        let e = i + 1;
        while (e < trees.length && e - i < 6 && Math.abs(trees[e]!.h - trees[i]!.h) < trees[i]!.h * 0.22) e++;
        draw(trees.slice(i, e), trees[i]!.h);
        i = e;
      }
    };
    if (o.a !== undefined && o.a < 1) this.group(`opacity="${n2(o.a)}"`, all);
    else all();
  }
  /** A spruce or fir as a stepped silhouette. */
  fir(x: number, y: number, h: number, w = h * 0.4, tiers = 6) {
    const right: P[] = [];
    for (let i = 0; i < tiers; i++) {
      const a = (i + 1) / tiers;
      const yy = y - h * 0.94 + h * 0.84 * a;
      const half = (w / 2) * a ** 0.85;
      right.push([half, yy], [half * 0.52, yy - h * 0.035]);
    }
    right.pop();
    return poly([[x, y - h], ...right.map(([dx, yy]): P => [x + dx, yy]), ...right.reverse().map(([dx, yy]): P => [x - dx, yy])], true);
  }
  /** A cut log seen end on: bark, sapwood and rings. */
  logEnd(x: number, y: number, r: number, c = WOOD, rings = 5, lit = 0.9) {
    this.b(disc(x, y, r), deep(c, 0.2), mix(BARK, INK, 0.25), r * 0.09);
    let d = "";
    for (let i = 1; i <= rings; i++) d += ring(x + r * 0.05, y - r * 0.03, (r * 0.86 * i) / rings, this.rnd, 0.035, 7);
    this.s(d, c, clamp(r * 0.022, 0.7, 1.6), lit * 0.75);
  }
}
const n2 = (v: number) => String(Math.round(v * 100) / 100).replace(/^0\./, ".");

/** Isometric projection about an origin, z up. */
const isometric =
  (ox: number, oy: number, s: number) =>
  (x: number, y: number, z = 0): P => [ox + (x - y) * 0.866 * s, oy + (x + y) * 0.5 * s - z * s];
type Iso = ReturnType<typeof isometric>;
/** The three visible faces of a box: top, left, right. */
const cuboid = (iso: Iso, x: number, y: number, z: number, w: number, d: number, h: number) => {
  const q = (...ps: P[]) => poly(ps, true);
  return {
    top: q(iso(x, y, z + h), iso(x + w, y, z + h), iso(x + w, y + d, z + h), iso(x, y + d, z + h)),
    left: q(iso(x, y + d, z + h), iso(x + w, y + d, z + h), iso(x + w, y + d, z), iso(x, y + d, z)),
    right: q(iso(x + w, y, z + h), iso(x + w, y + d, z + h), iso(x + w, y + d, z), iso(x + w, y, z)),
  };
};

/** A flat sheet lying in space: u and v run 0 to 1 along its two sides. */
const plane =
  (cx: number, cy: number, hw: number, hh: number) =>
  (u: number, v: number, z = 0): P => [cx + (u - v) * hw, cy + (u + v) * hh - z];

type Draw = (k: Kit) => void;
const A: Record<string, Draw> = {};

/* ---------- Overview and Part 0 ---------- */
/** Lines of the plan in each entry after the introduction, in order, with the part each belongs to. */
const LINES: [part: number, lines: number[]][] = [
  [0, [8, 18, 6, 12, 20, 18]],
  [1, [140, 46, 76, 20, 158, 32]],
  [2, [344, 345, 115, 593, 178, 502]],
  [3, [548, 1170, 303, 406, 545, 321, 303, 338, 392, 279, 258, 213, 520, 345]],
  [4, [1146, 744, 417]],
  [5, [450, 338, 326, 747, 112]],
  [6, [98, 285, 65, 38, 50]],
  [7, [315, 115, 783]],
  [8, [75, 43, 131, 179, 247, 69, 80, 200, 343]],
];
/** The accent of Part 0, Parts I to VII and the appendices: the same colours the share cards use. */
const PARTS = [LIFE, SKY, LEAF, VIOLET, BARK, CORAL, "#e6cf6c", "#8fd0c4", WOOD];

/** The plan as a tree cut through: one ring for each section, as wide as it is long. */
A.introduction = (k) => {
  const [x, y, R] = [372, 240, 212];
  const all = LINES.flatMap(([p, list]) => list.map((v) => ({ p, w: 1.25 + Math.sqrt(v) * 0.125 })));
  const scale = (R - 13) / all.reduce((s, e) => s + e.w, 0);
  k.halo(x, y, 300, WOOD, 0.16);
  let r = R;
  const outer: { p: number; r: number }[] = [];
  for (const e of [...all].reverse()) {
    outer.push({ p: e.p, r });
    r -= e.w * scale;
  }
  const at = (i: number) => ring(x, y, outer[i]!.r, () => 0.3 + 0.05 * Math.sin(i), 0.03 + 0.008 * Math.sin(i * 2.1), 6);
  for (const p of [8, 7, 6, 5, 4, 3, 2, 1, 0]) {
    const mine = range(outer.length).filter((i) => outer[i]!.p === p);
    k.b(at(mine[0]!), deep(PARTS[p]!, 0.17), PARTS[p]!, 2.1);
    k.s(mine.filter((i, j) => j && (!k.t || i % 3 === 0)).map(at).join(""), PARTS[p]!, 0.9, 0.6);
  }
  k.band(ring(x, y, R + 5, () => 0.3, 0.032, 9), mix(BARK, INK, 0.45), 9);
  k.s(ring(x, y, R + 10, () => 0.32, 0.034, 11), BARK, 1.6, 0.8);
  // The radial check every drying log opens.
  const check = [rad(206), rad(209)] as const;
  k.f(poly([polar(x, y, 20, check[0]), polar(x, y, R + 13, check[0] - 0.012), polar(x, y, R + 13, check[1] + 0.03), polar(x, y, 20, check[1])], true), INK, 0.92);
  k.glow(() => {
    k.dots([[x, y]], 7, hot(LIFE));
    k.s(disc(x, y, 12), LIFE, 1.8);
  });
  const names = ["0", "I", "II", "III", "IV", "V", "VI", "VII", "A"];
  for (const [p, name] of names.entries()) {
    const mine = outer.filter((e) => e.p === p);
    const top = mine[0]!.r;
    const below = outer.find((e) => e.p === p - 1)?.r ?? 12;
    const q = polar(x, y, (top + below) / 2, lerp(0.9, -0.75, p / 8));
    k.text(q[0], q[1] + 4, name, { size: 12, anchor: "middle", fill: hot(PARTS[p]!, 0.5), weight: 700 });
  }
  k.text(620, 462, "one ring for each section", { anchor: "end", fill: MUTED, size: 12 });
};

/** A plan sheet with a stand that so far exists only as a drawing. */
A["0.1"] = (k) => {
  const at = isometric(392, 196, 23);
  const sheet = (z: number, fill: string, edge: string, a: number) => k.b(poly([at(0, 0, z), at(9.4, 0, z), at(9.4, 11.6, z), at(0, 11.6, z)], true), fill, edge, 1.4, a);
  k.halo(360, 330, 290, k.c, 0.16, 170);
  sheet(-1.5, deep(k.c, 0.05), mix(k.c, INK, 0.7), 1);
  sheet(-0.75, deep(k.c, 0.07), mix(k.c, INK, 0.55), 1);
  sheet(0, deep(k.c, 0.12), k.c, 1);
  let d = "";
  let grid = "";
  for (let i = 1; i < 12; i++) grid += line(...at(0, i * 0.97), ...at(9.4, i * 0.97));
  for (let i = 1; i < 10; i++) grid += line(...at(i * 0.94, 0), ...at(i * 0.94, 11.6));
  if (!k.t) k.s(grid, k.c, 0.8, 0.16);
  for (let i = 0; i < k.pick(9, 5); i++) {
    const y = k.pick(1, 2) + i * k.pick(1.12, 1.9);
    d += line(...at(0.9, y), ...at(3.2 + k.rnd() * 5, y));
  }
  k.s(d, k.c, 2, 0.5);
  k.glow(() => {
    const spots: [number, number, number][] = [[6.9, 2.2, 6.2], [2.4, 3.4, 5], [7.6, 6, 5.6], [4.4, 5.4, 7.2], [2, 8.6, 5.4], [5.6, 9.4, 4.6]];
    for (const [sx, sy, h] of spots) {
      const [px, py] = at(sx, sy);
      const base = disc(px, py, 15, 7.5);
      k.s(base, k.c, 1.2, 0.5);
      const tree = k.fir(px, py, h * 23, h * 9.4, k.pick(6, 4));
      k.f(tree, deep(k.c, 0.2), 0.62);
      k.s(`${tree}${line(px, py, px, py - h * 23)}`, hot(k.c, 0.3), 1.6, 1, "5 5");
    }
  }, 4);
  k.text(618, 40, "design plan, 1.0-draft", { anchor: "end" });
  k.text(618, 59, "a drawing, not yet a stand", { anchor: "end", fill: MUTED });
};

/** One statement, split by the label it must carry. */
A["0.2"] = (k) => {
  const [a, b, c]: [P, P, P] = [[322, 110], [226, 330], [418, 330]];
  const rays: [string, string][] = [["FACT", SKY], ["DESIGN", LIFE], ["HYPOTHESIS", VIOLET], ["TARGET", WOOD], ["OPEN", CORAL], ["[U]", SOFT]];
  k.grid(40);
  k.halo(330, 250, 260, k.c, 0.14);
  const inn: P = [270, 240];
  const from: P = [372, 236];
  for (const [i, [name, col]] of rays.entries()) {
    const y = 92 + i * 62;
    const p: P = [540, y];
    const q: P = [from[0] + (i - 2.5) * 2, from[1] + (i - 2.5) * 9];
    const wide = k.pick(9, 15);
    k.f(poly([q, [p[0], p[1] - wide], [p[0], p[1] + wide]], true), k.lin(q[0], 0, 545, 0, [[0, col, 0.75], [1, col, 0.1]]));
    k.s(line(...q, ...p), col, 1.6);
    k.f(poly([inn, [q[0], q[1] - 5], [q[0], q[1] + 5]], true), col, 0.16);
    k.dots([p], k.pick(4, 8), hot(col, 0.4));
    k.text(p[0] + 12, p[1] + 4.5, name, { fill: hot(col, 0.35), size: 12.5, weight: 600 });
  }
  k.glow(() => {
    k.s(`M96 296L${inn[0]} ${inn[1]}`, k.lin(70, 0, 270, 0, [[0, TEXT, 0], [0.5, TEXT, 0.9], [1, "#ffffff", 1]]), 3.4);
  }, 5);
  k.b(poly([a, b, c], true), k.lin(230, 110, 420, 330, [[0, k.c, 0.26], [0.5, k.c, 0.05], [1, k.c, 0.2]]), hot(k.c, 0.25), 2.6);
  const inset = (p: P): P => [lerp(p[0], 322, 0.09), lerp(p[1], 257, 0.09)];
  k.s(poly([inset(a), inset(b), inset(c)], true), k.c, 1, 0.35);
  k.s(line(338, 142, 408, 304), "#ffffff", 1.4, 0.4);
  k.text(126, 262, "a statement", { fill: SOFT, turn: -17 });
};

/** Evidence gathered first, then passes, then audited claims: every dot is counted. */
A["0.3"] = (k) => {
  const [x, y] = [212, 240];
  const spots = range(k.pick(322, 200)).map((i): P => polar(x, y, k.pick(6.6, 8.4) * Math.sqrt(i + 0.5), i * 2.39996));
  k.halo(x, y, 190, SKY, 0.16);
  const col = 8;
  const claim = (i: number): P => [452 + (i % col) * 16.5, 134 + Math.floor(i / col) * 16.5];
  let flow = "";
  for (let i = 0; i < k.pick(30, 12); i++) {
    const a = lerp(-1.25, 1.25, i / k.pick(29, 11));
    const p = polar(x, y, 122, a);
    const q: P = [444, lerp(134, 332, i / k.pick(29, 11))];
    flow += `M${n(p[0])} ${n(p[1])}C${n(p[0] + 60)} ${n(lerp(p[1], 240, 0.72))} ${n(q[0] - 70)} ${n(lerp(q[1], 240, 0.6))} ${n(q[0])} ${n(q[1])}`;
  }
  k.s(flow, k.lin(300, 0, 444, 0, [[0, SKY, 0.15], [0.5, k.c, 0.75], [1, WOOD, 0.5]]), 1.2);
  // The seven design passes the evidence goes through.
  k.s(range(7).map((i) => `M${356 + i * 9} ${214 - i * 2.5}q5 ${26 + i * 2.5} 0 ${52 + i * 5}`).join(""), k.c, 1.6, 0.8);
  k.dots(spots.filter((_, i) => i % 3 !== 1), k.pick(2.1, 3), SKY, 0.85);
  k.dots(spots.filter((_, i) => i % 3 === 1), k.pick(2.1, 3), hot(SKY, 0.5));
  const status: [number, number, string][] = [[0, 55, LEAF], [55, 101, WOOD], [101, 103, VIOLET], [103, 104, CORAL]];
  k.glow(() => {
    for (const [a, b, c] of status) k.dots(range(b - a).map((i) => claim(a + i)), k.pick(5.4, 6.4), c);
  }, 5);
  k.text(x, 392, "322 evidence rows", { anchor: "middle" });
  k.text(385, 176, "7 passes", { anchor: "middle", fill: MUTED, size: 12 });
  k.text(510, 104, "104 audited claims", { anchor: "middle" });
  k.text(588, 182, "55", { fill: LEAF, weight: 700 });
  k.text(588, 288, "46", { fill: WOOD, weight: 700 });
  k.text(588, 337, "2+1", { fill: CORAL, weight: 700 });
  k.text(510, 366, "verified, partial,", { anchor: "middle", fill: MUTED, size: 12 });
  k.text(510, 383, "hypothesis, rejected", { anchor: "middle", fill: MUTED, size: 12 });
};

/** Seven conditions as seven rings. Light reaches the centre only where every gap lines up. */
A["0.4"] = (k) => {
  const [x, y] = [308, 236];
  const names = ["1 code merged", "2 contract", "3 tests", "4 gate record", "5 in a verb", "6 provenance", "7 fresh agent"];
  k.halo(x, y, 260, k.c, 0.16);
  k.f(poly([[x, y - 9], [640, y - 30], [640, y + 30], [x, y + 9]], true), k.lin(x, 0, 640, 0, [[0, hot(k.c), 0.95], [0.55, k.c, 0.34], [1, k.c, 0]]));
  for (const [i, name] of names.entries()) {
    const r = 200 - i * 24.5;
    const gap = Math.asin((11 + (r / 205) * 13) / r) * 1.12;
    const c = i % 2 ? mix(k.c, LEAF, 0.55) : k.c;
    k.band(arc(x, y, r, gap, TAU - gap), deep(c, 0.27), 15);
    k.s(arc(x, y, r + 7, gap, TAU - gap), c, 1.7);
    if (!k.t) k.s(arc(x, y, r - 7, gap, TAU - gap), c, 0.9, 0.45);
    // The other gaps each ring once had: turned until the way is clear.
    const old = 1.2 + i * 0.6;
    k.band(arc(x, y, r, old, old + gap * 1.3), INK, 17, 0.75, true);
    k.s(`M${x} ${n(y - r)}H512`, c, 1, 0.35, "2 4");
    k.text(519, y - r + 4.5, name, { size: 12, fill: i ? SOFT : hot(k.c, 0.4) });
  }
  k.glow(() => {
    k.dots([[x, y]], 17, hot(k.c, 0.75));
    k.s(disc(x, y, 25), k.c, 2);
  }, 10);
  k.text(628, 466, "all seven, or it is not implemented", { anchor: "end", fill: MUTED, size: 12 });
};

/** Plan and registries as the two sides of a zip. One tooth with no partner stops it. */
A["0.5"] = (k) => {
  const [x, top, mid, end] = [378, 18, 222, 470];
  const open = (y: number) => (y >= mid ? 0 : 112 * ((mid - y) / (mid - top)) ** 1.5);
  const side = (s: 1 | -1, c: string) => {
    const edge = range(13).map((i): P => [x + s * (open(top + (i * (end - top)) / 12) + 9), top + (i * (end - top)) / 12]);
    const far = x + s * 250;
    k.f(`${poly(edge)}L${far} ${end}L${far} ${top}z`, k.lin(x, 0, far, 0, [[0, c, 0.24], [1, c, 0]]));
    let rows = "";
    for (let y = 40; y < 464; y += k.pick(21, 40)) {
      const a = x + s * (open(y) + 42);
      const len = s < 0 ? 40 + k.rnd() * 84 : 118;
      rows += line(a, y, a + s * len, y);
      if (s > 0 && !k.t) rows += `M${n(a + 40)} ${y - 7}v14M${n(a + 84)} ${y - 7}v14`;
    }
    k.s(rows, c, 1.7, 0.36);
    const step = k.pick(16, 26);
    let teeth = "";
    for (let y = s < 0 ? top + 6 : top + 6 + step / 2; y < end - 6; y += step) {
      const o = open(y);
      const slope = (open(y - 4) - open(y + 4)) / 8;
      const gone = s > 0 && Math.abs(y - (top + 6 + step * k.pick(6.5, 3.5))) < 1;
      const a: P = [x + s * (o + 11), y];
      const b: P = [x + s * (o - 7), y + slope * 12];
      if (gone) {
        k.s(disc((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 13), CORAL, 2, 1, "3 4");
        k.halo((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 40, CORAL, 0.5);
        k.s(`M${n(a[0] + 16)} ${n(a[1])}h28`, CORAL, 1.4, 0.8);
        k.text(a[0] + 50, a[1] + 4.5, "528", { fill: CORAL, weight: 700, size: 15 });
      } else teeth += line(...a, ...b);
    }
    k.band(poly(edge), c, k.pick(2.4, 4));
    k.band(teeth, hot(c, 0.2), k.pick(8, 13));
  };
  k.halo(x, mid + 20, 220, k.c, 0.16);
  side(-1, k.c);
  side(1, SKY);
  k.glow(() => {
    k.b(`M${x - 27} ${mid - 26}q27 -16 54 0l-7 50q-20 10 -40 0z`, deep(TEXT, 0.34), TEXT, 2.2);
    k.b(`M${x - 8} ${mid + 6}h16l7 66q-15 14 -30 0z`, deep(TEXT, 0.24), TEXT, 2);
  }, 4);
  k.s(disc(x, mid + 58, 6), TEXT, 1.6);
  k.text(150, 40, "the plan", { fill: hot(k.c, 0.3) });
  k.text(612, 40, "the registries", { fill: hot(SKY, 0.3), anchor: "end" });
  k.text(612, 462, "checked both ways", { fill: MUTED, anchor: "end", size: 12 });
};

/** The decision index as a crown: a branch for each section, a leaf for each recorded decision. */
A["0.6"] = (k) => {
  const count: [string, number, number][] = [
    ["1", 1, 1], ["5", 2, 1], ["6", 1, 1], ["7", 10, 2], ["8", 8, 2], ["9", 3, 2], ["10", 8, 2], ["11", 5, 2], ["12", 8, 2], ["13", 6, 3], ["14", 13, 3],
    ["15", 7, 3], ["16", 6, 3], ["17", 9, 3], ["18", 7, 3], ["19", 7, 3], ["20", 7, 3], ["21", 10, 3], ["22", 9, 3], ["23", 9, 3], ["24", 7, 3], ["25", 10, 3],
    ["26", 9, 3], ["27", 15, 4], ["28", 12, 4], ["29", 8, 4], ["30", 11, 5], ["31", 8, 5], ["32", 6, 5], ["33", 10, 5], ["34", 6, 5], ["40", 1, 7],
  ];
  const [x, y] = [372, 296];
  k.halo(x, 200, 290, k.c, 0.2, 230);
  k.ground(452, 130, 620, k.c, 0.5);
  const bark = mix(BARK, INK, 0.3);
  let limbs = "";
  let twigs = "";
  const leaves = new Map<number, P[]>();
  const step = 10.6;
  for (const [i, [name, many, part]] of count.entries()) {
    const a = rad(lerp(-203, 23, i / (count.length - 1)));
    const p = polar(x, y, 62, a);
    // Neighbouring sections leave the trunk together, then part.
    const lead = polar(x, y + 6, 26, rad(lerp(-203, 23, (Math.floor(i / 4) * 4 + 1.5) / (count.length - 1))));
    limbs += `M${x} ${y + 96}C${x} ${n(y + 34)} ${n(lead[0])} ${n(lead[1])} ${n(p[0])} ${n(p[1])}`;
    twigs += line(...p, ...polar(x, y, 62 + many * step, a));
    const mine = leaves.get(part) ?? leaves.set(part, []).get(part)!;
    for (let j = 0; j < many; j++) {
      const q = polar(x, y, 70 + j * step + k.jit(1.5), a);
      mine.push(j === many - 1 ? q : polar(q[0], q[1], 4.6 + k.jit(1), a + (j % 2 ? 1.57 : -1.57)));
    }
    if (many > 11) {
      const q = polar(x, y, 88 + many * step, a);
      k.text(q[0], q[1] + 4, `§${name}: ${many}`, { size: 12, anchor: "middle" });
    }
  }
  k.s(limbs, bark, 1.7, 0.85);
  k.f(`M${x - 30} 452Q${x - 11} 426 ${x - 9} 380L${x - 3} ${y + 30}H${x + 3}L${x + 9} 380Q${x + 11} 426 ${x + 30} 452z`, k.lin(0, 340, 0, 452, [[0, BARK, 0.85], [1, BARK, 0.35]]));
  k.s(twigs, bark, 1, 0.8);
  k.glow(() => {
    // Part IV has the longest twig of all, section 27, so it is the one in autumn colour.
    for (const [p, list] of leaves) k.dots(list, k.pick(4.1, 5), p === 4 ? WOOD : p % 2 ? k.c : LEAF);
  }, 4);
  k.text(618, 436, "a leaf for each decision", { fill: MUTED, size: 12, anchor: "end" });
};

/* ---------- Part I: the thesis ---------- */
/** The job as a wheel: plant, thin, harvest, start again. */
A["1"] = (k) => {
  const [x, y, r] = [396, 246, 100];
  k.halo(x, y, 270, k.c, 0.2);
  const from = rad(-78);
  const trees: Tree[] = [];
  const stumps: P[] = [];
  let a = 0;
  while (a < rad(292)) {
    const t = a / rad(292);
    const h = 9 + 129 * ease(t) ** 0.85;
    const up = from + a;
    const [px, py] = polar(x, y, r, up);
    trees.push({ x: px, y: py, h, up });
    // After the thinning the stand is half as dense, and the rest grow on.
    if (t > 0.47) stumps.push(polar(x, y, r + 1, up - rad(5.5)));
    a += rad(t < 0.47 ? lerp(6.5, 7.6, t) : 13.5) * k.pick(1, 1.25);
  }
  k.s(disc(x, y, r), k.c, 2.2);
  k.s(disc(x, y, r - 12), k.c, 1, 0.3, "2 6");
  k.dots(stumps, k.pick(2.6, 3.4), BARK, 0.9);
  const young = trees.filter((t) => t.h < 100);
  k.pines(young, LEAF, { tiers: 5 });
  // Gold means ready to cut.
  k.glow(() => k.pines(trees.filter((t) => t.h >= 100), WOOD, { tiers: 5, lit: 0.35 }), 6);
  // The cut: a few fresh stumps, then the next rotation.
  const cut = range(4).map((i) => polar(x, y, r + 3, from - rad(11 + i * 11)));
  k.glow(() => k.dots(cut, k.pick(5, 7), hot(BARK, 0.2)), 5);
  k.dots(cut, 1.8, INK);
  k.b(poly([polar(x, y, r + 9, from + 0.02), polar(x, y, r - 9, from + 0.02), polar(x, y, r, from + 0.16)], true), k.c, k.c, 1);
  k.text(x, y + k.pick(6, 13), "25 to 60", { size: k.pick(29, 38), sans: true, weight: 650, fill: TEXT, anchor: "middle", keep: true });
  k.text(x, y + 26, "years to a rotation", { size: 11, anchor: "middle", fill: MUTED });
  k.text(464, 122, "plant", { fill: hot(LEAF, 0.4) });
  k.text(512, 408, "thin", { fill: hot(BARK, 0.4) });
  k.text(338, 78, "harvest", { fill: hot(WOOD, 0.4), anchor: "end" });
};

/** Eight bets. Each runs to the milestone that decides it, then holds or falls to its named fallback. */
A["2"] = (k) => {
  const bets: [string, number[]][] = [
    ["public data", [0]], ["robust ranking", [1]], ["honest gym", [1]], ["agent-operable", [1, 3]], ["value", [2]], ["wood cards", [0, 2]], ["operating cost", [3]], ["real resolution", [4]],
  ];
  const at = (m: number) => 262 + m * 76;
  k.fade(() => {
    for (let m = 0; m < 5; m++) k.s(`M${at(m)} 48V430`, k.c, 1.2, 0.35, "2 7");
  });
  for (let m = 0; m < 5; m++) k.text(at(m), 38, `M${m}`, { anchor: "middle", fill: MUTED });
  const falls: P[] = [];
  const holds: P[] = [];
  let run = "";
  let lost = "";
  let won = "";
  for (const [i, [name, when]] of bets.entries()) {
    const y = 78 + i * 46;
    const last = at(when.at(-1)!);
    run += `M214 ${y}H${last}`;
    for (const m of when) {
      const d = at(m);
      holds.push([d, y]);
      lost += `M${d} ${y}c16 0 14 22 32 22h${8 + (i % 3) * 6}`;
      falls.push([d + 40 + (i % 3) * 6, y + 22]);
    }
    won += `M${last} ${y}c22 0 22 -13 46 -13H640`;
    k.text(204, y + 4.5, name, { anchor: "end" });
  }
  k.s(run, k.lin(200, 0, 330, 0, [[0, k.c, 0.15], [1, k.c, 0.9]]), 2.2);
  k.s(lost, CORAL, 1.6, 0.85, "4 5");
  k.glow(() => {
    k.s(won, k.lin(260, 0, 640, 0, [[0, k.c, 0.9], [0.7, hot(k.c, 0.4), 1], [1, k.c, 0]]), 2.6);
  }, 5);
  k.dots(falls, k.pick(4, 7), CORAL);
  k.dots(falls, k.pick(1.8, 0), INK);
  k.f(holds.map(([x, y]) => poly([[x, y - 8], [x + 8, y], [x, y + 8], [x - 8, y]], true)).join(""), INK);
  k.s(holds.map(([x, y]) => poly([[x, y - 8], [x + 8, y], [x, y + 8], [x - 8, y]], true)).join(""), hot(k.c, 0.5), 2);
  k.text(628, 458, "holds, or falls to a named fallback", { anchor: "end", fill: MUTED, size: 12 });
};

/** Four worked journeys drawn as trails over one hill country. A hands its draft to C. */
A["3"] = (k) => {
  const hill = (x: number, y: number) =>
    1.1 * Math.exp(-(((x - 300) / 120) ** 2) - ((y - 165) / 95) ** 2) +
    0.95 * Math.exp(-(((x - 520) / 105) ** 2) - ((y - 315) / 100) ** 2) +
    0.4 * Math.exp(-(((x - 230) / 90) ** 2) - ((y - 400) / 60) ** 2) +
    0.06 * Math.sin(x / 47) * Math.cos(y / 39);
  const lines = contours(hill, k.pick([0.12, 0.22, 0.32, 0.43, 0.55, 0.68, 0.82, 0.97], [0.15, 0.36, 0.6, 0.88]), 60, 0, 580, 480, 26, 22);
  k.fade(() => {
    for (const [i, d] of lines.entries()) if (d) k.s(d, mix(LEAF, k.c, i / lines.length), i % 4 === 3 ? 1.6 : 1, 0.2 + (0.3 * i) / lines.length);
  });
  const trails: [string, string, string, P[], number][] = [
    ["B", "a researcher confirms a policy", VIOLET, [[120, 330], [196, 300], [262, 330], [338, 300], [404, 246], [470, 226], [560, 196]], 1],
    ["D", "a steward admits a dataset", SKY, [[196, 440], [276, 420], [350, 440], [424, 404], [482, 432], [566, 424]], 1],
    ["A", "an agent runs the operation", LEAF, [[104, 214], [160, 150], [236, 96], [316, 108], [372, 66], [430, 92]], 5],
    ["C", "an owner approves", k.c, [[430, 92], [470, 126], [532, 104], [584, 58]], 1],
  ];
  for (const [name, , c, pts] of trails) {
    const d = curve(pts);
    k.band(d, INK, 9, 0.85);
    if (name === "C") k.glow(() => k.s(d, hot(c, 0.25), 3.4), 6);
    else k.s(d, c, 2.8, 1, name === "A" ? "" : "9 6");
  }
  for (const [name, says, c, pts, stops] of trails) {
    const [a, b] = [pts[0]!, pts.at(-1)!];
    if (stops > 1) k.dots(pts.slice(0, stops), k.pick(4.5, 6.5), hot(c, 0.4));
    else k.dots([a], k.pick(4.5, 6.5), hot(c, 0.4));
    k.b(`M${b[0]} ${b[1]}c-5 -11 -13 -15 -13 -24a13 13 0 0 1 26 0c0 9 -8 13 -13 24z`, deep(c, 0.4), hot(c, 0.2), 2);
    k.text(b[0], b[1] - 19.5, name, { anchor: "middle", weight: 700, fill: TEXT, size: 12.5, keep: false });
    const spot: Record<string, [number, number, "end" | "start" | "middle"]> = { A: [262, 78, "end"], B: [622, 262, "end"], C: [622, 146, "end"], D: [622, 448, "end"] };
    const [tx, ty, anchor] = spot[name]!;
    k.text(tx, ty, says, { anchor, size: 12, fill: hot(c, 0.4) });
  }
};

/** Six goals inside the line. Everything outside it is left standing. */
A["4"] = (k) => {
  const crown = (x: number, y: number, r: number, spikes: number, turn: number) =>
    poly(
      range(spikes * 2).map((i) => polar(x, y, i % 2 ? r * (0.68 + k.rnd() * 0.1) : r * (0.84 + k.rnd() * 0.22), turn + (i / (spikes * 2)) * TAU)),
      true,
    );
  const inside: [number, number, number, string][] = [
    [300, 158, 52, "simulation"], [414, 134, 46, "gym"], [508, 196, 48, "agent surface"], [272, 282, 47, "authority"], [388, 262, 55, "public data"], [482, 316, 46, "wood cards"],
  ];
  const outside: P[] = [[150, 92], [206, 54], [330, 40], [462, 38], [570, 74], [612, 160], [604, 300], [592, 386], [488, 424], [372, 418], [262, 414], [168, 380], [138, 270], [156, 180], [108, 420], [540, 456]];
  k.fade(() => {
    let far = "";
    for (const [x, y] of outside.slice(0, k.pick(16, 11))) far += crown(x + k.jit(8), y + k.jit(8), 24 + k.rnd() * 12, 9, k.rnd());
    k.b(far, deep(SOFT, 0.05), SOFT, 1.1, 0.42);
  });
  const lot: P[] = [[222, 126], [330, 84], [462, 76], [574, 138], [562, 334], [442, 386], [298, 366], [208, 318]];
  k.f(poly(lot, true), k.radial(390, 230, 230, [[0, k.c, 0.2], [1, k.c, 0.04]]));
  k.glow(() => k.s(poly(lot, true), hot(k.c, 0.25), 2.6, 1, "14 7"), 6);
  k.dots(lot, k.pick(5, 7), hot(k.c, 0.5));
  for (const [i, [x, y, r, name]] of inside.entries()) {
    const c = mix(LEAF, k.c, (i % 3) * 0.28);
    k.f(disc(x + 7, y + 9, r * 0.95), INK, 0.55);
    k.b(crown(x, y, r, k.pick(17, 12), 0.2 * i), deep(c, 0.26), c, 1.7);
    if (!k.t) k.s(crown(x, y, r * 0.62, 11, 0.3 * i), hot(c, 0.1), 1.2, 0.8);
    k.dots([[x, y]], r * k.pick(0.1, 0.2), hot(c, 0.6));
    k.text(x, y - 9, `G${i + 1}`, { anchor: "middle", weight: 700, fill: TEXT, size: 15 });
    k.text(x, y + 22, name, { anchor: "middle", size: 11.5 });
  }
  k.text(618, 468, "not built: legal, tax or appraisal advice", { anchor: "end", size: 12, fill: MUTED });
};

/** A wedge opens the log. The crack runs from a small basket to a whole company. */
A["5"] = (k) => {
  const [x, y, R] = [304, 268, 176];
  k.halo(x, y - 60, 280, k.c, 0.22);
  k.b(ring(x, y, R, () => 0.2, 0.015), deep(BARK, 0.26), mix(BARK, INK, 0.25), 11);
  const bands = [R - 9, 124, 80, 40];
  for (const [i, r] of bands.entries()) k.f(ring(x, y, r, () => 0.5, 0.02), deep(WOOD, 0.12 + i * 0.055));
  let fine = "";
  for (let r = 14; r < R - 12; r += k.pick(9, 22)) fine += ring(x, y, r, k.rnd, 0.025, 7);
  k.s(fine, WOOD, 0.9, 0.42);
  k.s(bands.slice(1).map((r) => ring(x, y, r, () => 0.5, 0.02)).join(""), hot(WOOD, 0.2), 2);
  const crack: P[] = [[x, 118], [x + 7, 150], [x - 5, 184], [x + 5, 222], [x - 2, y], [x + 8, 306], [x - 3, 346]];
  const open = [...crack.map(([px, py], i): P => [px - 10 * (1 - i / 6.3), py]), ...[...crack].reverse().map(([px, py], i): P => [px + 10 * ((i + 0.3) / 6.3), py])];
  k.glow(() => {
    k.f(poly(open, true), hot(k.c, 0.7));
    k.s(`${poly([[x + 5, 222], [x + 26, 240], [x + 40, 236]])}${poly([[x - 5, 184], [x - 30, 200], [x - 42, 222]])}`, hot(k.c, 0.4), 2.2);
  }, 8);
  k.b(`M${x - 34} 26H${x + 34}L${x + 5} 146L${x} 158L${x - 5} 146z`, k.lin(x - 34, 0, x + 34, 0, [[0, "#6f7b72", 1], [0.42, "#dfe7dc", 1], [0.5, "#f6faf3", 1], [0.56, "#8d998f", 1], [1, "#48524b", 1]]), "#eef3ea", 1.4);
  k.s(`M${x - 40} 24H${x + 40}`, "#eef3ea", 4);
  k.s(`M${x - 56} 8l-9 -6M${x} 8v-6M${x + 56} 8l9 -6`, hot(k.c, 0.3), 2.2, 0.8);
  const rows: [number, string, string][] = [[150, "the wedge", "10 to 25k acres"], [102, "FS-1", "100,000 acres"], [60, "FS-2", "Northwest and BC"], [20, "FS-3", "a whole company"]];
  for (const [i, [r, name, what]] of rows.entries()) {
    const a = rad(-37 + i * 22);
    const [px, py] = polar(x, y, r, a);
    const ty = 160 + i * 62;
    k.dots([[px, py]], k.pick(3.4, 6), hot(k.c, 0.5));
    k.s(`M${n(px)} ${n(py)}L490 ${ty}`, k.c, 1, 0.55);
    k.text(497, ty + 1, name, { weight: 700, fill: i ? TEXT : hot(k.c, 0.4), size: 14 });
    k.text(497, ty + 18, what, { size: 11.5, fill: MUTED });
  }
};

/** Ten lessons as ten layers of ground: a mine worked them on one side, a tree roots in them on the other. */
A["6"] = (k) => {
  const top = 164;
  const wave = (i: number) => (px: number) => top + i * 29.5 + Math.sin(px / 90 + i * 0.7) * 5 + Math.sin(px / 41 + i) * 2.4;
  k.halo(350, 90, 190, LEAF, 0.2);
  k.fade(() => {
    for (let i = 0; i < 10; i++) {
      const [a, b] = [wave(i), wave(i + 1)];
      const xs = range(k.pick(13, 9)).map((j) => 60 + (j * 580) / k.pick(12, 8));
      const c = mix(BARK, k.c, i / 9);
      const up = curve(xs.map((v): P => [v, a(v)]));
      k.f(`${up}L640 ${n(b(640))}L60 ${n(b(60))}z`, c, 0.09 + (i % 2) * 0.08);
      k.s(up, c, i ? 1 : 2.4, 0.7);
      k.text(622, a(622) + 21, `L${i + 1}`, { anchor: "end", weight: 700, size: 12, fill: hot(c, 0.35) });
    }
  }, 480, 300, 420, 400);
  for (const [i, s] of [[0, "bind work to the wedge"], [3, "no stand-in data"], [7, "gate arithmetic first"]] as const) k.text(588, wave(i)(560) + 20, s, { anchor: "end", size: 11.5, fill: SOFT });
  // The mine: a headframe, a shaft and the levels it opened.
  const mine = mix(SOFT, INK, 0.35);
  k.s(`M158 163V${top + 262}M172 163V${top + 262}${[2, 4, 6, 8].map((i) => `M${172} ${top + 12 + i * 29.5}h${[54, 84, 42, 60][i / 2 - 1]!}M158 ${top + 12 + i * 29.5}h${-[40, 30, 56, 24][i / 2 - 1]!}`).join("")}`, mine, 2, 0.75);
  k.s("M142 162L161 94H169L210 162M148 140H196M154 118H182", mine, 2);
  k.s("M165 90a9 9 0 1 0 .1 0", mine, 2);
  // Roots, thinning as they fork.
  const roots: [P, P, number][] = [];
  const grow = (p: P, a: number, len: number, w: number) => {
    if (w < k.pick(1.1, 2) || p[1] > 436 || p[0] > 462) return;
    const q: P = [p[0] + Math.cos(a) * len, p[1] + Math.sin(a) * len];
    roots.push([p, q, w]);
    grow(q, lerp(a, Math.PI / 2, 0.16) + k.jit(0.3), len * 0.97, w * 0.85);
    if (k.rnd() < k.pick(0.52, 0.4)) grow(q, a + (k.rnd() < 0.5 ? -1 : 1) * (0.5 + k.rnd() * 0.45), len * 0.8, w * 0.6);
  };
  for (const [a, w] of [[1.57, 8], [0.75, 5.5], [2.4, 5.5], [0.35, 3.6], [2.8, 3.6]] as const) grow([352, top], a, 30, w);
  k.glow(() => {
    const width = [8, 5.5, 3.8, 2.5, 1.6];
    for (const [i, w] of width.entries()) {
      const some = roots.filter((e) => e[2] <= w && e[2] > (width[i + 1] ?? 0));
      if (some.length) k.band(some.map(([p, q]) => poly([p, q])).join(""), mix(k.c, "#ffffff", 0.22), k.pick(w * 0.8, w * 0.9 + 1));
    }
  }, 5);
  k.pines([{ x: 352, y: top + 2, h: 148 }], LEAF, { tiers: 6, lit: 0.25 });
};

/* ---------- Part II: the epistemic core ---------- */
/** A claim is only as strong as its weakest input. The assumed one colours everything above it. */
A["7"] = (k) => {
  const [m, d, mo, as] = [LEAF, SKY, VIOLET, WOOD];
  const inputs: [number, string, string][] = [[132, m, "Measured"], [238, m, "Measured"], [344, d, "Derived"], [450, mo, "Modelled"], [560, as, "Assumed"]];
  const [y0, y1] = [398, 286];
  const mids: [number, string][] = [[238, d], [505, as]];
  k.grid(40);
  k.halo(505, 330, 190, as, 0.25);
  k.halo(400, 120, 210, as, 0.2, 130);
  const link = (a: P, b: P) => `M${a[0]} ${a[1]}C${a[0]} ${(a[1] + b[1]) / 2} ${b[0]} ${(a[1] + b[1]) / 2} ${b[0]} ${b[1]}`;
  for (const [i, [x, c]] of inputs.entries()) if (i < 4) k.s(link([x, y0 - 20], [i < 3 ? 238 : 505, y1 + 13]), c, 1.8, 0.75);
  k.s(link([238, y1 - 13], [400, 178]), d, 1.8, 0.75);
  k.glow(() => k.s(`${link([560, y0 - 20], [505, y1 + 13])}${link([505, y1 - 13], [400, 178])}`, hot(as, 0.2), 4), 7);
  for (const [i, [x, c, name]] of inputs.entries()) {
    k.b(disc(x, y0, 19), deep(c, 0.24), c, i === 4 ? 2.8 : 1.8, 1);
    k.s(i === 4 ? `M${x - 6} ${y0 + 7}q0 -7 6 -9q6 -2 5 -7t-9 -3` : range(3).map((j) => `M${x - 8} ${y0 + 7 - j * 7}h${[16, 11, 14][(i + j) % 3]}`).join(""), hot(c, 0.3), 2);
    k.text(x, y0 + 42, name, { anchor: "middle", size: 12, fill: hot(c, 0.4) });
  }
  for (const [x, c] of mids) k.b(poly([[x, y1 - 14], [x + 14, y1], [x, y1 + 14], [x - 14, y1]], true), deep(c, 0.3), c, 2);
  k.b(`${box(258, 44, 284, 134)}`, deep(as, 0.13), as, 2.4);
  k.s("M258 76H542", as, 1.2, 0.6);
  k.s("M276 60h70M462 60h62", as, 5, 0.75);
  // The evidence ladder, strongest at the left, with the claim held to its weakest input.
  const rungs = [LEAF, SKY, "#8fb7f9", VIOLET, WOOD, CORAL];
  for (const [i, c] of rungs.entries()) {
    k.f(box(276 + i * 42, 136, 36, k.pick(9, 14)), c, i === 4 ? 1 : 0.3);
  }
  k.f(poly([[462, 131], [455, 119], [469, 119]], true), hot(as, 0.5));
  k.text(278, 108, "one number", { size: 20, sans: true, weight: 650, fill: TEXT });
  k.text(524, 108, "Assumed", { size: 13, anchor: "end", fill: hot(as, 0.4), weight: 700 });
  k.text(630, 466, "never stronger than its weakest input", { anchor: "end", size: 12, fill: MUTED });
};

/** Green tons halve when dried. Two log rules sit side by side with no way across. */
A["8"] = (k) => {
  const block = (x: number, y: number, h: number, parts: [number, string][], s = 50) => {
    const at = isometric(x, y - s, s);
    let z = 0;
    for (const [share, c] of parts) {
      const f = cuboid(at, 0, 0, z, 1, 1, h * share);
      k.b(f.left, deep(c, 0.34), c, 1.6);
      k.b(f.right, deep(c, 0.22), c, 1.6);
      z += h * share;
      if (share === parts.at(-1)![0] && z > h - 0.001) k.b(f.top, deep(c, 0.5), hot(c, 0.2), 1.8);
    }
  };
  k.halo(400, 250, 270, k.c, 0.15);
  k.ground(340, 70, 390, k.c, 0.35);
  const link = (d: string, c = k.c, dash = "") => k.s(d, c, 2.4, 1, dash);
  // Same wood, two weights: at 50% moisture half of a green ton is water.
  block(168, 336, 3.6, [[0.5, SKY], [0.4999, WOOD]]);
  block(330, 336, 1.8, [[1, WOOD]]);
  k.glow(() => link("M220 238H276M267 230l10 8l-10 8", hot(k.c, 0.3)), 5);
  k.b(box(231, 214, 32, 20), deep(k.c, 0.3), k.c, 1.6);
  k.s("M237 221h20M237 227h13", hot(k.c, 0.3), 1.4);
  k.text(168, 368, "green ton", { anchor: "middle" });
  k.text(168, 385, "half water", { anchor: "middle", size: 11.5, fill: hot(SKY, 0.3) });
  k.text(330, 368, "dry ton", { anchor: "middle" });
  // Board stacks under two rules.
  const boards = (x: number, y: number, c: string, rows: number) => {
    const at = isometric(x, y, 17);
    for (let i = 0; i < rows; i++) {
      const f = cuboid(at, 0, 0, i * 0.62, 3.4, 2, 0.42);
      k.b(f.left, deep(c, 0.3), c, 1.2);
      k.b(f.right, deep(c, 0.42), c, 1.2);
      k.b(f.top, deep(c, i === rows - 1 ? 0.46 : 0.2), c, 1.2);
    }
  };
  link("M378 224C424 200 424 134 474 124", k.c);
  link("M378 262C424 290 424 356 474 368", k.c);
  for (const y of [158, 326]) {
    k.b(box(407, y - 10, 32, 20), deep(k.c, 0.3), k.c, 1.6);
    k.s(`M413 ${y - 3}h20M413 ${y + 3}h13`, hot(k.c, 0.3), 1.4);
  }
  boards(512, 100, LEAF, 4);
  boards(512, 338, VIOLET, 6);
  // The blocked way.
  k.s("M524 176V214M524 262V296", CORAL, 2.4, 0.9, "3 7");
  k.halo(524, 238, 78, CORAL, 0.55);
  k.glow(() => {
    k.b(disc(524, 238, 21), deep(CORAL, 0.35), CORAL, 2.8);
    k.s("M513 238h22", hot(CORAL, 0.7), 5);
  }, 6);
  k.text(556, 235, "106", { fill: CORAL, weight: 700, size: 16 });
  k.text(556, 252, "no mixing", { size: 11.5, fill: MUTED });
  k.text(566, 84, "Doyle", { fill: hot(LEAF, 0.35) });
  k.text(560, 392, "Scribner", { fill: hot(VIOLET, 0.35) });
  k.text(626, 440, "a card for every step", { size: 12, fill: MUTED, anchor: "end" });
};

/** A stand measured to its exact share of every cell, beside a plot whose place is only roughly known. */
A["9"] = (k) => {
  const [x0, y0, s, nx, ny] = [176, 52, 36, 12, 10];
  const edge = range(11).map((i): P => {
    const a = (i / 11) * TAU;
    return polar(322, 256, 132 * (1 + 0.16 * Math.cos(2 * a + 0.6) + 0.1 * Math.cos(3 * a - 0.8)), a);
  });
  // The outline is a Catmull-Rom curve; a fine polyline of it is enough to measure cells with.
  const fine: P[] = [];
  for (let i = 0; i < 11; i++) {
    const [p0, p1, p2, p3] = [edge[(i + 10) % 11]!, edge[i]!, edge[(i + 1) % 11]!, edge[(i + 2) % 11]!];
    for (let j = 0; j < 8; j++) {
      const t = j / 8;
      const c = (a: number, b: number, e: number, f: number) => 0.5 * (2 * b + (e - a) * t + (2 * a - 5 * b + 4 * e - f) * t * t + (3 * b - a - 3 * e + f) * t ** 3);
      fine.push([c(p0[0], p1[0], p2[0], p3[0]), c(p0[1], p1[1], p2[1], p3[1])]);
    }
  }
  const inside = (x: number, y: number) => {
    let on = false;
    for (let i = 0, j = fine.length - 1; i < fine.length; j = i++) {
      const [[ax, ay], [bx, by]] = [fine[i]!, fine[j]!];
      if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) on = !on;
    }
    return on;
  };
  const share = new Map<number, string>();
  const marks: [number, number, number][] = [];
  for (let j = 0; j < ny; j++)
    for (let i = 0; i < nx; i++) {
      let hit = 0;
      for (let a = 0; a < 10; a++) for (let b = 0; b < 10; b++) if (inside(x0 + (i + (a + 0.5) / 10) * s, y0 + (j + (b + 0.5) / 10) * s)) hit++;
      if (!hit) continue;
      const level = Math.max(1, Math.round(hit / 12.5));
      share.set(level, (share.get(level) ?? "") + box(x0 + i * s + 1.5, y0 + j * s + 1.5, s - 3, s - 3));
      if (hit < 90 && hit > 20 && (i * 3 + j) % 4 === 1 && i < 7) marks.push([i, j, hit]);
    }
  k.fade(() => k.s(`${range(nx + 1).map((i) => `M${x0 + i * s} ${y0}v${ny * s}`).join("")}${range(ny + 1).map((j) => `M${x0} ${y0 + j * s}h${nx * s}`).join("")}`, k.c, 1, 0.38));
  for (const [level, d] of share) k.f(d, k.c, 0.07 + level * 0.063);
  k.glow(() => k.s(curve(edge, true), hot(k.c, 0.45), 3), 6);
  for (const [i, j, hit] of marks) k.text(x0 + (i + 0.5) * s, y0 + (j + 0.5) * s + 4, `${hit}%`, { size: 11, anchor: "middle", fill: TEXT });
  // The plot: a true place somewhere inside the ring, never the cell under its published point.
  const [fx, fy] = [534, 154];
  k.halo(fx, fy, 86, WOOD, 0.6);
  k.s(disc(fx, fy, 66), WOOD, 2, 1, "3 7");
  k.dots(range(k.pick(46, 24)).map(() => polar(fx, fy, 62 * Math.sqrt(k.rnd()), k.rnd() * TAU)), k.pick(1.7, 3), hot(WOOD, 0.3), 0.8);
  k.s("M488 204L428 262", CORAL, 2.2, 1, "4 6");
  k.b(disc(458, 233, 13), deep(CORAL, 0.35), CORAL, 2.2);
  k.s("M453 228l10 10M463 228l-10 10", hot(CORAL, 0.6), 2.4);
  k.text(494, 266, "120", { fill: CORAL, weight: 700 });
  k.text(616, 74, "FIA plot, true place hidden", { anchor: "end", size: 12, fill: hot(WOOD, 0.4) });
  k.text(616, 440, "each cell, its exact share of the stand", { anchor: "end", size: 12, fill: MUTED });
};

/** A forecast is sealed first. The outcomes land afterwards, and one of them misses. */
A["10"] = (k) => {
  const [x, end] = [268, 628];
  const mid = (t: number) => 262 - 62 * t + 26 * Math.sin(t * 5.2);
  const spread = (t: number) => 9 + 112 * t ** 0.72;
  const xs = range(k.pick(13, 9)).map((i) => i / k.pick(12, 8));
  const band = (m: number) => {
    const up = xs.map((t): P => [lerp(x, end, t), mid(t) - spread(t) * m]);
    const down = [...xs].reverse().map((t): P => [lerp(x, end, t), mid(t) + spread(t) * m]);
    return `${curve(up)}L${curve(down).slice(1)}z`;
  };
  k.grid(40);
  k.halo(x + 30, 250, 200, k.c, 0.2);
  for (const [m, a] of [[1.45, 0.1], [1, 0.16], [0.5, 0.26]] as const) k.f(band(m), k.lin(x, 0, end, 0, [[0, k.c, a * 2.1], [0.75, k.c, a], [1, k.c, 0]]));
  const lip = (s: 1 | -1) => curve(xs.map((t): P => [lerp(x, end, t), mid(t) + s * spread(t)]));
  k.s(lip(1) + lip(-1), k.lin(x, 0, end, 0, [[0, k.c, 1], [0.8, k.c, 0.8], [1, k.c, 0]]), 1.6);
  k.s(curve(xs.map((t): P => [lerp(x, end, t), mid(t)])), k.lin(x, 0, end, 0, [[0, hot(k.c), 1], [0.8, k.c, 0.8], [1, k.c, 0]]), 1.6, 1, "6 6");
  const past = range(20).map((i): P => [96 + (i * (x - 96)) / 19, 262 + (i === 19 ? 0 : k.jit(13) + 26 * Math.sin(i / 3))]);
  k.s(poly(past), k.lin(90, 0, x, 0, [[0, SOFT, 0], [0.5, SOFT, 0.6], [1, SOFT, 0.95]]), 2);
  const seen = [-0.35, 0.42, -0.7, 0.18, 0.77, -0.24, 1.32, -0.55].map((u, i): [P, boolean, number] => {
    const t = 0.13 + i * 0.105;
    return [[lerp(x, end, t), mid(t) + u * spread(t)], Math.abs(u) > 1, mid(t)];
  });
  k.s(seen.map(([[px, py], , m]) => line(px, m, px, py)).join(""), TEXT, 1, 0.35);
  k.dots(seen.filter((e) => !e[1]).map((e) => e[0]), k.pick(5.5, 9), TEXT);
  const miss = seen.find((e) => e[1])![0];
  k.halo(miss[0], miss[1], 40, CORAL, 0.6);
  k.dots([miss], k.pick(5.5, 9), CORAL);
  k.s(`M${x} 66V424`, hot(k.c, 0.4), 2);
  k.glow(() => {
    const seal = poly(range(24).map((i) => polar(x, 92, i % 2 ? 22 : 27, (i / 24) * TAU)), true);
    k.b(seal, deep(k.c, 0.5), hot(k.c, 0.3), 2);
    k.s("M258 92l7 8l14 -15", "#ffffff", 3.4);
  }, 6);
  k.text(x - 14, 430, "registered first", { anchor: "end" });
  k.text(x + 14, 430, "scored after", {});
  k.text(miss[0] + 13, miss[1] + 5, "a miss", { size: 12, fill: hot(CORAL, 0.3) });
  k.text(520, 74, "80% interval", { anchor: "end", size: 12, fill: MUTED });
};

/** Exit codes as a dial. One position is never used. */
A["11"] = (k) => {
  const [x, y, R] = [388, 240, 206];
  const c = (d: number) => (d === 3 ? CORAL : d === 0 ? LEAF : k.c);
  k.halo(x, y, 280, k.c, 0.16);
  k.b(disc(x, y, R), deep(k.c, 0.08), k.c, 2.2);
  k.s(disc(x, y, R - 9), k.c, 1, 0.35);
  let ticks = "";
  for (let i = 0; i < k.pick(60, 0); i++) ticks += line(...polar(x, y, R - 9, (i / 60) * TAU), ...polar(x, y, R - (i % 5 ? 14 : 19), (i / 60) * TAU));
  if (ticks) k.s(ticks, k.c, 1, 0.45);
  const at = (d: number): P => polar(x, y, 146, rad(-126 + d * 36));
  const [px, py] = at(3);
  k.halo(px, py, 96, CORAL, 0.6);
  // The hand rests on the refusal.
  const a = rad(-126 + 108);
  k.glow(() => {
    k.f(poly([polar(x, y, 62, a - 0.16), polar(x, y, 112, a), polar(x, y, 62, a + 0.16)], true), CORAL);
  }, 6);
  for (let d = 0; d < 10; d++) {
    const [dx, dy] = at(d);
    if (d === 1) {
      k.s(disc(dx, dy, 32), FAINT, 1.8, 1, "4 6");
      k.s(`M${n(dx - 13)} ${n(dy + 13)}l26 -26`, FAINT, 2);
      continue;
    }
    k.b(disc(dx, dy, 32), deep(c(d), d === 3 ? 0.42 : 0.2), c(d), d === 3 ? 3 : 1.8);
    k.text(dx, dy + 10, String(d), { size: 29, sans: true, weight: 650, anchor: "middle", fill: d === 3 ? "#ffffff" : hot(c(d), 0.55), keep: true });
  }
  k.b(disc(x, y, 66), deep(k.c, 0.17), hot(k.c, 0.2), 2);
  k.text(x, y - 16, "refused", { anchor: "middle", fill: hot(CORAL, 0.3), weight: 700, size: 15 });
  k.text(x, y + 6, "what, why", { anchor: "middle", size: 12 });
  k.text(x, y + 23, "and the fix", { anchor: "middle", size: 12 });
  const label = (d: number, s: string, tx: number, ty: number, anchor: "start" | "end") => k.text(tx, ty, s, { anchor, size: 12, fill: d === 1 ? MUTED : hot(c(d), 0.35) });
  label(0, "0 answered", 254, 62, "end");
  label(1, "1 never used", 520, 62, "start");
  label(9, "9 outcome unknown", 176, 172, "end");
};

/** Eight cells, each an append-only chain of linked blocks. */
A["12"] = (k) => {
  const at = isometric(414, 112, 31);
  const lanes: [string, number][] = [["evidence", 7], ["claims", 9], ["forecasts", 6], ["plans", 5], ["effects", 7], ["quarantine", 4], ["gym", 8], ["obligations", 5]];
  k.halo(420, 230, 280, k.c, 0.15);
  for (const [j, [name, full]] of lanes.entries()) {
    const y = j * 1.3;
    const many = k.pick(full, Math.ceil(full * 0.42));
    const gap = k.pick(1.06, 2.5);
    const long = k.pick(0.72, 2);
    const c = [LEAF, SKY, WOOD, LIFE, BARK, CORAL, VIOLET, "#8fd0c4"][j]!;
    const [a, b] = [at(-0.2, y + 0.4, 0.2), at(10, y + 0.4, 0.2)];
    k.s(line(...a, ...b), k.t ? c : k.lin(a[0], a[1], b[0], b[1], [[0, c, 0], [0.2, c, 0.6], [0.85, c, 0.35], [1, c, 0]]), 1.6, k.pick(1, 0.3));
    const face = { left: "", right: "", top: "" };
    const head = many - 1;
    const boxes = range(many).map((i) => cuboid(at, i * gap - 0.3, y, 0, long, 0.82, 0.46));
    for (const f of boxes.slice(0, j === 1 ? head : many)) {
      face.left += f.left;
      face.right += f.right;
      face.top += f.top;
    }
    k.b(face.left, deep(c, 0.34), c, 1.1);
    k.b(face.right, deep(c, 0.2), c, 1.1);
    k.b(face.top, deep(c, 0.48), hot(c, 0.1), 1.3);
    if (j === 1) {
      const f = boxes[head]!;
      const [hx, hy] = at(head * gap, y + 0.4, 0.3);
      k.halo(hx, hy, 80, c, 0.8);
      k.glow(() => {
        k.b(f.left, mix(c, INK, 0.25), "#ffffff", 1.4);
        k.b(f.right, mix(c, INK, 0.45), "#ffffff", 1.4);
        k.b(f.top, hot(c, 0.45), "#ffffff", 1.6);
      }, 7);
    }
    const [tx, ty] = at(-0.4, y + 0.4, 0.3);
    k.text(tx - 12, ty, name, { size: 12, anchor: "end", fill: hot(c, 0.35) });
  }
  k.text(626, 458, "each block names the one before", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Part III: the forest and its money ---------- */
/** Four source layers dropped into one sealed slab. */
A["13"] = (k) => {
  const [cx, hw, hh] = [342, 176, 54];
  const lot: P[] = [[0.1, 0.14], [0.55, 0.07], [0.93, 0.28], [0.86, 0.82], [0.4, 0.93], [0.07, 0.6]];
  const hill = (u: number, v: number) => Math.exp(-(((u - 0.34) / 0.24) ** 2) - ((v - 0.36) / 0.26) ** 2) + 0.8 * Math.exp(-(((u - 0.72) / 0.2) ** 2) - ((v - 0.68) / 0.2) ** 2);
  const feature = (i: number, at: Iso, c: string, w: number, a: number) => {
    const map = (ps: P[]) => ps.map(([u, v]) => at(u, v));
    if (i === 0) k.s(poly(map(lot), true) + poly(map([[0.55, 0.07], [0.46, 0.5], [0.4, 0.93]])) + poly(map([[0.46, 0.5], [0.93, 0.28]])), c, w, a);
    if (i === 1) k.s(contours(hill, k.pick([0.2, 0.36, 0.52, 0.68, 0.84], [0.25, 0.5, 0.75]), 0, 0, 1, 1, 11, 11, ([u, v]) => at(u, v)).join(""), c, w * 0.75, a);
    if (i === 2) k.s(curve(map([[0, 0.3], [0.22, 0.42], [0.46, 0.4], [0.66, 0.52], [1, 0.5]])) + curve(map([[0.46, 0.4], [0.5, 0.66], [0.62, 1]])) + curve(map([[0.22, 0.42], [0.3, 0.7], [0.18, 0.86]])), c, w * 1.2, a);
    if (i === 3) {
      const d = curve(map([[0.62, 0], [0.56, 0.24], [0.68, 0.42], [0.58, 0.62], [0.7, 0.8], [0.66, 1]]));
      k.band(d, c, 20, a * 0.3, true);
      k.s(d, hot(c, 0.4), w * 1.1, a);
    }
  };
  const colours = [WOOD, LEAF, BARK, SKY];
  const tops = [20, 88, 156, 224];
  const slab = plane(cx, 316, hw, hh);
  k.halo(cx, 380, 300, k.c, 0.32, 130);
  // Plumb lines from the corners of every layer down to the slab.
  const [a, b] = [plane(cx, 20, hw, hh), slab];
  k.s([[1, 0], [0, 1], [1, 1]].map(([u, v]) => line(...a(u!, v!), ...b(u!, v!))).join(""), k.c, 1, 0.45, "2 6");
  const quad = (at: Iso, z = 0) => poly([at(0, 0, z), at(1, 0, z), at(1, 1, z), at(0, 1, z)], true);
  k.glow(() => {
    k.b(poly([slab(0, 1), slab(1, 1), slab(1, 0), slab(1, 0, -20), slab(1, 1, -20), slab(0, 1, -20)], true), deep(k.c, 0.34), k.c, 1.8);
    k.b(quad(slab), deep(k.c, 0.24), hot(k.c, 0.4), 2.6);
  }, 7);
  if (!k.t) k.s(range(11).map((i) => line(...slab((i + 1) / 12, 0), ...slab((i + 1) / 12, 1)) + line(...slab(0, (i + 1) / 12), ...slab(1, (i + 1) / 12))).join(""), k.c, 0.8, 0.28);
  for (const i of k.pick([0, 2, 3], [0, 3])) feature(i, slab, colours[i]!, 1.6, 0.95);
  for (const i of [3, 2, 1, 0]) {
    const at = plane(cx, tops[i]!, hw, hh);
    const c = colours[i]!;
    k.b(quad(at), deep(c, 0.12), c, 1.3, 0.93);
    feature(i, at, c, 1.7, 1);
    k.text(cx + hw + 14, tops[i]! + hh + 4, ["boundaries", "terrain", "roads", "buffers"][i]!, { fill: hot(c, 0.35) });
  }
  k.text(cx + hw + 14, 316 + hh + 4, "one seal", { fill: hot(k.c, 0.45), weight: 700 });
  k.text(624, 466, "FS-1: 449,651 cells of 30 m", { anchor: "end", size: 12, fill: MUTED });
};

/** A stand as points of light. Only inside the plot do trees become measured stems. */
A["14"] = (k) => {
  const ramp = [VIOLET, SKY, LEAF, LIFE, WOOD];
  const [px, py, rx, ry] = [398, 384, 112, 34];
  const far = ramp.map((): P[] => []);
  const near = ramp.map((): P[] => []);
  const tops = 266;
  const spots: P[] = [];
  for (let i = 0; spots.length < k.pick(17, 14) && i < 400; i++) {
    const p: P = [116 + k.rnd() * 508, 318 + k.rnd() * 122];
    if (((p[0] - px) / (rx + 22)) ** 2 + ((p[1] - py) / (ry + 8)) ** 2 < 1) continue;
    if (spots.some((q) => Math.hypot(q[0] - p[0], (q[1] - p[1]) * 2.4) < k.pick(38, 52))) continue;
    spots.push(p);
  }
  for (const [x, y] of spots) {
    const s = lerp(0.62, 1, (y - 318) / 122);
    const h = tops * s * (0.84 + k.rnd() * 0.2);
    // Returns stack up in tiers down the crown, then a few find the stem and the ground.
    const tiers = k.pick(9, 6);
    for (let i = 0; i < tiers; i++) {
      const up = lerp(1, 0.42, i / (tiers - 1));
      const r = h * 0.17 * (i / (tiers - 1)) ** 0.8;
      const many = 1 + Math.round(r / k.pick(8, 13));
      for (let q = 0; q < many; q++) {
        const p: P = [x + (many > 1 ? lerp(-r, r, q / (many - 1)) : 0) + k.jit(2), y - h * up + Math.abs(q / Math.max(1, many - 1) - 0.5) * h * 0.05 + k.jit(2)];
        (y > py ? near : far)[clamp(Math.floor((h * up) / 54), 0, 4)]!.push(p);
      }
    }
    for (const q of k.pick([0.3, 0.2, 0.1, 0], [0.2, 0])) (y > py ? near : far)[0]!.push([x + k.jit(1), y - h * q]);
  }
  k.halo(px, py - 90, 230, k.c, 0.2, 190);
  for (const [i, ps] of far.entries()) k.dots(ps, k.pick(1.8, 2.8), ramp[i]!, 0.8);
  k.f(disc(px, py, rx, ry), k.radial(px, py, rx, [[0, k.c, 0.4], [1, k.c, 0.08]]));
  k.glow(() => k.s(disc(px, py, rx, ry), hot(k.c, 0.4), 2.6), 6);
  const plot: Tree[] = [[-44, -14, 206], [42, -12, 220], [-76, 6, 232], [84, 6, 240], [2, 18, 284]].map(([dx, dy, h]) => ({ x: px + dx!, y: py + dy!, h: h! }));
  k.pines(plot, LEAF, { lit: 0.35 });
  // The tape goes round each stem at breast height.
  k.glow(() => k.s(plot.map((t) => `M${n(t.x - 5)} ${n(t.y - 22)}h10`).join(""), "#ffffff", 3), 4);
  for (const [i, ps] of near.entries()) k.dots(ps, k.pick(2.1, 3), ramp[i]!, 0.95);
  k.text(px, 450, "measured plot", { anchor: "middle", fill: hot(k.c, 0.4) });
  k.text(620, 34, "everything else is estimated", { anchor: "end", size: 12, fill: MUTED });
};

/** One rotation, read left to right: replant, thin, final cut. The money is drawn to scale. */
A["15"] = (k) => {
  const [y, axis] = [296, 432];
  const at = (yr: number) => 158 + yr * 14.8;
  const tall = (yr: number) => 8 + 236 * (1 - Math.exp(-0.085 * yr)) ** 1.35;
  k.halo(at(28), 180, 170, k.c, 0.34);
  const young = range(k.pick(13, 8)).map((i): Tree => ({ x: at(0.4 + i * k.pick(1.08, 1.8)), y, h: tall(0.4 + i * k.pick(1.08, 1.8)) }));
  const old = [17.6, 20.2, 22.8, 25.3].map((yr): Tree => ({ x: at(yr), y, h: tall(yr) }));
  // The trees taken at the thinning, still there in outline.
  const gone = [15, 16.4, 18.9].map((yr) => k.fir(at(yr), y, tall(yr) * 0.86, tall(yr) * 0.3, 5));
  k.s(gone.join(""), BARK, 1.4, 0.85, "3 5");
  k.pines(young, mix(LEAF, LIFE, 0.35));
  k.pines(old, LEAF);
  k.glow(() => k.pines([{ x: at(28), y, h: tall(28) }], hot(LEAF, 0.2), { lit: 0.5 }), 7);
  k.ground(y + 1, 90, 640, k.c, 0.8);
  k.ground(axis, 90, 640, SOFT, 0.4);
  // 22 dollars to the pixel.
  const cash: [number, number, string, string][] = [[0, -300, "replant", "\u2212$300"], [15, 160, "thin", "+$160"], [28, 2150, "final cut", "+$2,150"]];
  k.s(cash.map(([yr]) => `M${n(at(yr))} ${y + 8}V${axis}`).join(""), SOFT, 1, 0.3, "2 5");
  for (const [yr, v, name, sum] of cash) {
    const c = v < 0 ? CORAL : k.c;
    const x = at(yr);
    const h = v / 22;
    k.f(box(x - 15, h > 0 ? axis - h : axis, 30, Math.abs(h)), k.lin(0, axis - h, 0, axis, [[0, hot(c, 0.25), 1], [1, c, 0.55]]));
    if (h > 0) k.s(`M${n(x - 15)} ${n(axis - h)}h30`, hot(c, 0.5), 2);
    const side = yr === 28 ? -1 : 1;
    k.text(x + side * 22, yr === 28 ? 368 : 412, sum, { weight: 700, size: 15, fill: hot(c, 0.4), anchor: side < 0 ? "end" : "start" });
    k.text(x + side * 22, yr === 28 ? 386 : axis - 4, name, { size: 12, anchor: side < 0 ? "end" : "start", fill: SOFT });
    k.text(x, 466, `year ${yr}`, { anchor: "middle", size: 12, fill: MUTED });
  }
};

/** Voronoi cells inside a convex outline. Each side remembers which neighbour lies across it. */
type Side = [x: number, y: number, across: number];
function voronoi(sites: P[], outline: P[]) {
  return sites.map(([ax, ay], i) => {
    let cell: Side[] = outline.map(([x, y]) => [x, y, -1]);
    for (const [j, [bx, by]] of sites.entries()) {
      if (i === j) continue;
      const near = (p: Side) => (p[0] - (ax + bx) / 2) * (bx - ax) + (p[1] - (ay + by) / 2) * (by - ay);
      const next: Side[] = [];
      for (const [q, p] of cell.entries()) {
        const o = cell[(q + 1) % cell.length]!;
        const [d0, d1] = [near(p), near(o)];
        const t = d0 / (d0 - d1);
        if (d0 <= 0) next.push(p);
        if (d0 <= 0 !== d1 <= 0) next.push([lerp(p[0], o[0], t), lerp(p[1], o[1], t), d0 <= 0 ? j : p[2]]);
      }
      cell = next;
    }
    return cell;
  });
}
/** A harvest plan as standing timber: the later a block is cut, the taller it stands. No two neighbours match. */
A["16"] = (k) => {
  const sites: P[] = [];
  for (let j = 0; j < 5; j++) for (let i = 0; i < 5; i++) sites.push([(i + 0.5 + k.jit(0.32)) / 5, (j + 0.5 + k.jit(0.32)) / 5]);
  const cells = voronoi(sites, [[0.14, 0.02], [0.72, 0], [0.98, 0.22], [1, 0.76], [0.8, 0.99], [0.24, 1], [0.02, 0.8], [0, 0.2]]);
  const area = cells.map((c) => Math.abs(c.reduce((s, p, i) => s + p[0] * c[(i + 1) % c.length]![1] - c[(i + 1) % c.length]![0] * p[1], 0)) / 2);
  // Largest block first into the emptiest period its neighbours leave free; reshuffle if one has nowhere to go.
  let sum: number[] = [];
  let when: number[] = [];
  for (let go = 0; go < 200 && (go === 0 || when.includes(-1)); go++) {
    sum = [0, 0, 0, 0, 0];
    when = Array<number>(cells.length).fill(-1);
    const rank = area.map((v) => v * (1 + k.jit(go * 0.05)));
    for (const i of range(cells.length).sort((a, b) => rank[b]! - rank[a]!)) {
      const free = range(5).filter((p) => !cells[i]!.some((s) => s[2] >= 0 && when[s[2]] === p));
      const p = free.sort((a, b) => sum[a]! - sum[b]!)[0];
      if (p === undefined) break;
      when[i] = p;
      sum[p]! += area[i]!;
    }
  }
  const at = plane(360, 78, 244, 142);
  const colour = [WOOD, LIFE, LEAF, SKY, VIOLET];
  k.halo(366, 250, 300, k.c, 0.2, 200);
  const mid = (c: Side[]): P => [c.reduce((s, p) => s + p[0], 0) / c.length, c.reduce((s, p) => s + p[1], 0) / c.length];
  const order = range(cells.length).sort((a, b) => mid(cells[a]!)[0] + mid(cells[a]!)[1] - mid(cells[b]!)[0] - mid(cells[b]!)[1]);
  for (const i of order) {
    const p = when[i]!;
    const c = colour[p]!;
    const [mx, my] = mid(cells[i]!);
    const pts = cells[i]!.map(([u, v]): P => [lerp(u, mx, 0.045), lerp(v, my, 0.045)]);
    const z = 7 + p * 14;
    const top = pts.map(([u, v]) => at(u, v, z));
    // Walls on the sides that face us.
    let walls = "";
    for (const [q, a] of top.entries()) {
      const b = top[(q + 1) % top.length]!;
      if (b[0] < a[0]) walls += poly([a, b, [b[0], b[1] + z], [a[0], a[1] + z]], true);
    }
    if (walls) k.b(walls, deep(c, 0.3), mix(c, INK, 0.45), 0.9);
    const draw = () => k.b(poly(top, true), deep(c, p ? 0.46 : 0.72), hot(c, p ? 0.12 : 0.5), 1.7);
    if (p) draw();
    else k.glow(draw, 5);
  }
  // Even flow: what each period really cuts in the map above.
  const [bx, by, max] = [508, 446, Math.max(...sum)];
  for (const p of range(5)) {
    const h = (sum[p]! / max) * 62;
    k.f(box(bx + p * 23, by - h, 16, h), colour[p]!, 0.9);
    k.text(bx + p * 23 + 8, by + 17, String(p + 1), { size: 11.5, anchor: "middle", fill: hot(colour[p]!, 0.35) });
  }
  k.s(`M${bx - 8} ${by - 62}h${5 * 23 + 8}`, TEXT, 1.2, 0.6, "3 5");
  k.text(bx - 14, by - 58, "even flow", { anchor: "end", size: 12 });
  k.text(bx - 14, by + 17, "period", { anchor: "end", size: 12, fill: MUTED });
};

/** One stem, five places to cut. The best path is not the one that grabs the longest first log. */
A["17"] = (k) => {
  const at = (i: number) => 140 + i * 113;
  const y = 262;
  const r = (x: number) => lerp(46, 13, (x - 140) / 452);
  k.halo(380, y, 300, WOOD, 0.16, 170);
  const xs = range(9).map((i) => 140 + i * 56.5);
  const up = curve(xs.map((x): P => [x, y - r(x) + Math.sin(x / 38) * 1.6]));
  const down = curve([...xs].reverse().map((x): P => [x, y + r(x) + Math.sin(x / 31) * 1.6]));
  k.b(`${up}L${down.slice(1)}z`, k.lin(0, y - 46, 0, y + 46, [[0, mix(BARK, INK, 0.45), 1], [0.35, mix(BARK, INK, 0.62), 1], [1, deep(BARK, 0.12), 1]]), BARK, 1.8);
  let grain = "";
  for (let i = 0; i < k.pick(34, 9); i++) {
    const x = 170 + k.rnd() * 390;
    const len = 14 + k.rnd() * 40;
    const o = (k.rnd() * 2 - 1) * r(x + len) * 0.8;
    grain += `M${n(x)} ${n(y + o)}q${n(len / 2)} ${n(k.jit(3))} ${n(len)} ${n(-o * 0.03)}`;
  }
  k.s(grain, BARK, 1.1, 0.4);
  k.b(disc(140, y, 15, 46), deep(WOOD, 0.4), WOOD, 2);
  k.s(disc(141, y, 10, 31) + disc(141, y, 5, 16), WOOD, 1.2, 0.8);
  const hop = (a: number, b: number, h: number, s: 1 | -1) => {
    const [xa, xb] = [at(a), at(b)];
    return `M${xa} ${n(y - s * (r(xa) + 9))}C${xa + 6} ${n(y - s * h)} ${xb - 6} ${n(y - s * h)} ${xb} ${n(y - s * (r(xb) + 9))}`;
  };
  // Every other cut considered.
  k.s(hop(0, 2, 176, 1) + hop(2, 4, 150, 1), SOFT, 1.3, 0.35, "3 6");
  k.s(hop(0, 3, 208, -1) + hop(3, 4, 96, -1), CORAL, 2, 0.8, "7 6");
  k.glow(() => k.s(hop(0, 1, 128, 1) + hop(1, 4, 232, 1), hot(k.c, 0.25), 3.6), 7);
  k.s(range(3).map((i) => `M${at(i + 1)} ${n(y - r(at(i + 1)) - 4)}v${n(2 * r(at(i + 1)) + 8)}`).join(""), TEXT, 1.4, 0.45, "3 5");
  k.glow(() => k.s(`M${at(1)} ${n(y - r(at(1)) - 5)}v${n(2 * r(at(1)) + 10)}`, hot(k.c, 0.5), 3), 4);
  k.dots(range(5).map((i) => [at(i), y - r(at(i)) - 9]), k.pick(4.5, 7), hot(k.c, 0.6));
  k.dots([0, 3, 4].map((i) => [at(i), y + r(at(i)) + 9]), k.pick(3.5, 6), CORAL);
  const tag = { anchor: "middle", weight: 700, size: 15 } as const;
  k.text(200, 150, "$7", { ...tag, fill: hot(k.c, 0.4) });
  k.text(420, 74, "$22", { ...tag, fill: hot(k.c, 0.4) });
  k.text(300, 448, "$23", { ...tag, fill: hot(CORAL, 0.35) });
  k.text(536, 356, "$0", { ...tag, fill: hot(CORAL, 0.35) });
  k.text(624, 52, "best cuts: $29", { anchor: "end", fill: hot(k.c, 0.5), weight: 700 });
  k.text(624, 448, "longest log first: $23", { anchor: "end", fill: hot(CORAL, 0.35) });
};

/** The boards inside one log, and the kiln that cannot dry them all. */
A["18"] = (k) => {
  const [x, y, R] = [300, 238, 186];
  k.halo(x, y, 290, WOOD, 0.24);
  k.b(ring(x, y, R, () => 0.4, 0.014), deep(BARK, 0.3), mix(BARK, INK, 0.2), 10);
  k.f(ring(x, y, R - 8, () => 0.4, 0.014), deep(WOOD, 0.13));
  let rings = "";
  for (let r = 16; r < R - 10; r += k.pick(11, 24)) rings += ring(x, y, r, k.rnd, 0.022, 6);
  k.s(rings, WOOD, 1, 0.3);
  // Half-width, top and height of each board, measured from the pith.
  const boards: [number, number, number, number][] = [];
  for (let i = 0; i < 5; i++) boards.push([-104, -73 + i * 30, 208, 26]);
  for (const s of [-1, 1]) {
    boards.push([-88, s < 0 ? -101 : 79, 176, 22], [-70, s < 0 ? -125 : 105, 140, 20], [-46, s < 0 ? -146 : 129, 92, 17]);
    boards.push([s < 0 ? -128 : 108, -58, 20, 116], [s < 0 ? -150 : 132, -38, 18, 76]);
  }
  const path = (b: [number, number, number, number]) => box(x + b[0], y + b[1], b[2], b[3]);
  k.b(boards.map(path).join(""), k.lin(x - 150, y - 150, x + 150, y + 150, [[0, mix(WOOD, INK, 0.45), 1], [1, mix(WOOD, INK, 0.72), 1]]), WOOD, 1.8);
  if (!k.t) k.s(boards.slice(0, 5).map(([bx, by, w, h]) => `M${x + bx + 8} ${y + by + h / 2}q${w / 4} ${n(k.jit(7))} ${w / 2 - 8} 0t${w / 2 - 8} 0`).join(""), WOOD, 1, 0.5);
  k.glow(() => k.b(path(boards[2]!), mix(WOOD, "#ffffff", 0.18), "#ffffff", 1.8), 7);
  // Bars to one scale. The saws make a little more than the kilns can take.
  const [base, u] = [404, 1.36];
  const bar = (bx: number, v: number, c: string) => k.f(box(bx, base - v * u, 38, v * u), k.lin(0, base - v * u, 0, base, [[0, c, 0.95], [1, c, 0.18]]));
  bar(524, 205, k.c);
  bar(584, 205, SKY);
  k.halo(543, base - 208 * u, 44, CORAL, 0.6);
  k.glow(() => k.f(box(524, base - 211.1 * u, 38, 6.1 * u), CORAL), 4);
  k.s(`M514 ${n(base - 205 * u)}H632`, TEXT, 1.6, 0.9, "5 5");
  k.text(543, base + 20, "saws", { anchor: "middle", size: 12 });
  k.text(603, base + 20, "kilns", { anchor: "middle", size: 12 });
  k.text(543, base - 211.1 * u - 10, "211.1", { anchor: "middle", weight: 700, fill: hot(CORAL, 0.4) });
  k.text(603, base - 205 * u - 10, "205", { anchor: "middle", weight: 700, fill: hot(SKY, 0.4) });
  k.text(630, base + 40, "million board feet a year", { anchor: "end", size: 12, fill: MUTED });
};

/** What a log is worth at the stump: the best mill price less the haul. The seams are where the best mill changes. */
A["19"] = (k) => {
  const mills: [number, number, number, string, string][] = [[0.3, 0.32, 1, WOOD, "sawmill"], [0.78, 0.26, 0.72, SKY, "pulp mill"], [0.64, 0.8, 0.8, VIOLET, "OSB mill"]];
  const best = (u: number, v: number) => {
    let top: [number, number] = [-9, 0];
    for (const [i, [mu, mv, price]] of mills.entries()) {
      const net = price - 1.7 * Math.hypot(u - mu, (v - mv) * 0.8);
      if (net > top[0]) top = [net, i];
    }
    return top;
  };
  const [rows, cols] = k.pick([17, 22], [11, 17]);
  const at = (u: number, v: number, z: number): P => [lerp(160, 100, v) + u * lerp(410, 510, v), lerp(172, 432, v) - Math.max(-0.1, z) * 142];
  k.halo(330, 190, 280, k.c, 0.16, 200);
  for (let j = 0; j < rows; j++) {
    // A line that passes close to a mill is moved to run through it, so the peak is drawn, not missed.
    const near = mills.find((m) => Math.abs(m[1] - j / (rows - 1)) < 0.5 / (rows - 1));
    const v = near ? near[1] : j / (rows - 1);
    const pts = range(cols).map((i) => {
      const peak = near && Math.abs(near[0] - i / (cols - 1)) <= 0.5 / (cols - 1);
      const u = peak ? near[0] : i / (cols - 1);
      const [z, m] = best(u, v);
      return { p: at(u, v, z), m };
    });
    const last = pts.at(-1)!.p;
    k.f(`${poly(pts.map((e) => e.p))}L${n(last[0])} ${n(last[1] + 60)}L${n(pts[0]!.p[0])} ${n(pts[0]!.p[1] + 60)}z`, k.lin(90, 0, 200, 0, [[0, INK, 0], [1, "#08100b", 1]]));
    for (let i = 0; i < pts.length - 1; ) {
      let e = i + 1;
      while (e < pts.length - 1 && pts[e]!.m === pts[i]!.m) e++;
      k.s(poly(pts.slice(i, e + 1).map((q) => q.p)), i ? mills[pts[i]!.m]![3] : k.lin(90, 0, 250, 0, [[0, mills[pts[i]!.m]![3], 0], [1, mills[pts[i]!.m]![3], 1]]), 1.5, lerp(0.5, 1, v));
      i = e;
    }
  }
  for (const [i, [u, v, z, c, name]] of mills.entries()) {
    const [x, y] = at(u, v, z);
    k.halo(x, y, 52, c, 0.6);
    k.glow(() => {
      k.s(`M${n(x)} ${n(y)}v-26`, hot(c, 0.4), 2);
      k.dots([[x, y - 28]], k.pick(5.5, 9), hot(c, 0.5));
    }, 5);
    k.text(x + (i === 1 ? 10 : 12), y - 30, name, { fill: hot(c, 0.4) });
  }
  k.text(620, 466, "best price, less the haul", { anchor: "end", size: 12, fill: MUTED });
};

/** Discounting as perspective: at 5% real, each rotation looks about a quarter the size of the one before it. */
A["20"] = (k) => {
  const [vx, vy] = [548, 158];
  const near: P = [262, 440];
  const s = (year: number) => 1.05 ** -(year - 28);
  const on = (px: number, py: number, t: number): P => [vx + (px - vx) * t, vy + (py - vy) * t];
  k.halo(vx, vy, 240, WOOD, 0.42);
  // One line on the ground for every year ahead; they crowd together at the horizon.
  let years = "";
  let decades = "";
  for (let y = 25; y < k.pick(100, 80); y += k.pick(1, 3)) {
    const t = s(y);
    const d = `M${n(vx - 560 * t)} ${n(vy + (near[1] - vy) * t)}H${n(Math.min(640, vx + 420 * t))}`;
    if (y % 28 === 0) decades += d;
    else years += d;
  }
  k.fade(() => {
    k.s(years, k.c, 1, 0.3);
    k.s(decades, k.c, 1.6, 0.6);
    k.s([-620, -470, -200, -60, 60, 200, 420].map((x) => line(vx, vy, vx + x, vy + 300)).join(""), k.c, 1, 0.35);
  }, 400, 330, 340, 230);
  const trees = [28, 56, 84, 112].map((y): Tree => ({ x: on(...near, s(y))[0], y: on(...near, s(y))[1], h: 372 * s(y) }));
  const [first, ...rest] = trees;
  k.pines(rest.reverse(), LEAF, { lit: 0.3 });
  k.f(disc(first!.x, first!.y, 74, 9), INK, 0.6);
  k.pines([first!], LEAF, { lit: 0.2, tiers: k.pick(8, 6) });
  k.glow(() => {
    k.dots([[vx, vy]], k.pick(4.5, 8), "#ffffff");
    k.s(`M${vx - 46} ${vy}h92M${vx} ${vy - 26}v52`, hot(WOOD, 0.3), 1.4, 0.8);
  }, 8);
  k.text(first!.x + 24, first!.y - 26, "year 28", { fill: hot(k.c, 0.4) });
  k.text(trees[1]!.x + 16, trees[1]!.y + 7, "56", { fill: hot(k.c, 0.4) });
  k.text(vx + 4, vy + 34, "84, 112 ...", { size: 11.5, fill: SOFT });
  k.text(620, 468, "5% real, every later rotation counted", { anchor: "end", size: 12, fill: MUTED });
};

/** A storm crosses the parcels. Damage falls away from the track. */
A["21"] = (k) => {
  const at = plane(338, 180, 250, 122);
  const track: P[] = [[0.02, 0.98], [0.2, 0.84], [0.36, 0.64], [0.48, 0.45], [0.66, 0.3], [0.86, 0.22]];
  const fine = range(60).map((i): P => {
    const t = (i / 59) * (track.length - 1);
    const j = Math.min(track.length - 2, Math.floor(t));
    return [lerp(track[j]![0], track[j + 1]![0], t - j), lerp(track[j]![1], track[j + 1]![1], t - j)];
  });
  const cells = k.pick(12, 8);
  const hurt = [CORAL, BARK, WOOD, LEAF, LEAF].map((c, i) => ({ c, a: [0.95, 0.8, 0.6, 0.34, 0.16][i]!, d: "" }));
  for (let j = 0; j < cells; j++)
    for (let i = 0; i < cells; i++) {
      const [u, v] = [(i + 0.5) / cells, (j + 0.5) / cells];
      const gap = Math.min(...fine.map(([a, b]) => Math.hypot(a - u, b - v))) + k.jit(0.025);
      const m = 0.42 / cells;
      hurt[gap < 0.06 ? 0 : gap < 0.13 ? 1 : gap < 0.22 ? 2 : gap < 0.36 ? 3 : 4]!.d += poly([at(u - m, v - m), at(u + m, v - m), at(u + m, v + m), at(u - m, v + m)], true);
    }
  k.halo(360, 300, 300, k.c, 0.14, 150);
  k.fade(() => {
    for (const h of hurt) if (h.d) k.f(h.d, h.c, h.a);
  }, 390, 300, 330, 200);
  const path = track.map(([u, v]) => at(u, v));
  const [ex, ey] = path.at(-1)!;
  const eye: P = [ex - 4, ey - 118];
  k.s(curve(path), TEXT, 1.8, 0.85, "2 8");
  k.dots(path.slice(0, -1), k.pick(3.4, 6), TEXT);
  k.f(poly([[eye[0] - 60, eye[1] + 12], [eye[0] + 60, eye[1] + 12], [ex + 16, ey], [ex - 16, ey]], true), k.lin(0, eye[1], 0, ey, [[0, SKY, 0.42], [1, SKY, 0.04]]));
  // The storm: spiral arms, flattened to the same tilt as the ground.
  const arm = (turn: number, r0: number, r1v: number, sweep: number) => curve(range(9).map((i): P => {
    const t = i / 8;
    const a = turn + sweep * t;
    const r = r0 * (r1v / r0) ** t;
    return [eye[0] + r * Math.cos(a), eye[1] + r * 0.5 * Math.sin(a)];
  }));
  k.halo(eye[0], eye[1], 170, SKY, 0.55, 90);
  k.glow(() => {
    k.band(range(4).map((i) => arm((i * TAU) / 4, 18, 128, 2.9)).join(""), k.radial(eye[0], eye[1], 140, [[0, "#ffffff", 0.95], [0.5, SKY, 0.8], [1, SKY, 0]]), k.pick(7, 9));
    k.s(range(4).map((i) => arm((i * TAU) / 4 + 0.6, 24, 118, 2.7)).join(""), k.radial(eye[0], eye[1], 130, [[0, "#ffffff", 0.9], [0.6, SKY, 0.6], [1, SKY, 0]]), 1.6);
    k.b(disc(eye[0], eye[1], 13, 7), INK, "#ffffff", 2);
  }, 6);
  k.text(196, 60, "a 1% storm, 30 years:", { fill: SOFT, anchor: "start" });
  k.text(196, 79, "74% of runs never see it", { fill: MUTED, size: 12 });
};

/** Carbon as counted tons. What stands above the baseline is the claim; a loss comes back out of it. */
A["22"] = (k) => {
  const [x0, y0, cols] = [128, 372, k.pick(31, 21)];
  const at = (year: number) => x0 + (year / 120) * 490;
  const step = k.pick(13.4, 19.5);
  const stock = (yr: number) => {
    const grown = 7 + 15 * (1 - Math.exp(-yr / 26));
    return yr < 72 ? grown : grown - 9.5 * Math.exp(-(yr - 72) / 20);
  };
  const scale = k.pick(1, 0.69);
  const base = Math.round(7 * scale);
  const [low, high, lost]: P[][] = [[], [], []];
  for (let i = 0; i < cols; i++) {
    const yr = (i / (cols - 1)) * 120;
    const [now, was] = [Math.round(stock(yr) * scale), Math.round((7 + 15 * (1 - Math.exp(-yr / 26))) * scale)];
    for (let j = 0; j < was; j++) (j >= now ? lost! : j < base ? low! : high!).push([at(yr), y0 - 10 - j * step]);
  }
  k.halo(at(66), 200, 260, k.c, 0.22);
  k.dots(low!, k.pick(4, 6.4), mix(k.c, INK, 0.62));
  k.glow(() => k.dots(high!, k.pick(4.6, 7), k.c), 4);
  k.dots(lost!, k.pick(4.6, 7), CORAL, 0.95);
  k.dots(lost!, k.pick(3.1, 4), INK);
  const by = y0 - 10 - base * step + step / 2;
  k.s(`M${x0 - 18} ${n(by)}H632`, TEXT, 1.8, 0.9, "7 6");
  k.ground(y0 + 2, 80, 640, k.c, 0.7);
  const [a, b, ty] = [at(20), at(120), 412];
  k.s(`M${n(a)} ${ty}H${n(b)}M${n(a)} ${ty - 8}v16M${n(b)} ${ty - 8}v16`, WOOD, 2.6);
  k.dots([[a, ty]], k.pick(5, 8), hot(WOOD, 0.4));
  k.text(a, ty + 28, "issued, year 20", { anchor: "middle", fill: hot(WOOD, 0.35), size: 12 });
  k.text(b, ty + 28, "watched to year 120", { anchor: "end", fill: hot(WOOD, 0.35), size: 12 });
  k.text(x0 - 24, by + 4, "baseline", { size: 12, anchor: "end" });
  k.text(at(76), 46, "a loss, repaid", { fill: hot(CORAL, 0.35), size: 12 });
};

/** A stream, the trees that must stay beside it, and records that each carry their own state. */
A["23"] = (k) => {
  const bed: P[] = [[250, -20], [286, 40], [262, 104], [330, 168], [300, 238], [368, 296], [346, 366], [420, 424], [420, 500]];
  const fine: P[] = [];
  for (let i = 0; i < bed.length - 1; i++) for (let j = 0; j < 6; j++) fine.push([lerp(bed[i]![0], bed[i + 1]![0], j / 6), lerp(bed[i]![1], bed[i + 1]![1], j / 6)]);
  const away = (p: P) => Math.min(...fine.map((q) => Math.hypot(p[0] - q[0], p[1] - q[1])));
  const d = curve(bed);
  k.halo(330, 230, 280, SKY, 0.14);
  // Planted rows on the left bank, a cut block on the right.
  const [rows, stumps, big, small]: P[][] = [[], [], [], []];
  const gap = k.pick(24, 40);
  for (let y = 14; y < 474; y += gap * 0.8)
    for (let x = 96; x < 632; x += gap) {
      const p: P = [x + y * 0.22 - 40, y];
      if (p[0] > 632 || away(p) < 62) continue;
      if (p[0] < fine.reduce((a, q) => (Math.abs(q[1] - y) < Math.abs(a[1] - y) ? q : a))[0]) rows!.push(p);
      else if (p[0] < 604 && y > 40 && y < 436) stumps!.push(p);
    }
  k.fade(() => k.dots(rows!, k.pick(5, 7.5), mix(LEAF, INK, 0.52)), 330, 240, 320, 300);
  k.dots(stumps!, k.pick(2.6, 4), BARK, 0.75);
  k.dots(stumps!, k.pick(1, 0), INK);
  k.band(d, deep(LEAF, 0.2), 118);
  for (let i = 0; i < 900 && big!.length + small!.length < k.pick(120, 46); i++) {
    const p: P = [180 + k.rnd() * 330, k.rnd() * 480];
    const r = away(p);
    if (r < 21 || r > 52 || [...big!, ...small!].some((q) => Math.hypot(p[0] - q[0], p[1] - q[1]) < k.pick(14.5, 22))) continue;
    (k.rnd() < 0.5 ? big! : small!).push(p);
  }
  k.dots(big!, k.pick(9, 14), mix(LEAF, INK, 0.3));
  k.dots(small!, k.pick(7, 10), mix(LEAF, INK, 0.12));
  k.dots(big!.map(([x, y]) => [x - 2.4, y - 2.8]), k.pick(3.6, 5), hot(LEAF, 0.25));
  k.dots(small!.map(([x, y]) => [x - 1.8, y - 2]), k.pick(2.6, 3.6), hot(LEAF, 0.25));
  k.glow(() => k.band(d, SKY, 13), 8);
  k.band(d, hot(SKY, 0.6), 3.5);
  const pins: [string, string, number, number][] = [["Current", LEAF, 440, 74], ["Stale", WOOD, 486, 172], ["Missing", SOFT, 512, 270], ["Conflicted", CORAL, 520, 368]];
  for (const [i, [name, c, x, y]] of pins.entries()) {
    k.halo(x, y - 24, 40, c, 0.35);
    k.b(`M${x} ${y}c-6 -13 -17 -18 -17 -30a17 17 0 0 1 34 0c0 12 -11 17 -17 30z`, deep(c, 0.42), hot(c, 0.2), 2.2);
    const m = `M${x - 6} ${y - 30}`;
    k.s([`${m}l4 5l8 -9`, `M${x} ${y - 38}v8l5 4`, `M${x - 6} ${y - 30}h12`, `M${x - 6} ${y - 34}h12M${x + 6} ${y - 27}h-12`][i]!, "#ffffff", 2.2);
    k.text(x + 24, y - 25, name, { fill: hot(c, 0.4) });
  }
  k.text(606, 466, "the buffer stays", { anchor: "end", size: 12, fill: MUTED });
};

/** One load on the road, weighed four times on the way to being paid for. */
A["24"] = (k) => {
  const g = 398;
  k.halo(360, 300, 300, k.c, 0.16, 160);
  k.halo(600, 352, 90, WOOD, 0.5, 50);
  k.f(poly([[572, 342], [640, 322], [640, 392], [572, 354]], true), k.lin(572, 0, 640, 0, [[0, "#fff3c9", 0.75], [1, WOOD, 0.02]]));
  // The load, four tiers of logs between the stakes.
  const tiers = [[142, 446, 330], [150, 440, 308], [146, 443, 286], [158, 430, 264], [170, 420, 243]];
  for (const [i, [a, b, y]] of tiers.entries()) {
    const c = mix(WOOD, BARK, (i * 0.37) % 1);
    k.band(`M${a} ${y}H${b}`, mix(c, INK, 0.35), 20);
    k.band(`M${a! + 4} ${y! - 4}H${b! - 6}`, mix(c, INK, 0.08), 7);
    if (!k.t) k.s(`M${a! + 40 + i * 17} ${y! + 4}h${50 + i * 9}M${a! + 160 - i * 9} ${y! + 2}h64`, INK, 1.2, 0.45);
    k.b(disc(a!, y!, 6, 10), deep(WOOD, 0.62), hot(WOOD, 0.35), 1.6);
  }
  k.s("M186 350V232M292 350V232M398 350V232", SOFT, 4);
  k.b("M136 346H452V360H136z", deep(SOFT, 0.22), SOFT, 1.8);
  // The cab.
  k.glow(() => {
    k.b(`M460 ${g - 26}V262q0 -12 12 -12h44q9 0 13 9l17 47l24 7q9 3 9 12v${g - 26 - 325}z`, k.lin(0, 250, 0, g, [[0, mix(k.c, INK, 0.35), 1], [1, deep(k.c, 0.2), 1]]), hot(k.c, 0.2), 2.4);
  }, 4);
  k.b("M486 270h28l14 38h-42z", deep(SKY, 0.5), hot(SKY, 0.35), 1.8);
  k.s("M474 316V366M548 322l25 6M452 366H574M456 250V214q0 -8 -7 -8", hot(k.c, 0.2), 2);
  const wheels = [186, 232, 396, 442, 546];
  for (const x of wheels) k.b(disc(x, g - 24, 23), "#0b100d", SOFT, 3);
  k.s(wheels.map((x) => disc(x, g - 24, 9)).join(""), SOFT, 1.8);
  k.ground(g, 70, 640, k.c, 0.9);
  k.s(`M120 ${g + 17}h26M210 ${g + 17}h26M300 ${g + 17}h26M390 ${g + 17}h26M480 ${g + 17}h26`, SOFT, 2, 0.35);
  // Four records of the same load. Each is an estimate until the last one is reconciled.
  const steps: [string, number, number, string][] = [["cruise", 34, 6, SKY], ["scale", 20, -9, VIOLET], ["mill", 12, 5, WOOD], ["settlement", 5, 0, LEAF]];
  const [ty, tx] = [118, (i: number) => 178 + i * 122];
  k.s(`M${tx(0) - 30} ${ty}H${tx(3) + 34}`, SOFT, 1.2, 0.4, "3 6");
  k.s(curve(steps.map(([, , off], i): P => [tx(i), ty + off])), k.lin(tx(0), 0, tx(3), 0, [[0, SKY, 0.5], [1, LEAF, 1]]), 2);
  for (const [i, [name, e, off, c]] of steps.entries()) {
    const x = tx(i);
    k.s(`M${x} ${ty + off - e}v${2 * e}M${x - 7} ${ty + off - e}h14M${x - 7} ${ty + off + e}h14`, c, 2.2);
    k.dots([[x, ty + off]], k.pick(i === 3 ? 8 : 5.5, 8), hot(c, 0.4));
    k.text(x, 62, name, { anchor: "middle", fill: hot(c, 0.35) });
  }
  k.text(620, 452, "66 loads a workday", { anchor: "end", weight: 700, fill: hot(k.c, 0.4) });
};

/** The timber account as a log deck: 42 logs of a thousand tons, eight of them cut and expensed. */
A["25"] = (k) => {
  const r = 25.5;
  const [x0, base] = [330, 418];
  const logs: P[] = [];
  for (let row = 0; row < 7; row++) {
    const many = 9 - row;
    for (let i = 0; i < many; i++) logs.push([x0 + (i - (many - 1) / 2) * r * 2, base - r - 3 - row * r * 1.735]);
  }
  const cut = new Set([41, 40, 39, 38, 37, 34, 33, 29]);
  k.halo(x0, 320, 300, WOOD, 0.2, 190);
  const kept = logs.filter((_, i) => !cut.has(i));
  const gone = logs.filter((_, i) => cut.has(i));
  k.b(kept.map(([x, y]) => disc(x, y, r - 2)).join(""), k.radial(x0 - 40, 300, 260, [[0, mix(WOOD, INK, 0.5), 1], [1, mix(WOOD, INK, 0.76), 1]]), BARK, 2.6);
  k.s(kept.map(([x, y]) => disc(x + 1, y - 1, 16.5) + (k.t ? "" : disc(x + 1.5, y - 1.5, 10.5))).join(""), WOOD, 1.2, 0.75);
  k.dots(kept.map(([x, y]) => [x + 2, y - 2]), k.pick(2.6, 4), hot(WOOD, 0.4));
  k.s(gone.map(([x, y]) => disc(x, y, r - 3)).join(""), CORAL, 1.8, 0.95, "4 5");
  // One that is leaving.
  const [fx, fy] = [520, 118];
  k.s(`M${n(gone.at(-1)![0] + 30)} ${n(gone.at(-1)![1] - 22)}Q440 40 ${fx - 40} ${fy - 14}`, CORAL, 2, 0.8, "3 6");
  k.halo(fx, fy, 90, CORAL, 0.5);
  k.glow(() => {
    k.b(disc(fx, fy, 31), deep(CORAL, 0.45), hot(CORAL, 0.2), 3.4);
    k.s(disc(fx + 1, fy - 1, 21) + disc(fx + 2, fy - 2, 12), hot(CORAL, 0.3), 1.6);
  }, 6);
  k.ground(base, 70, 620, WOOD, 0.8);
  k.text(fx, fy + 54, "8,000 t cut", { anchor: "middle", fill: hot(CORAL, 0.35) });
  k.text(fx, fy + 73, "$114,285.71", { anchor: "middle", weight: 700, fill: TEXT, size: 15 });
  k.text(x0, 446, "34,000 t left, carried at $485,714.29", { anchor: "middle" });
  k.text(x0, 465, "one log = 1,000 t", { anchor: "middle", size: 12, fill: MUTED });
};

/** One decision card: every option against every draw, a loss limit, and a line for a person to sign. */
A["26"] = (k) => {
  const [x, y, w, h] = [204, 58, 390, 372];
  k.halo(x + w / 2, y + 160, 300, k.c, 0.2);
  const card = (dx: number, dy: number, a: number) => k.b(`M${x + dx + 12} ${y + dy}h${w - 24}q12 0 12 12v${h - 24}q0 12 -12 12h${24 - w}q-12 0 -12 -12v${24 - h}q0 -12 12 -12z`, deep(k.c, a), k.c, 1.6);
  k.group('opacity=".45"', () => card(-44, -30, 0.05));
  k.group('opacity=".7"', () => card(-22, -15, 0.07));
  card(0, 0, 0.1);
  const [cx, cy, sx, sy] = [x + 56, y + 262, 92, 20];
  const at = (i: number, v: number): P => [cx + i * sx, cy - v * sy];
  k.s(range(k.pick(6, 3)).map((i) => `M${cx - 16} ${cy - i * k.pick(2, 5) * sy}H${cx + 3 * sx + 16}`).join(""), SOFT, 1, 0.16);
  k.s(range(4).map((i) => `M${cx + i * sx} ${cy}V${cy - 10 * sy}`).join(""), SOFT, 1, 0.25);
  const options: [string, number[], string][] = [["B", [9, 5, 6, 0], CORAL], ["A", [2, 10, 5, 6], WOOD], ["C", [3, 6, 6, 6], k.c]];
  // Below the dashed line the option does worse than leaving the stand alone.
  k.f(box(cx - 16, cy - 5 * sy, 3 * sx + 32, 5 * sy), CORAL, 0.09);
  k.s(`M${cx - 16} ${cy - 5 * sy}H${cx + 3 * sx + 16}`, TEXT, 1.8, 0.9, "6 6");
  for (const [name, v, c] of options) {
    const pts = v.map((q, i) => at(i, q));
    const draw = () => {
      k.s(poly(pts), name === "C" ? hot(c, 0.25) : c, name === "C" ? 4 : 1.8, name === "C" ? 1 : 0.85);
      k.dots(pts, k.pick(name === "C" ? 6.5 : 4, name === "C" ? 9 : 6), name === "C" ? hot(c, 0.6) : c);
    };
    if (name === "C") k.glow(draw, 6);
    else draw();
    const e = pts.at(-1)!;
    k.text(e[0] + 14, e[1] + (name === "A" ? -8 : name === "C" ? 14 : 5), name, { weight: 700, fill: hot(c, 0.35), size: 14 });
  }
  k.text(cx - 16, y + 34, "four draws, one limit on loss", { fill: TEXT });
  k.text(cx - 14, cy - 5 * sy - 8, "do nothing", { size: 11.5, fill: SOFT });
  k.s(`M${x} ${y + 286}H${x + w}`, k.c, 1.2, 0.5);
  k.s(`M${x + 40} ${y + 346}H${x + 236}`, SOFT, 1.4, 0.7);
  k.glow(() => k.s(`M${x + 52} ${y + 338}c14 -30 24 -34 22 -14s-10 20 2 4s14 -18 14 -2s10 8 18 -4s10 -4 12 4s14 2 26 -8s20 6 40 -4`, hot(k.c, 0.4), 2.4), 4);
  k.b(disc(x + w - 58, y + 330, 25), deep(k.c, 0.4), hot(k.c, 0.2), 2.2);
  k.s(`M${x + w - 69} ${y + 331}l8 9l15 -17`, "#ffffff", 3.2);
  k.text(x + 40, y + 362, "a person signs", { size: 11.5, fill: MUTED });
  k.text(624, 466, "a loss limit of 1.0 picks C", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Part IV: the gym, authority and the surface ---------- */
/** Sealed worlds in pairs, one per policy. Each look at the result spends a smaller share of alpha. */
A["27"] = (k) => {
  const at = isometric(346, 46, 33);
  k.halo(420, 190, 260, k.c, 0.22);
  const [ni, nj, lit] = [4, 4, 9];
  for (let j = 0; j < nj; j++)
    for (let i = 0; i < ni; i++) {
      const on = j * ni + i === lit;
      const [x, y] = [i * 2.5, j * 1.7];
      const cubes = [cuboid(at, x, y, 0, 0.92, 0.92, 0.92), cuboid(at, x + 1.04, y, 0, 0.92, 0.92, 0.92)];
      if (!on) {
        k.b(cubes.map((c) => c.left + c.right).join(""), deep(k.c, 0.13), mix(k.c, INK, 0.5), 1.2);
        k.b(cubes.map((c) => c.top).join(""), deep(k.c, 0.22), mix(k.c, INK, 0.35), 1.2);
        continue;
      }
      const [hx, hy] = at(x + 1, y + 0.5, 0.6);
      k.halo(hx, hy, 130, k.c, 0.75);
      k.glow(() => {
        for (const [q, c] of [WOOD, LEAF].entries()) {
          k.b(cubes[q]!.left, mix(c, INK, 0.45), hot(c, 0.4), 1.6);
          k.b(cubes[q]!.right, mix(c, INK, 0.62), hot(c, 0.4), 1.6);
          k.b(cubes[q]!.top, mix(c, INK, 0.12), hot(c, 0.5), 1.8);
        }
      }, 6);
      const tip = [0.46, 1.5].map((u, q): P => at(x + u, y + 0.46, q ? 3.1 : 2.3));
      k.s(tip.map((p, q) => line(...at(x + [0.46, 1.5][q]!, y + 0.46, 0.95), ...p)).join(""), TEXT, 1.4, 0.8, "3 5");
      k.dots([tip[0]!], k.pick(6, 8), WOOD);
      k.glow(() => k.dots([tip[1]!], k.pick(8, 10), hot(LEAF, 0.2)), 5);
      k.text(tip[0]![0] - 13, tip[0]![1] + 5, "baseline", { anchor: "end", size: 12, fill: hot(WOOD, 0.4) });
      k.text(tip[1]![0] + 14, tip[1]![1] + 5, "candidate", { size: 12, fill: hot(LEAF, 0.4) });
    }
  // The whole bar is alpha. The shares 1/2, 1/6, 1/12, 1/20 ... add up to it and never past it.
  const [bx, by, bw] = [172, 398, 432];
  let x = bx;
  for (let i = 1; i <= k.pick(9, 6); i++) {
    const w = bw / (i * (i + 1));
    k.f(box(x + 1.5, by, Math.max(1.5, w - 3), 24), hot(k.c, 0.1), 0.95 / i ** 0.55);
    if (i < 4) k.text(x + w / 2, by + 44, `\u03b1/${i * (i + 1)}`, { anchor: "middle", fill: hot(k.c, 0.4) });
    x += w;
  }
  k.s(box(bx - 3, by - 5, bw + 6, 34), k.c, 1.4, 0.7);
  k.text(bx, by - 15, "one error budget, spent in shrinking shares", { size: 12, fill: MUTED });
};

/** Five rungs of authority. Each is earned, and one breach takes it back. */
A["28"] = (k) => {
  const [tx, tw] = [474, 92];
  // The trunk the ladder leans on.
  k.halo(400, 200, 280, k.c, 0.2);
  k.f(`M${tx - 40} 0C${tx - 38} 190 ${tx - 46} 380 ${tx - 82} 480H${tx + tw + 44}C${tx + tw + 6} 380 ${tx + tw} 190 ${tx + tw - 8} 0z`, k.lin(tx - 60, 0, tx + tw + 20, 0, [[0, mix(BARK, INK, 0.52), 1], [0.45, mix(BARK, INK, 0.74), 1], [1, deep(BARK, 0.08), 1]]));
  let bark = "";
  for (let i = 0; i < k.pick(46, 15); i++) {
    const [u, y] = [k.rnd(), k.rnd() * 440];
    const x = lerp(tx - 36, tx + tw - 8, u) + (y / 480) ** 4 * (u - 0.5) * 60;
    bark += `M${n(x)} ${n(y)}q${n(k.jit(5))} ${n(9 + k.rnd() * 10)} ${n(k.jit(3))} ${n(24 + k.rnd() * 26)}`;
  }
  k.s(bark, BARK, 1.4, 0.4);
  k.s(`M${tx - 40} 0C${tx - 38} 190 ${tx - 46} 380 ${tx - 82} 480`, BARK, 2, 0.8);
  k.ground(462, 90, 470, k.c, 0.5);
  const rail = (s: number, y: number): P => [lerp(262, 424, (462 - y) / 440) + s * lerp(38, 30, (462 - y) / 440), y];
  const steps: [string, string][] = [["L0", "Sim"], ["L1", "Shadow"], ["L2", "Pilot"], ["L3", "Mandate"], ["L4", "Delegate"]];
  const c = (i: number) => mix(LEAF, k.c, i / 4);
  k.glow(() => k.band([-1, 1].map((s) => line(...rail(s, 462), ...rail(s, 30))).join(""), k.lin(0, 462, 0, 30, [[0, hot(LEAF, 0.1), 1], [1, hot(k.c, 0.3), 1]]), k.pick(6, 9)), 6);
  for (const [i, [level, name]] of steps.entries()) {
    const y = 404 - i * 82;
    k.band(line(...rail(-1, y), ...rail(1, y)), hot(c(i), 0.35), k.pick(8, 12));
    const [lx] = rail(-1, y);
    k.text(lx - 20, y + 5, name, { anchor: "end", fill: SOFT });
    k.text(lx - 92, y + 5, level, { anchor: "end", weight: 700, size: 15, fill: hot(c(i), 0.35) });
  }
  const [a, b] = [rail(1, 158), rail(1, 404)];
  const fall = `M${n(a[0] + 12)} ${a[1]}C${n(a[0] + 104)} 210 ${n(b[0] + 122)} 360 ${n(b[0] + 18)} ${b[1]}`;
  k.halo(a[0] + 40, 285, 90, CORAL, 0.35, 150);
  k.s(fall, CORAL, 2.6, 1, "8 7");
  k.f(poly([[b[0] + 8, b[1] + 3], [b[0] + 25, b[1] - 11], [b[0] + 28, b[1] + 8]], true), CORAL);
  k.text(a[0] + 88, 270, "a breach", { fill: hot(CORAL, 0.4) });
  k.text(a[0] + 88, 288, "revokes it", { fill: hot(CORAL, 0.4) });
};

/** A refusal comes back in an envelope a program can open: the code, the reason, the repair. */
A["29"] = (k) => {
  const [x, y, w, h] = [218, 232, 372, 214];
  k.halo(404, 250, 290, k.c, 0.24);
  // The command that was sent.
  k.b("M212 26h384q9 0 9 9v24q0 9 -9 9H212q-9 0 -9 -9V35q0 -9 9 -9z", deep(k.c, 0.12), mix(k.c, INK, 0.35), 1.4);
  k.s("M218 41l6 6l-6 6", LEAF, 2.2);
  k.text(234, 51.5, "fforest effect execute --json", { fill: TEXT });
  if (k.t) k.s("M236 47H500", TEXT, 2, 0.7);
  // Back of the envelope, the letter, then the front pocket.
  k.b(poly([[x, y], [x + w / 2, 108], [x + w, y], [x + w, y + h], [x, y + h]], true), deep(k.c, 0.2), k.c, 1.8);
  const [lx, ly, lw] = [238, 94, 332];
  k.glow(() => k.b(`M${lx + 8} ${ly}h${lw - 16}q8 0 8 8v292h${-lw}V${ly + 8}q0 -8 8 -8z`, "#10160f", hot(k.c, 0.45), 2), 6);
  const rows: [string, string, string][] = [["status", "refused", CORAL], ["exit", "7", CORAL], ["world", "sim", SKY], ["code", "FFOREST-REF-305", CORAL], ["fix_cmd", "effect request-authority", LEAF], ["next_actions", "[ ... ]", SOFT]];
  for (const [i, [key, v, c]] of rows.entries()) {
    const ry = ly + 32 + i * 24;
    if (k.t) {
      if (i < 5) k.s(`M${lx + 24} ${ry - 2}h${[60, 40, 50, 46, 62][i]}`, MUTED, 3, 0.7);
      if (i < 5) k.s(`M${lx + 112} ${ry - 2}h${[90, 26, 54, 130, 160][i]}`, c, 3.4);
    } else {
      k.text(lx + 22, ry, key, { fill: MUTED, size: 12.5 });
      k.text(lx + 126, ry, v, { fill: hot(c, 0.3), size: 12.5, weight: i === 3 ? 700 : 0 });
    }
  }
  k.b(`M${x} ${y}L${x + w / 2} ${y + 122}L${x + w} ${y}V${y + h - 10}q0 10 -10 10H${x + 10}q-10 0 -10 -10z`, k.lin(0, y, 0, y + h, [[0, deep(k.c, 0.34), 1], [1, deep(k.c, 0.2), 1]]), k.c, 2.2);
  k.s(`M${x + 6} ${y + h - 5}L${x + w * 0.4} ${y + 98}M${x + w - 6} ${y + h - 5}L${x + w * 0.6} ${y + 98}`, k.c, 1.4, 0.55);
  k.halo(x + w / 2, y + 128, 56, CORAL, 0.6);
  k.glow(() => k.b(disc(x + w / 2, y + 128, 27), mix(CORAL, INK, 0.45), hot(CORAL, 0.25), 2.4), 5);
  k.text(x + w / 2, y + 137, "7", { size: 26, sans: true, weight: 700, anchor: "middle", fill: "#ffffff", keep: true });
};

/* ---------- Part V: engineering ---------- */
/** Each closure is an island with its own pinned runtime. Only frozen formats cross the water. */
A["30"] = (k) => {
  const hexagon = (x: number, y: number, r: number) => range(6).map((i): P => polar(0, 0, r, (i / 6) * TAU)).map(([dx, dy]): P => [x + dx, y + dy * 0.56]);
  const main: P = [374, 236];
  const isles: [string, string, number, number, string, string][] = [
    ["ingest", "0.6.2", 186, 118, SKY, "FMT-LB-1"], ["worker-fsim", "0.6.2", 546, 118, LEAF, "FMT-SURF-1"], ["mcp", "0.6.2", 190, 360, VIOLET, "FMT-ENV-1"], ["fa", "0.5.0", 546, 360, WOOD, "FMT-FAINTENT-1"],
  ];
  const island = (x: number, y: number, r: number, c: string, focal = false) => {
    const top = hexagon(x, y, r);
    k.s([1.16, 1.32].map((q) => poly(hexagon(x, y + 14, r * q), true)).join(""), SKY, 1, 0.22);
    const depth = focal ? 26 : 16;
    k.b(poly([top[3]!, top[2]!, top[1]!, top[0]!, [top[0]![0], top[0]![1] + depth], [top[1]![0], top[1]![1] + depth], [top[2]![0], top[2]![1] + depth], [top[3]![0], top[3]![1] + depth]], true), deep(c, 0.2), mix(c, INK, 0.35), 1.4);
    const draw = () => k.b(poly(top, true), deep(c, focal ? 0.4 : 0.3), hot(c, focal ? 0.35 : 0.05), focal ? 2.6 : 1.8);
    if (focal) k.glow(draw, 8);
    else draw();
  };
  k.halo(...main, 280, k.c, 0.2, 190);
  for (const [, , x, y, c, bridge] of isles) {
    const d = line(x, y + 4, main[0], main[1] + 4);
    k.band(d, INK, 13);
    k.s(d, hot(c, 0.2), 6);
    k.band(d, INK, k.pick(3, 5));
    k.text(x, y < main[1] ? y - 58 : y + 78, bridge, { size: 12, anchor: "middle", fill: hot(c, 0.4) });
  }
  // A pin stands on every island: that closure's one runtime version.
  const pin = (x: number, y: number, c: string, s: number) => {
    k.s(`M${n(x)} ${n(y)}V${n(y - 22 * s)}`, SOFT, 2);
    k.b(disc(x, y - 27 * s, 6.5 * s), c, hot(c, 0.5), 1.4);
  };
  island(...main, 118, k.c, true);
  pin(main[0], main[1] - 14, k.c, 1.7);
  k.text(main[0], main[1] + 14, "main", { anchor: "middle", weight: 700, size: 17, fill: TEXT });
  k.text(main[0], main[1] + 33, "asupersync 0.7.0", { anchor: "middle", size: 12 });
  for (const [name, v, x, y, c] of isles) {
    island(x, y, 66, c);
    pin(x, y - 8, c, 1);
    k.text(x, y + 9, name, { anchor: "middle", weight: 700, fill: TEXT, size: 12 });
    k.text(x, y + 24, v, { anchor: "middle", size: 11.5 });
  }
};

/** The crate layers as a tree of plates. Imports may only point down. */
A["31"] = (k) => {
  const layers: [string, string, string][] = [["S0", "core", BARK], ["K0", "epistemic", WOOD], ["K1", "forest", LEAF], ["K2", "market", LEAF], ["K3", "schedule", LEAF], ["K4", "value, gym", LIFE], ["S1", "runtime", SKY], ["E", "orchestration", VIOLET], ["U", "surface", CORAL]];
  const x = 352;
  const y = (i: number) => 418 - i * 45;
  const wide = (i: number) => 196 - i * 19.5;
  k.halo(x, 250, 290, k.c, 0.18);
  k.ground(452, 90, 620, k.c, 0.5);
  k.band(`M${x} 452V40`, mix(BARK, INK, 0.35), k.pick(13, 17));
  const plate = (i: number) => {
    const [r, c, top] = [wide(i), layers[i]![2], y(i)];
    const ry = r * 0.2;
    k.b(`M${x - r} ${top}v11a${n(r)} ${n(ry)} 0 0 0 ${n(2 * r)} 0v-11z`, deep(c, 0.26), mix(c, INK, 0.3), 1.4);
    k.b(disc(x, top, r, ry), deep(c, i ? 0.34 : 0.5), hot(c, i ? 0.1 : 0.4), i ? 1.8 : 2.8);
    // Each layer stands on the ones beneath it.
    if (i < 8 && !k.t) k.s(disc(x, top, wide(i + 1) * 0.62, wide(i + 1) * 0.124), c, 1, 0.45);
  };
  k.glow(() => plate(0), 7);
  for (let i = 1; i < 9; i++) {
    k.band(`M${x} ${y(i - 1)}V${y(i)}`, mix(BARK, INK, 0.3), k.pick(11, 15));
    plate(i);
  }
  for (const [i, [id, name, c]] of layers.entries()) {
    const lx = 514;
    if (i) k.s(`M${n(x + wide(i) * 0.94)} ${y(i) + 5}H${i < 2 ? n(x + wide(i) + 8) : lx - 8}`, c, 1, 0.45);
    if (i > 1) {
      k.text(lx, y(i) + 9, id, { weight: 700, fill: hot(c, 0.4) });
      k.text(lx + 24, y(i) + 9, name, { size: 12, fill: SOFT });
    }
  }
  k.text(x, y(0) + 7, "S0 core", { anchor: "middle", weight: 700, fill: TEXT, size: 14 });
  k.text(x + wide(1) + 14, y(1) + 9, "K0", { weight: 700, fill: hot(WOOD, 0.4) });
  k.text(624, 474, "imports point down", { anchor: "end", size: 12, fill: MUTED });
  // The one direction that is refused.
  k.s(`M150 ${y(1)}V${y(4)}`, CORAL, 2.4, 1, "7 6");
  k.s(`M141 ${y(4) + 12}L150 ${y(4)}L159 ${y(4) + 12}`, CORAL, 2.4);
  k.halo(150, y(2) - 22, 44, CORAL, 0.6);
  k.b(disc(150, y(2) - 22, 14), deep(CORAL, 0.4), CORAL, 2.4);
  k.s(`M143 ${y(2) - 22}h14`, hot(CORAL, 0.7), 3.6);
  k.text(172, y(2) - 17, "524", { weight: 700, fill: hot(CORAL, 0.2) });
};

/** Wood under the microscope: wide early cells, narrow late ones, and the three properties cards promise to give. */
A["32"] = (k) => {
  const [x, y, R] = [296, 240, 202];
  k.halo(x, y, 290, WOOD, 0.24);
  k.f(disc(x, y, R), mix(WOOD, INK, 0.5));
  const step = k.pick(23, 33);
  const [early, mid, late] = ["", "", ""].map(() => [] as string[]);
  const canal: P[] = [[x + 62, y - 92], [x - 88, y + 74]];
  k.clip(disc(x, y, R), () => {
    for (let r = 0, py = y - R + 6; py < y + R; py += step, r++) {
      let px = x - R - k.rnd() * 14;
      while (px < x + R) {
        // Two growth years lie side by side; cells flatten as each year closes.
        const t = ((px - (x - R) + 40) % 206) / 206;
        const w = k.pick(1, 1.4) * lerp(30, 9, ease(clamp((t - 0.28) / 0.6)));
        const q: P = [px + w / 2, py + k.jit(1.4)];
        if (!canal.some((c) => Math.hypot(c[0] - q[0], c[1] - q[1]) < 28 + w / 2) && Math.hypot(q[0] - x, q[1] - y) < R + 10) {
          const h = step - 6;
          if (w > 20) early!.push(`M${n(q[0] - (w - 5 - h) / 2)} ${n(q[1])}h${n(Math.max(0, w - 5 - h))}`);
          else if (w > 12.5) mid!.push(`M${n(q[0])} ${n(q[1] - 3)}v6`);
          else late!.push(`M${n(q[0])} ${n(q[1] - 3)}v6`);
        }
        px += w;
      }
    }
    k.band(early!.join(""), "#1a1409", step - 6);
    k.band(mid!.join(""), "#1a1409", k.pick(9.5, 13));
    k.band(late!.join(""), "#1a1409", k.pick(4.4, 6.4));
    for (const [cx, cy] of canal) {
      k.b(disc(cx, cy, 21), "#120d05", WOOD, 3);
      k.dots(range(9).map((i) => polar(cx, cy, 26, (i / 9) * TAU)), 3.4, WOOD);
    }
    // A ray runs across the grain of the years.
    k.band(`M${x - R} ${n(y - R + 6 + step * k.pick(9.5, 6.5))}H${x + R}`, mix(WOOD, INK, 0.12), 5);
    k.f(disc(x, y, R), k.radial(x, y, R, [[0, INK, 0], [0.7, INK, 0.08], [1, INK, 0.72]]));
  });
  k.glow(() => k.s(disc(x, y, R), hot(k.c, 0.3), 3), 6);
  k.s(disc(x, y, R + 9), SOFT, 1.2, 0.35);
  const reads: [string, string, P][] = [["P1", "specific gravity", [x + 116, y - 46]], ["P2", "carbon, bark", [x + 44, y + 26]], ["P3a", "green stiffness", [x + 78, y + 108]]];
  for (const [i, [id, name, p]] of reads.entries()) {
    const ty = 140 + i * 96;
    k.s(`M${n(p[0])} ${n(p[1])}L${x + R + 14} ${ty}H${x + R + 20}`, hot(k.c, 0.4), 1.6);
    k.s(disc(...p, 12), hot(k.c, 0.5), 2.4);
    k.text(x + R + 26, ty + 1, id, { weight: 700, fill: hot(k.c, 0.4), size: 15 });
    k.text(x + R + 26, ty + 18, name, { size: 10.5, fill: SOFT });
  }
  k.text(626, 466, "35 species packs", { anchor: "end", size: 12, fill: MUTED });
};

/** Four licence tiers as four streams. Two reach the public corpus, one is walled off, one is stopped. */
A["33"] = (k) => {
  const lanes: [string, string, string, number][] = [["T1", "public domain", LEAF, 92], ["T2", "attribution", SKY, 192], ["T3", "isolated", WOOD, 292], ["T4", "banned", CORAL, 392]];
  const gate = 336;
  k.halo(540, 142, 170, LEAF, 0.3);
  // The public corpus.
  k.b("M486 58h122q14 0 14 14v144q0 14 -14 14H486z", deep(LEAF, 0.2), LEAF, 1.8);
  for (const [i, [id, name, c, y]] of lanes.entries()) {
    const stop = i === 3;
    const end = i < 2 ? 500 : i === 2 ? 472 : gate - 16;
    const bed = (h: number) => `M96 ${y - h}H${end}V${y + h}H96z`;
    k.f(bed(27), k.lin(96, 0, gate, 0, [[0, c, 0], [1, c, 0.2]]));
    let flow = "";
    for (let q = 0; q < k.pick(5, 2); q++) {
      const dy = (q - k.pick(2, 0.5)) * k.pick(9.5, 20);
      flow += `M${104 + k.rnd() * 40} ${n(y + dy)}${range(stop ? 4 : 6).map((s) => `q18 ${s % 2 ? 7 : -7} ${stop ? 56 : 63} 0`).join("")}`;
    }
    k.clip(bed(27), () => k.s(flow, k.lin(96, 0, 230, 0, [[0, c, 0], [1, c, 1]]), i < 2 ? 2.2 : 1.8, stop ? 0.7 : 0.95));
    k.s(`M150 ${y - 27}H${end}M150 ${y + 27}H${end}`, k.lin(150, 0, 260, 0, [[0, c, 0], [1, c, 0.8]]), 1.6);
    // The sluice: posts always, a board lowered as far as the tier demands.
    const lift = [0, 14, 30, 54][i]!;
    k.s(`M${gate - 13} ${y - 42}V${y + 34}M${gate + 13} ${y - 42}V${y + 34}M${gate - 20} ${y - 42}H${gate + 20}`, SOFT, 2.6);
    const board = () => k.b(box(gate - 11, y - 40, 22, 13 + lift), mix(c, INK, stop ? 0.3 : 0.55), hot(c, 0.3), stop ? 2.4 : 1.6);
    if (stop) {
      k.halo(gate, y, 90, CORAL, 0.6);
      k.glow(board, 6);
    } else board();
    k.text(206, y - 35, id, { weight: 700, fill: hot(c, 0.35), size: 14, anchor: "end" });
    k.text(214, y - 35, name, { size: 11.5, fill: SOFT });
  }
  k.s(range(k.pick(5, 3)).map((i) => `M504 ${84 + i * k.pick(28, 48)}q14 -7 27 0t27 0t27 0t20 0`).join(""), LEAF, 2, 0.65);
  k.text(556, 48, "public corpus", { anchor: "middle", size: 12, fill: hot(LEAF, 0.4) });
  // Attribution travels with the water.
  k.b("M404 178h54l12 14l-12 14h-54z", deep(SKY, 0.4), hot(SKY, 0.3), 1.8);
  k.text(410, 196, "NOTICE", { size: 11.5, weight: 700, fill: TEXT });
  k.s("M472 250h120q10 0 10 10v64q0 10 -10 10H472z", WOOD, 2.2, 1, "8 6");
  k.f("M472 250h120q10 0 10 10v64q0 10 -10 10H472z", WOOD, 0.1);
  k.text(538, 296, "walled off", { anchor: "middle", size: 12, fill: hot(WOOD, 0.4) });
  k.text(gate + 34, 397, "251", { weight: 700, size: 17, fill: hot(CORAL, 0.25) });
  k.text(gate + 76, 397, "refused at the gate", { size: 12, fill: MUTED });
};

/** One commit admitted by its full hash. The public branch moves on; the pin does not. */
A["34"] = (k) => {
  const y = 318;
  const [px, py] = [388, y];
  k.halo(px, 210, 260, k.c, 0.2);
  k.fade(() => k.s(range(13).map((i) => `M${70 + i * 46} 60V440`).join(""), SOFT, 1, 0.12));
  const own: P[] = range(7).map((i) => [106 + i * 47, y]);
  const pub: P[] = [[247, y], [306, 246], [352, 226], [412, 96], [472, 96], [532, 96], [592, 96]];
  k.s(`M72 ${y}H388`, k.lin(72, 0, 200, 0, [[0, WOOD, 0], [1, WOOD, 1]]), 3);
  k.s(`M247 ${y}C312 ${y} 270 96 344 96H640`, k.lin(247, 0, 640, 0, [[0, SKY, 1], [0.8, SKY, 0.8], [1, SKY, 0]]), 2.4);
  k.b(own.slice(0, -1).map((p) => disc(...p, 7)).join(""), deep(WOOD, 0.4), WOOD, 2.2);
  k.b([[352, 96], [410, 96], [468, 96], [588, 96]].map(([a, b]) => disc(a!, b!, 6)).join(""), deep(SKY, 0.4), SKY, 2);
  k.b(disc(528, pub[5]![1], 8), deep(SKY, 0.6), hot(SKY, 0.3), 2.4);
  k.text(528, 78, "public f32c64a6", { anchor: "middle", size: 12, fill: hot(SKY, 0.35) });
  // The board the pin is driven into, and the pin.
  k.f(disc(px, py + 6, 44, 12), INK, 0.6);
  k.s(disc(px, py, 19) + disc(px, py, 29), hot(k.c, 0.2), 2, 0.9);
  k.group(`transform="rotate(17 ${px} ${py})"`, () => {
    k.f(poly([[px - 2.6, py - 104], [px + 2.6, py - 104], [px, py]], true), k.lin(px - 3, 0, px + 3, 0, [[0, "#ffffff", 1], [1, "#8b968c", 1]]));
    k.glow(() => {
      k.b(`M${px - 34} ${py - 104}q34 13 68 0q-3 -17 -18 -22l-3 -50q14 -4 15 -16q-28 -12 -56 0q1 12 15 16l-3 50q-15 5 -18 22z`, k.lin(px - 34, 0, px + 34, 0, [[0, hot(k.c, 0.25), 1], [0.4, k.c, 1], [1, mix(k.c, INK, 0.55), 1]]), hot(k.c, 0.5), 2);
    }, 7);
    k.s(`M${px - 9} ${py - 176}l-2 48`, "#ffffff", 3, 0.6);
  });
  k.dots([[px, py]], k.pick(4, 7), "#ffffff");
  k.text(px + 40, y + 5, "b91345bc", { weight: 700, size: 17, fill: TEXT });
  k.text(px + 40, y + 24, "the build we admit", { size: 12, fill: MUTED });
  // What we ask of the projects upstream, hung as tags.
  const tags: [number, string, string, number][] = [[153, "UA-FSIM-13", LEAF, 402], [200, "UA-FA-1", WOOD, 366], [294, "UA-FA-9", VIOLET, 412]];
  for (const [tx, name, c, ty] of tags) {
    const w = k.pick(name.length * 7.3 + 22, 66);
    k.s(`M${tx} ${y + 8}V${ty - 14}`, SOFT, 1.4, 0.7);
    k.b(`M${n(tx - w / 2)} ${ty - 6}l9 -9h${n(w - 18)}l9 9v18h${n(-w)}z`, deep(c, 0.28), c, 1.6);
    k.text(tx, ty + 6, name, { anchor: "middle", size: 11, fill: hot(c, 0.4) });
  }
  k.text(626, 466, "every ask has a local fallback", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Part VI: verification, gates, kills and risks ---------- */
/** Seven kinds of proof as seven lamps over one forest. Each lights its own patch and no more. */
A["35"] = (k) => {
  const g = 392;
  const names = ["parity", "known answer", "policy value", "reconciliation", "performance", "discipline", "security"];
  const cs = [SKY, LEAF, LIFE, WOOD, BARK, VIOLET, CORAL];
  const at = (i: number) => 142 + i * 73;
  k.ground(g + 1, 70, 640, SOFT, 0.35);
  // The dark forest, there whether or not anything lights it.
  k.b(range(k.pick(20, 13)).map((i) => k.fir(106 + i * k.pick(27, 42) + k.jit(6), g + 2, 92 + k.rnd() * 66, 40, k.pick(4, 3))).join(""), deep(SOFT, 0.07), mix(SOFT, INK, 0.72), 1.2);
  for (const [i, name] of names.entries()) {
    const [x, c] = [at(i), cs[i]!];
    const top = 84 + (i % 2) * 22;
    const focal = i === 2;
    k.f(poly([[x - 7, top + 14], [x + 7, top + 14], [x + 25, g], [x - 25, g]], true), k.t ? c : k.lin(0, top, 0, g, [[0, c, focal ? 0.75 : 0.5], [1, c, focal ? 0.22 : 0.1]]), k.pick(1, 0.3));
    k.f(disc(x, g, 27, 7), c, focal ? 0.6 : 0.4);
    k.s(`M${x} 0V${top - 6}`, SOFT, 1.4, 0.35);
    const lamp = () => k.b(`M${x - 13} ${top + 14}q2 -20 13 -20t13 20z`, mix(c, INK, 0.45), hot(c, 0.35), 2);
    const tree = () => k.pines([{ x, y: g, h: 150 + (i % 3) * 16 }], c, { tiers: k.pick(5, 3), lit: focal ? 0.45 : 0.15 });
    if (focal) k.glow(() => (lamp(), tree()), 6);
    else {
      lamp();
      tree();
    }
    k.text(x, g + (i % 2 ? 46 : 26), name, { anchor: "middle", size: 11, fill: hot(c, 0.4) });
  }
  k.text(626, 466, "a pass proves only what it lit", { anchor: "end", size: 12, fill: MUTED });
};

/** Five milestone gates down one corridor. Every lamp on a frame is a gate that must pass there. */
A["36"] = (k) => {
  const gates: [string, number][] = [["M0", 24], ["M1", 37], ["M2", 33], ["M3", 14], ["M4", 8]];
  const [vx, vy] = [420, 238];
  const cs = [WOOD, BARK, CORAL, VIOLET, SKY];
  const s = (i: number) => 1 / (1 + i * 0.62);
  const frame = (t: number) => ({ l: vx - 292 * t, r: vx + 206 * t, u: vy - 222 * t, d: vy + 204 * t });
  k.halo(vx, vy, 230, WOOD, 0.4);
  // The floor and the walls run to the light.
  const f0 = frame(1.12);
  k.f(poly([[f0.l, f0.d], [f0.r, f0.d], [vx, vy]], true), k.lin(0, vy, 0, 460, [[0, WOOD, 0.4], [1, WOOD, 0.03]]));
  const tiles = range(k.pick(11, 6)).map((i) => frame(1 / (1 + i * k.pick(0.31, 0.62))));
  k.s(tiles.map((f) => `M${n(f.l)} ${n(f.d)}H${n(f.r)}`).join("") + range(6).map((i) => line(vx, vy, lerp(f0.l, f0.r, i / 5), f0.d)).join(""), k.c, 1, 0.3);
  k.glow(() => k.b(box(vx - 21, vy - 30, 42, 58), "#fff7dd", "#ffffff", 1.6), 14);
  for (let i = 4; i >= 0; i--) {
    const [t, c] = [s(i), cs[i]!];
    const { l, r, u, d } = frame(t);
    const th = 24 * t;
    k.b(`${poly([[l, d], [l, u], [r, u], [r, d], [r - th, d], [r - th, u + th], [l + th, u + th], [l + th, d]], true)}`, deep(c, 0.17), c, 1.3 + t);
    // Lamps, spaced evenly round the frame.
    const [w, h] = [r - l - th, d - u - th / 2];
    const many = gates[i]![1];
    const lamps = range(many).map((j): P => {
      const q = ((j + 0.5) / many) * (2 * h + w);
      return q < h ? [l + th / 2, d - q] : q < h + w ? [l + th / 2 + q - h, u + th / 2] : [r - th / 2, u + th / 2 + q - h - w];
    });
    const draw = () => k.dots(lamps, Math.max(1.3, 5 * t * k.pick(1, 1.3)), hot(c, 0.45));
    if (i < 2) k.glow(draw, 4);
    else draw();
    // The count stands on the floor side of each frame, where nothing nearer covers it.
    const ty = d - 8 - 24 * t;
    if (i < 4) {
      k.text(l + th + 5, ty, gates[i]![0], { size: Math.round(8 + 10 * t), weight: 700, fill: hot(c, 0.4) });
      k.text(l + th + 5, ty + 5 + 12 * t, i ? String(many) : `${many} gates`, { size: Math.round(8 + 5 * t), fill: SOFT });
    }
  }
  k.text(vx, 474, "each lamp is a gate to pass", { anchor: "middle", size: 12, fill: MUTED });
};

/** Where a limb is cut, a named shoot already grows. */
A["37"] = (k) => {
  const bark = mix(BARK, INK, 0.36);
  k.halo(380, 230, 290, k.c, 0.16);
  k.ground(456, 110, 620, SOFT, 0.35);
  // Trunk and the stubs left by three cuts.
  k.f("M336 456C362 404 366 300 364 196C363 130 368 90 372 40L388 40C392 100 398 170 402 236C408 330 416 410 446 456z", k.lin(336, 0, 446, 0, [[0, mix(BARK, INK, 0.3), 1], [0.5, mix(BARK, INK, 0.55), 1], [1, deep(BARK, 0.16), 1]]));
  k.s("M336 456C362 404 366 300 364 196C363 130 368 90 372 40M388 40C392 100 398 170 402 236C408 330 416 410 446 456", BARK, 1.8, 0.8);
  if (!k.t) k.s(range(24).map(() => { const y = 70 + k.rnd() * 350; return `M${n(372 + k.rnd() * 22)} ${n(y)}q${n(k.jit(5))} 12 ${n(k.jit(3))} ${n(22 + k.rnd() * 20)}`; }).join(""), BARK, 1.2, 0.35);
  const cuts: [P, P, number][] = [[[368, 322], [262, 262], 27], [[398, 250], [500, 196], 25], [[370, 168], [292, 112], 19]];
  for (const [a, b, w] of cuts) {
    const ang = Math.atan2(b[1] - a[1], b[0] - a[0]);
    k.band(line(...a, ...b), bark, w, 1, true);
    const nx = (-Math.sin(ang) * w) / 2;
    const ny = (Math.cos(ang) * w) / 2;
    k.s(line(a[0] + nx, a[1] + ny, b[0] + nx, b[1] + ny) + line(a[0] - nx, a[1] - ny, b[0] - nx, b[1] - ny), BARK, 1.6, 0.8);
    k.halo(...b, w * 2.6, CORAL, 0.6);
    k.group(`transform="translate(${b[0]} ${b[1]}) rotate(${n((ang * 180) / Math.PI)})"`, () => {
      k.b(disc(0, 0, w * 0.3, w * 0.52), mix(CORAL, INK, 0.35), hot(CORAL, 0.25), 2.2);
      k.s(disc(0, 0, w * 0.13, w * 0.26), hot(CORAL, 0.4), 1.2);
    });
    // The limb that came off, still in outline.
    const far = polar(b[0], b[1], 96, ang);
    k.s(line(b[0] + nx + Math.cos(ang) * 14, b[1] + ny + Math.sin(ang) * 14, far[0] + nx * 0.6, far[1] + ny * 0.6) + line(b[0] - nx + Math.cos(ang) * 14, b[1] - ny + Math.sin(ang) * 14, far[0] - nx * 0.6, far[1] - ny * 0.6), CORAL, 1.4, 0.5, "4 6");
  }
  // The replacements.
  const shoots: P[][] = [[[310, 290], [300, 238], [280, 196], [276, 150]], [[446, 224], [462, 170], [492, 130], [502, 78]], [[328, 138], [326, 92], [338, 56]]];
  k.glow(() => {
    for (const s of shoots) {
      k.s(curve(s), LIFE, 3.4);
      let d = "";
      for (const [i, p] of s.slice(1).entries()) d += leaf(p[0], p[1], -2.5 - i * 0.1, 30) + leaf(p[0], p[1] + 6, -0.6 + i * 0.1, 30);
      const e = s.at(-1)!;
      k.b(d + leaf(e[0], e[1], -1.5, 30), mix(LIFE, INK, 0.42), hot(LIFE, 0.2), 1.6);
    }
  }, 5);
  k.text(236, 316, "KILL-GEO-1", { anchor: "end", weight: 700, fill: hot(CORAL, 0.25) });
  k.text(236, 334, "oracle lane only", { anchor: "end", size: 12 });
  k.text(520, 238, "KILL-VALUE-1", { weight: 700, fill: hot(CORAL, 0.25) });
  k.text(520, 256, "claim narrows", { size: 12 });
  k.text(622, 475, "every cut names what grows next", { anchor: "end", size: 12, fill: MUTED });
};

/** Sixteen risks on a stepped board, each standing on its likelihood and its impact. */
A["38"] = (k) => {
  const at = isometric(378, 134, 88);
  // [likelihood, impact, risks], both 0 low to 2 high.
  const cells: [number, number, number[]][] = [[0, 0, []], [1, 0, []], [0, 1, []], [2, 0, []], [1, 1, [5, 6, 11, 13, 15]], [0, 2, [8, 10, 16]], [2, 1, [2, 3, 12]], [1, 2, [4, 7, 9, 14]], [2, 2, [1]]];
  const heat = ["#4f8f7d", LEAF, WOOD, BARK, CORAL];
  k.halo(378, 250, 290, k.c, 0.2);
  for (const [l, i, risks] of cells) {
    const c = heat[l + i]!;
    const z = 0.08 + (l + i) * 0.1;
    // Likelihood runs down to the right, impact down to the left.
    const f = cuboid(at, l + 0.03, i + 0.03, 0, 0.94, 0.94, z);
    const hottest = l + i === 4;
    k.b(f.left, deep(c, 0.36), mix(c, INK, 0.25), 1.3);
    k.b(f.right, deep(c, 0.24), mix(c, INK, 0.25), 1.3);
    const top = () => k.b(f.top, deep(c, hottest ? 0.62 : 0.4), hot(c, hottest ? 0.4 : 0.1), hottest ? 2.6 : 1.7);
    if (hottest) {
      k.halo(...at(2.5, 2.5, z), 130, CORAL, 0.7, 90);
      k.glow(top, 7);
    } else top();
    const spots: P[] = risks.length === 1 ? [[0.5, 0.5]] : risks.length === 3 ? [[0.3, 0.3], [0.7, 0.3], [0.5, 0.72]] : risks.length === 4 ? [[0.29, 0.29], [0.71, 0.29], [0.29, 0.71], [0.71, 0.71]] : [[0.25, 0.25], [0.75, 0.25], [0.5, 0.5], [0.25, 0.75], [0.75, 0.75]];
    for (const [q, risk] of risks.entries()) {
      const [x, y] = at(l + spots[q]![0], i + spots[q]![1], z);
      const r = hottest ? 21 : 13.5;
      k.b(`M${n(x - r)} ${n(y)}v5a${r} ${n(r * 0.6)} 0 0 0 ${2 * r} 0v-5z`, mix(c, INK, 0.5), c, 1);
      k.b(disc(x, y, r, r * 0.6), mix(c, INK, hottest ? 0.05 : 0.22), hot(c, 0.5), 1.6);
      k.text(x, y + (hottest ? 6 : 4), String(risk), { size: hottest ? 17 : 11.5, weight: 700, anchor: "middle", fill: "#ffffff" });
    }
  }
  const [a, b] = [at(3.18, 0.1), at(3.18, 2.9)];
  const [c, d] = [at(0.1, 3.18), at(2.9, 3.18)];
  k.s(line(...at(0, 3.12), ...at(3, 3.12)) + line(...at(3.12, 0), ...at(3.12, 3)), SOFT, 1.4, 0.5);
  k.text((c[0] + d[0]) / 2 - 12, (c[1] + d[1]) / 2 + 16, "likelihood", { anchor: "middle", size: 12, turn: 30 });
  k.text((a[0] + b[0]) / 2 + 12, (a[1] + b[1]) / 2 + 16, "impact", { anchor: "middle", size: 12, turn: -30 });
  k.text(140, 62, "It is 2029.", { size: 23, sans: true, weight: 650, fill: TEXT });
  k.text(140, 84, "What went wrong?", { size: 13, fill: MUTED });
};

/** A default path runs through every undecided question; each fan is what the owner may still choose. */
A["39"] = (k) => {
  const nodes: [string, number, number, number][] = [["M0", 6, 172, 356], ["M1", 3, 300, 286], ["M2", 7, 424, 236], ["M3", 1, 552, 158]];
  const path: P[] = [[60, 420], ...nodes.map(([, , x, y]): P => [x, y]), [650, 96]];
  k.halo(400, 250, 290, k.c, 0.18);
  const cs = [WOOD, BARK, CORAL, VIOLET];
  for (const [q, [, many, x, y]] of nodes.entries()) {
    const c = cs[q]!;
    const ends = range(many).map((i): P => polar(x, y, 112 + (i % 2) * 18, rad(-78 + (many === 1 ? -26 : lerp(-58, 26, i / (many - 1))))));
    k.halo(x, y - 60, 100, c, 0.22);
    k.s(ends.map(([a, b]) => `M${x} ${y}Q${n(lerp(x, a, 0.3))} ${n(lerp(y, b, 0.66))} ${n(a)} ${n(b)}`).join(""), c, 1.8, 0.85, "3 6");
    // Undecided: a seed head on every stalk, still closed.
    if (!k.t) k.s(ends.map(([a, b]) => range(9).map((i) => line(...polar(a, b, 9, (i / 9) * TAU), ...polar(a, b, 15, (i / 9) * TAU))).join("")).join(""), c, 1.1, 0.8);
    k.b(ends.map(([a, b]) => disc(a, b, k.pick(6.5, 8))).join(""), deep(c, 0.3), hot(c, 0.3), 2);
  }
  k.glow(() => k.s(curve(path), k.lin(60, 0, 640, 0, [[0, LIFE, 0], [0.25, LIFE, 1], [1, hot(LIFE, 0.3), 1]]), 4), 6);
  for (const [q, [name, many, x, y]] of nodes.entries()) {
    k.b(disc(x, y, 13), "#0c110c", hot(LIFE, 0.4), 2.6);
    k.dots([[x, y]], k.pick(4, 6), hot(cs[q]!, 0.3));
    k.text(x + 8, y + 38, name, { weight: 700, fill: TEXT, size: 15 });
    k.text(x + 8, y + 55, `${many} open`, { size: 12, fill: MUTED });
  }
  k.text(624, 466, "until decided, the default holds", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Part VII: milestones, work packages and beads ---------- */
/** Two years as a climb: five camps, placed by the month they are due. */
A["40"] = (k) => {
  const at = (m: number) => 118 + m * 20.6;
  const ridge = (seed: number, base: number, amp: number) => {
    const up = range(k.pick(15, 9)).map((i): P => {
      const t = i / k.pick(14, 8);
      return [60 + t * 600, base - amp * t - 26 * Math.sin(t * 9 + seed) * (0.4 + t) - 13 * Math.sin(t * 23 + seed * 2)];
    });
    return `${poly(up)}L660 480L60 480z`;
  };
  k.halo(at(24), 84, 230, k.c, 0.42);
  k.fade(() => {
    k.b(ridge(1, 286, 176), deep(SKY, 0.15), mix(SKY, INK, 0.45), 1.3);
    k.b(ridge(3.4, 344, 160), deep(LEAF, 0.15), mix(LEAF, INK, 0.45), 1.3);
  }, 420, 250, 360, 280);
  const camps: [string, string, number, number][] = [["M0", "foundations", 3, 388], ["M1", "wedge closes its loop", 6, 336], ["M2", "FS-1 at scale", 12, 256], ["M3", "FS-2 and carbon", 18, 170], ["M4", "company tier", 24, 78]];
  const slope: P[] = [[0, 446], [60, 428], [118, 414], ...camps.flatMap(([, , m, y], i): P[] => {
    const next = camps[i + 1];
    return next ? [[at(m) - 6, y], [at(m) + 16, y - 2], [lerp(at(m), at(next[2]), 0.62), lerp(y, next[3], 0.52) + 6]] : [[at(m) - 6, y], [at(m) + 12, y - 1]];
  }), [660, 86]];
  k.fade(() => k.f(`${poly(slope)}L660 480L0 480z`, k.lin(230, 300, 330, 470, [[0, mix(k.c, INK, 0.76), 1], [1, INK, 1]])), 470, 260, 430, 420);
  // A forest on the climb, thinning toward the top.
  const where = (x: number) => {
    const i = Math.max(1, slope.findIndex((p) => p[0] >= x));
    const [a, b] = [slope[i - 1]!, slope[i]!];
    return lerp(a[1], b[1], (x - a[0]) / (b[0] - a[0]));
  };
  const trees: Tree[] = range(k.pick(30, 15)).map((i) => {
    const x = 132 + i * k.pick(17, 34) + k.jit(6);
    return { x, y: Math.min(450, where(x) + 40 + k.rnd() * 56), h: 34 + k.rnd() * 20 };
  });
  k.pines(trees.sort((a, b) => a.y - b.y), mix(LEAF, INK, 0.35), { tiers: 3 });
  k.glow(() => k.s(poly(slope.slice(0, -1)), k.lin(60, 0, 620, 0, [[0, k.c, 0], [0.25, k.c, 1], [1, hot(k.c, 0.5), 1]]), 3.6), 6);
  for (const [i, [name, what, m, y]] of camps.entries()) {
    const x = at(m);
    k.s(`M${n(x)} ${y}v-38`, TEXT, 2.2);
    k.b(`M${n(x)} ${y - 38}l24 8l-24 8z`, mix(k.c, INK, 0.25), hot(k.c, 0.4), 1.8);
    k.dots([[x, y]], k.pick(5, 7), "#ffffff");
    k.text(x - 11, y - 25, name, { anchor: "end", weight: 700, size: 15, fill: TEXT });
    if (i) k.text(x - 11, y - 8, what, { anchor: "end", size: 11.5, fill: SOFT });
    k.text(x, 470, String(m), { anchor: "middle", size: 12, fill: MUTED });
  }
  k.text(at(3) - 22, 470, "month", { anchor: "end", size: 12, fill: MUTED });
};

/** Beads and milestones per work package, WP-00 to WP-20. */
const BEADS: number[][] = [
  [31], [34, 2], [34, 1, 1], [29, 1, 1], [12, 7, 6], [17, 24, 4], [0, 24, 18, 4], [0, 35, 6], [12, 21, 0, 0, 1], [2, 19, 0, 0, 1], [2, 17, 1],
  [0, 0, 45, 2], [0, 0, 29, 4], [0, 0, 18, 0, 1], [14, 2, 16, 3, 1], [0, 0, 0, 35], [1, 1, 0, 0, 32], [0, 0, 0, 15], [1, 5, 5, 1, 1], [2, 0, 5], [1, 0, 0, 0, 17],
];
const NEEDS = [
  "", "0 4 7 14", "0 1 7 8 9 14", "0 1 2 4 5 8 9 12", "0 1 2 3 8 9 10 14", "0 1 2 3 4 6 8 9 10 14", "0 1 2 3 4 5 7 8 9 10 11 12 14", "0 1 2 4 5 6 8 9 11 14", "1 2 3 4 5 7 9 13 14", "0 1 2 3 4 8 15",
  "0 1 2 3 4 5 6 7 8 9 11 12 13 14 16 18 19 20", "0 1 2 3 4 5 6 7 8 9 10 14", "0 1 2 3 6 7 9 10 11", "3 5 6 8 9 10 12", "0 1 2 5 8 9 15", "1 2 3 4 5 6 7 8 9 10 11 12 13 14 17 18", "0 1 2 6 7 8 9 11 12 13 14 15 18 20",
  "1 3 4 5 8 10 11", "0 1 3 4 5 6 9 11 15 16 17", "0 1 3 5 12", "0 1 3 4 5 6 8 10 11 12 13 15 16 17 19",
].map((s) => (s ? s.split(" ").map(Number) : []));
/** The work packages round a wheel, each arc as long as its bead count, joined wherever one needs another. */
A["41"] = (k) => {
  const [x, y, R] = [372, 240, 178];
  const size = BEADS.map((b) => b.reduce((s, v) => s + v, 0));
  const total = size.reduce((s, v) => s + v, 0);
  const pad = 0.028;
  let a = -Math.PI / 2;
  const arcs = size.map((v) => {
    const w = (v / total) * (TAU - pad * size.length);
    const it = { a0: a, a1: a + w, m: a + w / 2 };
    a += w + pad;
    return it;
  });
  const hue = [LIFE, LEAF, SKY, VIOLET, CORAL, BARK, WOOD];
  const tone = (i: number) => {
    const t = (i / 21) * 7;
    return mix(hue[Math.floor(t) % 7]!, hue[(Math.floor(t) + 1) % 7]!, t % 1);
  };
  k.halo(x, y, 270, k.c, 0.16);
  const chord = (i: number, j: number) => {
    const [p, q] = [polar(x, y, R - 7, arcs[i]!.m), polar(x, y, R - 7, arcs[j]!.m)];
    return `M${n(p[0])} ${n(p[1])}Q${n(lerp(x, (p[0] + q[0]) / 2, 0.22))} ${n(lerp(y, (p[1] + q[1]) / 2, 0.22))} ${n(q[0])} ${n(q[1])}`;
  };
  const hub = 10;
  for (const [i, needs] of NEEDS.entries()) {
    const d = needs.filter((j) => i !== hub && j !== hub && (!NEEDS[j]!.includes(i) || j < i) && (!k.t || (i + j) % 3 === 0)).map((j) => chord(i, j)).join("");
    if (d) k.s(d, tone(i), 1, 0.36);
  }
  k.glow(() => k.s(NEEDS[hub]!.map((j) => chord(hub, j)).join(""), hot(k.c, 0.25), 1.7, 0.95), 4);
  for (const [i, s] of arcs.entries()) {
    const it = i === hub;
    const draw = () => k.band(arc(x, y, R + (it ? 4 : 0), s.a0, s.a1), it ? "#ffffff" : tone(i), it ? 14 : 10, 1, true);
    if (it) k.glow(draw, 6);
    else draw();
    const p = polar(x, y, R + 23, s.m);
    k.text(p[0], p[1] + 4, String(i).padStart(2, "0"), { anchor: "middle", size: it ? 14 : 11.5, weight: it ? 700 : 0, fill: it ? "#ffffff" : hot(tone(i), 0.35) });
  }
  k.text(626, 440, "624 beads", { anchor: "end", weight: 700, fill: TEXT });
  k.text(626, 459, "in 21 packages", { anchor: "end", size: 12, fill: MUTED });
};

/** Every bead of the plan on 21 strings, coloured by the milestone it belongs to. */
A["42"] = (k) => {
  const [x0, gap, top] = [140, 23.4, 58];
  const cs = [SKY, LEAF, LIFE, WOOD, CORAL];
  const at = (i: number) => x0 + i * gap;
  k.halo(380, 180, 300, k.c, 0.16);
  const rows: P[][] = [[], [], [], [], []];
  let strings = "";
  const every = k.pick(1, 2.05);
  const pitch = k.pick(7.7, 15.4);
  for (const [i, by] of BEADS.entries()) {
    const all = by.flatMap((v, m) => Array<number>(v).fill(m));
    const show = range(Math.max(1, Math.round(all.length / every))).map((q) => all[Math.min(all.length - 1, Math.floor(q * every))]!);
    const sway = (q: number) => Math.sin((q / show.length) * 2.6 + i * 0.5) * 2.4;
    for (const [q, m] of show.entries()) rows[m]!.push([at(i) + sway(q), top + 14 + q * pitch]);
    strings += `M${n(at(i))} ${top}V${n(top + 14 + (show.length - 1) * pitch)}`;
    k.text(at(i), top - 14, String(i).padStart(2, "0"), { anchor: "middle", size: 10.5, fill: i === 11 ? "#ffffff" : MUTED });
  }
  k.s(strings, SOFT, 1, 0.35);
  for (const [m, ps] of rows.entries()) k.dots(ps, k.pick(3.7, 7.2), cs[m]!);
  k.band(`M${x0 - 22} ${top}H${at(20) + 22}`, k.lin(x0 - 22, 0, at(20) + 22, 0, [[0, BARK, 0.2], [0.2, BARK, 1], [1, BARK, 0.8]]), k.pick(8, 12));
  if (!k.t) for (const [m, c] of cs.entries()) {
    k.dots([[380 + m * 52, 452]], 4.6, c);
    k.text(390 + m * 52, 456.5, `M${m}`, { size: 12 });
  }
  k.text(356, 456.5, "one bead, one task", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Appendices ---------- */
/** Forty-three hypotheses as leaves on seven twigs. Some hold, some droop, some have fallen. */
A["appendix-a"] = (k) => {
  const verdicts = ["DKSKDSKS", "KKDDSS", "SSDKDDK", "KKKDD", "KDKDS", "DDDDSK", "DSKSKS"];
  const limb: P[] = [[64, 400], [160, 362], [268, 320], [376, 262], [472, 204], [552, 144]];
  k.halo(400, 210, 280, k.c, 0.18);
  k.ground(446, 90, 630, k.c, 0.4);
  const along = (t: number): [P, number] => {
    const u = t * (limb.length - 1);
    const i = Math.min(limb.length - 2, Math.floor(u));
    const [a, b] = [limb[i]!, limb[i + 1]!];
    return [[lerp(a[0], b[0], u - i), lerp(a[1], b[1], u - i)], Math.atan2(b[1] - a[1], b[0] - a[0])];
  };
  const by: Record<string, string> = { S: "", D: "", K: "" };
  let twigs = "";
  let scars = "";
  for (const [i, v] of verdicts.entries()) {
    const [p, a] = along(0.17 + i * 0.128);
    const up = i % 2 === 0;
    const dir = a + (up ? -0.85 : 0.95);
    const len = 42 + v.length * 11.5;
    const bend = polar(...p, len * 0.55, dir);
    const end = polar(...p, len, dir + (up ? 0.28 : -0.28));
    twigs += curve([p, bend, end]);
    for (const [q, s] of [...v].entries()) {
      const t = (q + 1.2) / (v.length + 0.2);
      const at: P = t < 0.55 ? [lerp(p[0], bend[0], t / 0.55), lerp(p[1], bend[1], t / 0.55)] : [lerp(bend[0], end[0], (t - 0.55) / 0.45), lerp(bend[1], end[1], (t - 0.55) / 0.45)];
      const side = q === v.length - 1 ? 0.1 : q % 2 ? 0.85 : -0.85;
      if (s === "S") by.S += leaf(...at, dir + side, 30);
      if (s === "D") by.D += leaf(...at, lerp(dir + side, Math.PI / 2, 0.62), 27);
      if (s === "K") {
        scars += `M${n(at[0])} ${n(at[1])}h0`;
        by.K += leaf(clamp(at[0] + k.jit(46), 118, 606), 440 + k.jit(5), k.rnd() < 0.5 ? k.jit(0.5) : Math.PI + k.jit(0.5), 26);
      }
    }
    k.text(end[0] + Math.cos(dir) * 38, end[1] + Math.sin(dir) * 38 + 5, `B${i + 1}`, { anchor: "middle", weight: 700, fill: SOFT, size: 12 });
  }
  k.band(curve(limb), mix(BARK, INK, 0.25), k.pick(9, 12));
  k.s(curve(limb.map(([x, y]): P => [x - 1, y - 2])), BARK, 2.4);
  k.s(twigs, BARK, 2.4, 0.9);
  k.b(by.K!, mix(CORAL, INK, 0.72), mix(CORAL, INK, 0.2), 1.3);
  k.b(by.D!, mix(WOOD, INK, 0.55), WOOD, 1.5);
  k.glow(() => k.b(by.S!, mix(LEAF, INK, 0.35), hot(LEAF, 0.35), 1.8), 4);
  if (scars) k.raw(`<path d="${scars}" stroke="${CORAL}" stroke-width="${k.pick(5, 8)}"/>`);
  k.text(112, 44, "43 hypotheses", { weight: 700, fill: TEXT, size: 15 });
  for (const [i, [s, c]] of ([["survives", LEAF], ["downgraded", WOOD], ["killed", CORAL]] as const).entries()) {
    if (!k.t) k.dots([[117, 62 + i * 19]], 4.5, c);
    k.text(130, 66.5 + i * 19, s, { size: 12 });
  }
};

/** Thirty ideas go into the ground. Fifteen come up, six of them in a changed form. */
A["appendix-b"] = (k) => {
  const soil = 268;
  const changed = [1, 4, 5, 8, 9, 13];
  const at = (i: number) => 126 + i * 34;
  k.halo(370, soil - 40, 280, LEAF, 0.2, 170);
  k.fade(() => k.f(`M0 ${soil}H640V470H0z`, k.lin(0, soil, 0, 470, [[0, BARK, 0.3], [1, BARK, 0.02]])), 390, 300, 360, 330);
  k.ground(soil, 70, 640, BARK, 0.95);
  if (!k.t) k.dots(range(90).map(() => [90 + k.rnd() * 540, soil + 10 + k.rnd() * 178]), 1.1, BARK, 0.4);
  const seed = (x: number, y: number, a: number) => {
    const [p, q] = [polar(x, y, 9, a), polar(x, y, 9, a + Math.PI)];
    return `M${n(p[0])} ${n(p[1])}A11 11 0 0 1 ${n(q[0])} ${n(q[1])}A11 11 0 0 1 ${n(p[0])} ${n(p[1])}`;
  };
  let [sown, idle, roots] = ["", "", ""];
  const grow: Record<string, { stem: string; leaves: string }> = { a: { stem: "", leaves: "" }, c: { stem: "", leaves: "" } };
  for (let i = 0; i < 15; i++) {
    const x = at(i);
    const y = soil + 46 + k.jit(7);
    sown += disc(x, y, 9);
    idle += seed(at(i) + 17 + k.jit(5), soil + 122 + k.jit(20), k.rnd() * 3);
    roots += `M${n(x)} ${n(y + 8)}q${n(k.jit(6))} 14 ${n(k.jit(5))} 27M${n(x)} ${n(y + 13)}l${n(6 + k.jit(3))} 11`;
    const turn = changed.includes(i + 1);
    const h = 112 + k.jit(16) + ((i * 7) % 5) * 13;
    const g = grow[turn ? "c" : "a"]!;
    const kink: P[] = turn ? [[x, y - 8], [x - 1, soil], [x - 9, soil - h * 0.42], [x + 11, soil - h * 0.56], [x + 6, soil - h]] : [[x, y - 8], [x + 1, soil], [x - 2, soil - h * 0.5], [x, soil - h]];
    g.stem += turn ? poly(kink) : curve(kink);
    const tip = kink.at(-1)!;
    const m = kink.at(-2)!;
    // Needles in whorls, as a pine seedling carries them.
    const whorl = (p: P, r: number, many: number, spread: number) => {
      for (const q of range(many)) g.leaves += `M${n(p[0])} ${n(p[1])}l${n(r * Math.cos(-Math.PI / 2 + lerp(-spread, spread, q / (many - 1))))} ${n(r * Math.sin(-Math.PI / 2 + lerp(-spread, spread, q / (many - 1))))}`;
    };
    whorl(tip, 23, 5, 0.95);
    whorl([lerp(tip[0], m[0], 0.55), lerp(tip[1], m[1], 0.55)], 15, k.pick(4, 2), 1.05);
    k.text(x, y + 4, String(i + 1), { anchor: "middle", size: 10, weight: 700, fill: TEXT });
  }
  if (!k.t) k.s(roots, LEAF, 1.2, 0.5);
  k.b(idle, deep(BARK, 0.3), mix(BARK, INK, 0.45), 1.4);
  for (const [c, g] of [[LEAF, grow.a!], [WOOD, grow.c!]] as const)
    k.glow(() => {
      k.s(g.stem, mix(c, INK, 0.2), 3);
      k.s(g.leaves, hot(c, 0.2), 2.2);
    }, 4);
  k.b(sown, mix(k.c, INK, 0.62), hot(k.c, 0.2), 1.8);
  k.text(620, 40, "30 ideas, 15 kept", { anchor: "end", weight: 700, fill: TEXT, size: 15 });
  k.text(620, 60, "amber: changed on the way up", { anchor: "end", size: 12, fill: hot(WOOD, 0.3) });
  k.text(620, 456, "still in the ground", { anchor: "end", size: 12, fill: MUTED });
};

/** All 104 claims as one burst. How far a ray reaches is how far its evidence goes. */
A["appendix-c"] = (k) => {
  const [x, y, r0, r] = [352, 240, 70, 200];
  const ray = (i: number, a: number, b: number) => {
    const t = (i / 104) * TAU - Math.PI / 2 + 0.03;
    return line(...polar(x, y, a, t), ...polar(x, y, b, t));
  };
  const tip = (i: number, q: number) => polar(x, y, q, (i / 104) * TAU - Math.PI / 2 + 0.03);
  k.halo(x, y, 270, k.c, 0.26);
  k.s(disc(x, y, r) + disc(x, y, 140), SOFT, 1, 0.2, "2 6");
  k.glow(() => k.s(range(55).map((i) => ray(i, r0, r)).join(""), LEAF, k.pick(2.6, 2)), 4);
  k.dots(range(55).map((i) => tip(i, r)), k.pick(4, 5.4), hot(LEAF, 0.4));
  const part = range(46).map((i) => i + 55);
  k.s(part.map((i) => ray(i, r0, 138)).join(""), WOOD, k.pick(2.6, 2));
  k.dots(part.map((i) => tip(i, 138)), k.pick(3.6, 5), hot(WOOD, 0.35));
  k.s([101, 102].map((i) => ray(i, r0, 176)).join(""), VIOLET, 2.6, 1, "1 8");
  k.dots([101, 102].map((i) => tip(i, 184)), 4.4, VIOLET);
  k.s(ray(103, r0, 104) + ray(103, 124, 150), CORAL, 3.4);
  k.b(disc(x, y, r0 - 10), deep(k.c, 0.14), hot(k.c, 0.2), 2.4);
  k.text(x, y + 9, "104", { size: 42, sans: true, weight: 700, anchor: "middle", fill: TEXT, keep: true });
  k.text(x, y + 29, "claims", { anchor: "middle", size: 12, fill: SOFT });
  k.text(592, 158, "55", { size: 24, sans: true, weight: 700, fill: hot(LEAF, 0.3), anchor: "middle" });
  k.text(592, 175, "verified", { size: 11, fill: SOFT, anchor: "middle" });
  k.text(164, 356, "46", { size: 24, sans: true, weight: 700, fill: hot(WOOD, 0.3), anchor: "end" });
  k.text(164, 373, "partial", { size: 11, fill: SOFT, anchor: "end" });
  k.text(268, 34, "2 hypotheses", { anchor: "end", size: 12, fill: hot(VIOLET, 0.3) });
  k.text(268, 52, "1 rejected", { anchor: "end", size: 12, fill: hot(CORAL, 0.3) });
};

/** The one equation every rotation is judged by, and the curve it draws. */
A["appendix-d"] = (k) => {
  const [x0, x1, y0] = [168, 612, 418];
  const lev = (t: number) => {
    const g = 1.05 ** t;
    return (2150 + 125 * (t - 28) - 6 * (t - 28) ** 2 - 300 * g) / (g - 1);
  };
  const [a, b] = [20, 40];
  const at = (t: number): P => [lerp(x0, x1, (t - a) / (b - a)), y0 - 24 - (lev(t) / lev(28)) * 178];
  k.grid(37);
  k.halo(at(28)[0], at(28)[1] + 30, 210, k.c, 0.36);
  const pts = range(21).map((i) => at(lerp(a, b, i / 20)));
  k.f(`${curve(pts)}L${x1} ${y0}L${x0} ${y0}z`, k.lin(0, 200, 0, y0, [[0, k.c, 0.34], [1, k.c, 0]]));
  k.s(`M${x0} ${y0}H630M${x0} ${y0}V206`, SOFT, 1.6, 0.7);
  if (!k.t) k.s(range(21).map((i) => `M${n(lerp(x0, x1, i / 20))} ${y0}v${i % 4 ? 5 : 9}`).join(""), SOFT, 1.2, 0.6);
  const [px, py] = at(28);
  k.s(`M${n(px)} ${n(py + 10)}V${y0}`, hot(k.c, 0.4), 1.8, 1, "4 6");
  k.s(`M${n(px - 74)} ${n(py)}H${n(px + 74)}`, TEXT, 1.4, 0.55);
  k.glow(() => {
    k.s(curve(pts), k.c, 3.4);
    k.dots([[px, py]], k.pick(7.5, 10), "#ffffff");
  }, 7);
  k.text(px, y0 + 24, "T*", { anchor: "middle", weight: 700, size: 17, fill: hot(k.c, 0.5) });
  k.text(x1, y0 + 24, "rotation age", { anchor: "end", size: 12, fill: MUTED });
  k.text(x0 + 10, 222, "land value", { size: 12, fill: MUTED });
  // The fraction, set by hand.
  if (k.t) {
    k.s("M196 86H262M196 104H262", k.c, 5);
    k.s("M300 95H590", TEXT, 3.4);
    k.s("M316 64H468M500 64H574M352 126H484M512 126H540", TEXT, 6, 0.75);
    return;
  }
  const big = { size: 23, sans: true, fill: TEXT, weight: 500 } as const;
  k.text(270, 103, "LEV(T) =", { ...big, anchor: "end", fill: hot(k.c, 0.35), weight: 650 });
  k.s("M288 95H584", TEXT, 1.8);
  k.text(436, 80, "R(T) \u2212 C \u00b7 (1 + r)^T", { ...big, anchor: "middle" });
  k.text(436, 127, "(1 + r)^T \u2212 1", { ...big, anchor: "middle" });
};

/** Twelve sources as twelve swatches of ground, each in the texture of its own data. */
A["appendix-e"] = (k) => {
  const [x0, y0, w, h, gap] = [146, 28, 110, 128, 12];
  const names = ["FIADB", "TreeMap", "3DEP", "SSURGO", "NHD", "LANDFIRE", "MTBS", "HURDAT2", "GEDI", "NAIP", "TTPT", "paid series"];
  const cs = [LEAF, LIFE, WOOD, BARK, SKY, "#e6cf6c", CORAL, SKY, VIOLET, LEAF, k.c, CORAL];
  k.halo(390, 230, 300, k.c, 0.16);
  const hill = (x: number, y: number) => Math.exp(-(((x - 44) / 36) ** 2) - ((y - 46) / 34) ** 2) + 0.6 * Math.exp(-(((x - 92) / 26) ** 2) - ((y - 84) / 30) ** 2);
  const rings = (ps: P[], r: number, c: string) => {
    k.dots(ps, r, c);
    k.dots(ps, r - k.pick(1.6, 2.6), deep(c, 0.09));
  };
  const inner: ((x: number, y: number, c: string) => void)[] = [
    // Plot clusters: one centre and three around it.
    (x, y, c) => rings([[34, 34], [80, 62], [36, 92]].flatMap(([a, b]) => [[0, 0], [0, -16], [14, 8], [-14, 8]].map(([p, q]): P => [x + a! + p!, y + b! + q!])), k.pick(5.8, 6.6), c),
    (x, y, c) => {
      for (const a of [0.25, 0.5, 0.9]) k.band(range(k.pick(26, 10)).map(() => `M${x + Math.floor(k.rnd() * 11) * 10} ${y + 5 + Math.floor(k.rnd() * 12) * 10}h9`).join(""), c, 9, a, true);
    },
    (x, y, c) => k.s(contours(hill, k.pick([0.12, 0.3, 0.5, 0.72, 0.9], [0.2, 0.5, 0.8]), 0, 0, w, h, k.pick(9, 6), k.pick(10, 6), ([a, b]) => [a + x, b + y]).join(""), c, 1.4),
    (x, y, c) => {
      const cells = voronoi([[22, 22], [76, 18], [48, 56], [96, 64], [18, 86], [64, 104], [100, 112]], [[0, 0], [w, 0], [w, h], [0, h]]);
      for (const m of [0, 1, 2]) k.b(cells.filter((_, i) => i % 3 === m).map((s) => poly(s.map(([a, b]): P => [a + x, b + y]), true)).join(""), deep(c, 0.12 + m * 0.12), c, 1.3);
    },
    (x, y, c) => k.s([[[10, 0], [26, 34], [54, 58], [62, 92], [58, 128]], [[104, 6], [86, 34], [54, 58]], [[4, 66], [34, 84], [62, 92]], [[110, 62], [84, 82], [62, 92]]].map((p) => curve(p.map(([a, b]): P => [a! + x, b! + y]))).join(""), c, 2.4),
    (x, y, c) => range(k.pick(6, 3)).forEach((i) => k.f(`${curve(range(5).map((q): P => [x + q * 27.5, y + 8 + i * k.pick(21, 42) + 7 * Math.sin(q * 1.5 + i)]))}V${y + h}H${x}z`, mix(c, i % 2 ? BARK : LEAF, 0.4), 0.16)),
    (x, y, c) => {
      k.halo(x + 56, y + 62, 60, c, 0.7);
      k.b(ring(x + 56, y + 62, 36, k.rnd, 0.2, 9), mix(c, INK, 0.62), c, 2);
      if (!k.t) k.s(ring(x + 54, y + 64, 20, k.rnd, 0.2, 8), hot(c, 0.4), 1.6);
    },
    (x, y, c) => {
      const tracks = [[[0, 118], [34, 84], [56, 50], [110, 14]], [[26, 128], [58, 92], [64, 46], [48, 0]], [[0, 74], [40, 62], [80, 74], [110, 102]]].map((p) => p.map(([a, b]): P => [a! + x, b! + y]));
      k.s(tracks.map((p) => curve(p)).join(""), c, 1.6, 0.8);
      k.dots(tracks.flatMap((p) => p.slice(1, 3)), 3.6, hot(c, 0.4));
    },
    // Laser footprints along the orbit.
    (x, y, c) => rings(range(k.pick(4, 3)).flatMap((i) => range(k.pick(6, 5)).map((q): P => [x + 12 + i * k.pick(21, 31) + q * 5, y + 13 + q * k.pick(17, 23)])), k.pick(4.6, 6.4), c),
    (x, y, c) => {
      for (const m of [0, 1, 2, 3]) k.dots(range(6).map((): P => [x + 12 + k.rnd() * 86, y + 12 + k.rnd() * 96]), 11 - m * 1.6, mix(c, INK, 0.66 - m * 0.15));
    },
    (x, y, c) => {
      const d = poly([[4, 88], [18, 74], [32, 80], [46, 52], [60, 60], [74, 36], [90, 46], [106, 26]].map(([a, b]): P => [a! + x, b! + y]));
      k.f(`${d}V${y + h}H${x + 4}z`, c, 0.16);
      k.s(d, c, 2.2);
    },
    (x, y, c) => {
      k.s([34, 68, 102, 136, 170, 204].map((q) => line(x + Math.min(q, w), y + Math.max(0, q - w), x + Math.max(0, q - h), y + Math.min(q, h))).join(""), c, 3, 0.32);
      k.b(`M${x + 38} ${y + 58}h34v28h-34zM${x + 44} ${y + 58}v-9a11 11 0 0 1 22 0v9`, deep(c, 0.4), hot(c, 0.25), 2.4);
    },
  ];
  const spot = (i: number): P => [x0 + (i % 4) * (w + gap), y0 + Math.floor(i / 4) * (h + gap + 6)];
  const tile = (i: number) => `M${spot(i)[0] + 9} ${spot(i)[1]}h${w - 18}q9 0 9 9v${h - 18}q0 9 -9 9h${18 - w}q-9 0 -9 -9v${18 - h}q0 -9 9 -9z`;
  const all = range(12).map(tile).join("");
  const fillAll = () => {
    for (const [i, draw] of inner.entries()) draw(...spot(i), cs[i]!);
  };
  if (k.t) {
    k.f(range(12).map((i) => box(...spot(i), w, h)).join(""), deep(k.c, 0.09));
    fillAll();
  } else {
    for (const i of inner.keys()) k.f(tile(i), deep(cs[i]!, 0.09));
    k.clip(all, fillAll);
  }
  for (const i of inner.keys()) {
    const [x, y] = spot(i);
    const c = cs[i]!;
    k.s(tile(i), c, 1.5, 0.85);
    k.text(x + 8, y + h - 9, names[i]!, { size: 11.5, weight: 700, fill: hot(c, 0.45) });
  }
};

/** Plot records stay behind the wall. What crosses it is one total for each county. */
A["appendix-f"] = (k) => {
  const sites = range(9).map((i): P => [((i % 3) + 0.5 + k.jit(0.24)) * 62, (Math.floor(i / 3) + 0.5 + k.jit(0.24)) * 86]);
  const lot: P[] = [[8, 14], [116, 0], [182, 30], [186, 176], [150, 250], [40, 258], [0, 190]];
  const cells = voronoi(sites, lot);
  const near = (p: P) => sites.reduce((b, s, i) => (Math.hypot(p[0] - s[0], p[1] - s[1]) < Math.hypot(p[0] - sites[b]![0], p[1] - sites[b]![1]) ? i : b), 0);
  const inside = (p: P) => lot.every((a, i) => {
    const b = lot[(i + 1) % lot.length]!;
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 420;
  });
  const plots: P[] = [];
  const sum = sites.map(() => 0);
  while (plots.length < 64) {
    const p: P = [k.rnd() * 186, 258 * k.rnd() ** 1.25];
    if (!inside(p)) continue;
    plots.push(p);
    sum[near(p)]!++;
  }
  const [ax, bx, top] = [104, 436, 118];
  const shift = (x: number) => (p: P | Side): P => [p[0] + x, p[1] + top];
  k.halo(200, 246, 180, LEAF, 0.24);
  k.halo(530, 246, 180, k.c, 0.34);
  k.s(cells.map((c) => poly(c.map(shift(ax)), true)).join(""), LEAF, 1.2, 0.45);
  // Each plot is a blur: its public place is not its true one.
  k.dots(plots.map(shift(ax)), k.pick(8.5, 10), LEAF, 0.2);
  k.dots(plots.map(shift(ax)), k.pick(2.6, 4), hot(LEAF, 0.3));
  const max = Math.max(...sum);
  for (const [i, c] of cells.entries()) k.b(poly(c.map(shift(bx)), true), mix(INK, k.c, 0.12 + (sum[i]! / max) * 0.6), hot(k.c, 0.25), 1.8);
  for (const [i, c] of cells.entries()) k.text(c.reduce((q, p) => q + p[0], 0) / c.length + bx, c.reduce((q, p) => q + p[1], 0) / c.length + top + 5, String(sum[i]), { anchor: "middle", weight: 700, size: 14, fill: "#ffffff" });
  // The wall, with one slot in it.
  const wx = 358;
  k.f(box(wx - 17, 40, 34, 400), k.lin(wx - 17, 0, wx + 17, 0, [[0, "#3a463c", 1], [0.45, "#1c261e", 1], [1, "#0e1510", 1]]));
  let brick = "";
  for (let i = 0; i < 16; i++) brick += `M${wx - 17} ${40 + i * 25}h34${i < 16 ? `M${wx + (i % 2 ? 6 : -6)} ${40 + i * 25}v25` : ""}`;
  k.s(brick, SOFT, 1.1, 0.35);
  k.s(`M${wx - 17} 40V440M${wx + 17} 40V440`, SOFT, 2, 0.8);
  k.glow(() => {
    k.f(poly([[wx + 17, 325], [bx + 26, 296], [bx + 26, 362], [wx + 17, 335]], true), k.lin(wx + 17, 0, bx + 26, 0, [[0, hot(k.c), 0.9], [1, k.c, 0.04]]));
    k.band(`M${wx - 17} 330H${wx + 17}`, hot(k.c, 0.7), k.pick(6, 9), 1, true);
  }, 5);
  k.halo(wx, 196, 84, CORAL, 0.5);
  k.glow(() => {
    k.s(`M${wx - 17} 186v-15a17 17 0 0 1 34 0v15`, hot(CORAL, 0.45), 6);
    k.b(`M${wx - 27} 186h54q5 0 5 5v38q0 5 -5 5h-54q-5 0 -5 -5v-38q0 -5 5 -5z`, mix(CORAL, INK, 0.42), hot(CORAL, 0.3), 2.4);
  }, 5);
  k.s(`M${wx} 206v12M${wx} 204h0`, "#ffffff", 5);
  k.text(196, 92, "plot records", { anchor: "middle", fill: hot(LEAF, 0.35) });
  k.text(530, 92, "county totals", { anchor: "middle", fill: hot(k.c, 0.4) });
  k.text(626, 466, "7 U.S.C. 2276", { anchor: "end", size: 12, fill: MUTED });
};

/** The words a forester measures with, drawn as a field-guide plate. */
A["appendix-g"] = (k) => {
  const g = 420;
  k.grid(36);
  k.halo(236, 230, 230, LEAF, 0.22);
  k.ground(g, 80, 640, SOFT, 0.5);
  k.pines([{ x: 236, y: g, h: 376 }], LEAF, { tiers: k.pick(8, 6), lit: 0.15 });
  // Diameter tape at breast height, 4.5 feet up.
  const by = g - 42;
  k.glow(() => {
    k.s(`M224 ${by}h24`, hot(WOOD, 0.3), 5);
    k.s(`M206 ${by}h-22M266 ${by}h22M190 ${by - 5}l-6 5l6 5M282 ${by - 5}l6 5l-6 5`, WOOD, 2);
  }, 4);
  k.s(`M160 ${g}V${by}M153 ${g}h14M153 ${by}h14`, SOFT, 1.6, 0.8);
  k.text(148, by + 26, "4.5 ft", { anchor: "end", size: 12 });
  k.text(296, by + 5, "DBH", { weight: 700, fill: hot(WOOD, 0.4) });
  // Three measures of the same wood.
  const x = 446;
  k.logEnd(x, 80, 45, WOOD, 5);
  k.s(`M${x - 45} 80h90`, hot(k.c, 0.4), 1.6, 1, "4 4");
  k.text(514, 76, "basal area", { weight: 700, fill: TEXT });
  k.text(514, 94, "the cut face", { size: 12, fill: MUTED });
  const cord = isometric(x + 12, 206, 13.5);
  const f = cuboid(cord, -1.6, -1.6, 0, 3.2, 6.4, 3.2);
  k.b(f.left + f.right + f.top, deep(BARK, 0.24), BARK, 1.6);
  let ends = "";
  let logs = "";
  for (let r = 0; r < 4; r++) {
    for (let q = 0; q < 4; q++) {
      const p = cord(-1.6 + 0.4 + q * 0.8, 4.8, 0.4 + r * 0.8);
      ends += disc(...p, 4.6, 5);
    }
    logs += line(...cord(1.6, 4.8, r * 0.8), ...cord(1.6, -1.6, r * 0.8));
  }
  k.s(logs, BARK, 1.4, 0.8);
  k.b(ends, deep(WOOD, 0.5), WOOD, 1.4);
  k.text(514, 216, "cord", { weight: 700, fill: TEXT });
  k.text(514, 234, "128 cubic feet", { size: 12, fill: MUTED });
  const at = isometric(x - 12, 350, 13.5);
  for (let i = 0; i < 5; i++) {
    const b = cuboid(at, -2.4, -1.4, i * 0.62, 5.2, 2.6, 0.42);
    k.b(b.left + b.right, deep(LEAF, 0.3), LEAF, 1.2);
    k.b(b.top, deep(LEAF, i === 4 ? 0.5 : 0.2), hot(LEAF, 0.1), 1.3);
  }
  k.text(514, 344, "MBF", { weight: 700, fill: TEXT });
  k.text(514, 362, "1,000 board feet", { size: 12, fill: MUTED });
};

/** Fifty-two registries and one lock file, as a card catalogue with a drawer pulled out. */
A["appendix-h"] = (k) => {
  const [x0, y0, w, h, cols, rows] = [138, 46, 37, 72, 13, 4];
  k.halo(400, 210, 290, k.c, 0.22);
  k.b(box(x0 - 14, y0 - 14, cols * w + 28, rows * h + 104), deep(BARK, 0.16), mix(BARK, INK, 0.2), 2);
  const open = 21;
  let [face, tag, knob] = ["", "", ""];
  for (let i = 0; i < cols * rows; i++) {
    if (i === open) continue;
    const [x, y] = [x0 + (i % cols) * w, y0 + Math.floor(i / cols) * h];
    face += box(x + 2, y + 2, w - 4, h - 4);
    tag += box(x + 8, y + 14, w - 16, 15);
    knob += `M${x + w / 2} ${y + 50}h0`;
  }
  k.b(face, deep(k.c, 0.13), mix(k.c, INK, 0.45), 1.2);
  if (!k.t) k.s(tag, SOFT, 1, 0.4);
  k.raw(`<path d="${knob}" stroke="${mix(WOOD, INK, 0.15)}" stroke-width="${k.pick(7, 9)}"/>`);
  // The lock file sits under them all.
  const ly = y0 + rows * h + 10;
  k.b(box(x0 + 2, ly, cols * w - 4, 58), deep(WOOD, 0.2), WOOD, 1.8);
  k.text(x0 + (cols * w) / 2 + 12, ly + 35, "franken-stack.lock", { anchor: "middle", weight: 700, fill: hot(WOOD, 0.4), size: 14 });
  k.b(`M${x0 + 30} ${ly + 27}h26v19h-26zM${x0 + 35} ${ly + 27}v-7a8 8 0 0 1 16 0v7`, deep(WOOD, 0.45), hot(WOOD, 0.2), 1.8);
  // The open drawer comes toward us, so everything on it is larger.
  const [ox, oy] = [x0 + (open % cols) * w, y0 + Math.floor(open / cols) * h];
  const [fx, fy, fw, fh] = [ox - 60, oy + 62, 150, 92];
  k.f(box(ox + 2, oy + 2, w - 4, h - 4), "#030503");
  k.b(poly([[ox + 2, oy + 4], [ox + w - 2, oy + 4], [fx + fw, fy], [fx, fy]], true), deep(k.c, 0.1), k.c, 1.4);
  for (let i = 1; i <= k.pick(9, 5); i++) {
    const t = i / k.pick(10, 6);
    const [a, b, y] = [lerp(ox + 5, fx + 8, t), lerp(ox + w - 5, fx + fw - 8, t), lerp(oy + 4, fy, t)];
    k.b(`M${n(a)} ${n(y + 14)}V${n(y - 15 * t - 5)}H${n(b)}V${n(y + 14)}z`, mix(INK, SOFT, 0.12 + t * 0.4), mix(SOFT, INK, 0.4 - t * 0.3), 1);
  }
  k.glow(() => k.b(box(fx, fy, fw, fh), deep(k.c, 0.32), hot(k.c, 0.35), 2.6), 7);
  k.b(box(fx + 13, fy + 14, fw - 26, 32), "#10170f", hot(k.c, 0.2), 1.4);
  k.text(fx + fw / 2, fy + 35, "refusals.toml", { anchor: "middle", weight: 700, fill: TEXT, size: 13 });
  if (k.t) k.s(`M${fx + 30} ${fy + 30}h${fw - 60}`, TEXT, 4);
  k.b(disc(fx + fw / 2, fy + 68, 9), mix(WOOD, INK, 0.2), hot(WOOD, 0.4), 2);
  k.text(626, 470, "one drawer for each registry", { anchor: "end", size: 12, fill: MUTED });
};

/** Exit code of every live refusal from 100 to 799; a dot is a number nothing uses. */
const REFUSALS = [
  ".83333333323.333333333333383338333363832333333323436443833333333684333333833333333333383333363633333",
  "..........333363368833363336333338333363863335873..77733336838337778576883777",
  ".7777777777777667777772767767776",
  ".33633333777737..33376633.................................................................333",
  ".373589373333378888887888868886333635638...........8855.....8898......65",
  ".768333373623373737337783666368",
  "38333333338336333333",
];
/** The refusal code table as seven switchboards, every live code lit in the colour of its exit. */
A["appendix-i"] = (k) => {
  const cs: Record<string, string> = { "2": SOFT, "3": CORAL, "4": WOOD, "5": VIOLET, "6": LEAF, "7": BARK, "8": SKY, "9": "#ffffff" };
  const [s, x0, y0] = [12, 101, 86];
  const at = (b: number): P => [x0 + (b % 4) * 135, y0 + Math.floor(b / 4) * 192];
  k.halo(390, 220, 310, k.c, 0.16);
  const lit = new Map<string, P[]>();
  let grid = "";
  let frame = "";
  for (const [b, row] of REFUSALS.entries()) {
    const [x, y] = at(b);
    frame += box(x - 11, y - 11, 9 * s + 22, 9 * s + 22);
    for (let r = 0; r < 10; r++) grid += `M${x} ${n(y + r * s)}h${n(9 * s + 0.1)}`;
    for (const [i, e] of [...row].entries()) if (e !== ".") (lit.get(e) ?? lit.set(e, []).get(e)!).push([x + (i % 10) * s, y + Math.floor(i / 10) * s]);
    k.text(x - 10, y - 20, `${b + 1}00`, { weight: 700, fill: TEXT, size: 14 });
  }
  k.b(frame, deep(k.c, 0.08), mix(k.c, INK, 0.45), 1.3);
  k.raw(`<path d="${grid}" stroke="${SOFT}" opacity=".28" stroke-width="2.6" stroke-dasharray="0 ${s}"/>`);
  k.glow(() => {
    for (const [e, ps] of lit) k.dots(ps, k.pick(4.2, 5.2), cs[e]!);
  }, 3);
  const [lx, ly] = at(7);
  k.text(lx - 10, ly - 20, "by exit", { size: 12, fill: SOFT });
  if (!k.t) for (const [i, e] of ["2", "3", "4", "5", "6", "7", "8", "9"].entries()) {
    const [x, y] = [lx + (i % 2) * 54, ly + 4 + Math.floor(i / 2) * 27];
    k.dots([[x, y]], k.pick(6, 8), cs[e]!);
    k.text(x + 14, y + 5, e, { weight: 700, size: 14, fill: hot(cs[e]!, 0.3) });
  }
  k.text(626, 446, "318 numbered codes, 27 of them retired", { anchor: "end", size: 12, fill: MUTED });
};

/* ---------- Library, questions, search ---------- */
/** The whole plan on two shelves: a spine for each section, as tall as the section is long. */
A.library = (k) => {
  const books = [{ p: 0, v: 4 }, ...LINES.flatMap(([p, list]) => list.map((v) => ({ p, v })))];
  const half = 29;
  const w = 16.6;
  const x0 = 134;
  k.halo(380, 230, 310, k.c, 0.18);
  const pulled = 27;
  for (const row of [0, 1]) {
    const base = 226 + row * 208;
    const by = new Map<number, { spine: string; lines: string }>();
    for (const [i, b] of books.slice(row * half, (row + 1) * half).entries()) {
      const h = 38 + Math.sqrt(b.v) * 3.75;
      const x = x0 + i * w;
      if (row * half + i === pulled) {
        k.f(box(x + 1, base - h, w - 2, h), "#030503");
        continue;
      }
      const g = by.get(b.p) ?? by.set(b.p, { spine: "", lines: "" }).get(b.p)!;
      g.spine += box(x + 1, base - h, w - 2.4, h);
      g.lines += `M${n(x + 4.5)} ${n(base - h + 9)}h${n(w - 9.4)}M${n(x + 4.5)} ${n(base - h + 14)}h${n(w - 9.4)}M${n(x + 4.5)} ${base - 11}h${n(w - 9.4)}`;
    }
    for (const [p, g] of by) {
      k.b(g.spine, k.lin(0, base - 170, 0, base, [[0, mix(PARTS[p]!, INK, 0.42), 1], [1, mix(PARTS[p]!, INK, 0.78), 1]]), PARTS[p]!, 1.4);
      if (!k.t) k.s(g.lines, hot(PARTS[p]!, 0.3), 1.5, 0.7);
    }
    k.b(box(x0 - 26, base + 1, half * w + 52, 11), deep(BARK, 0.4), mix(BARK, INK, 0.15), 1.4);
  }
  // Section 21 stands out of the row, open to be read.
  const b = books[pulled]!;
  const h = 38 + Math.sqrt(b.v) * 3.75;
  const x = x0 + pulled * w;
  k.halo(x + 8, 226 - h / 2 - 18, 100, PARTS[b.p]!, 0.75);
  k.glow(() => k.b(poly([[x - 2, 212 - h], [x + 20, 206 - h], [x + 20, 206], [x - 2, 212]], true), mix(PARTS[b.p]!, "#ffffff", 0.12), "#ffffff", 1.8), 7);
  k.text(620, 40, "58 entries", { anchor: "end", weight: 700, fill: TEXT, size: 15 });
  k.text(620, 470, "each spine as tall as its section is long", { anchor: "end", size: 12, fill: MUTED });
};

/** A path through the wood, seen from above, that bends into a question. The clearing is its point. */
A.questions = (k) => {
  const path: P[] = [[296, 150], [306, 98], [352, 66], [412, 66], [456, 100], [462, 154], [430, 200], [392, 236], [378, 280], [378, 322]];
  const dot: P = [378, 402];
  const fine: P[] = [];
  for (let i = 0; i < path.length - 1; i++) for (let j = 0; j < 5; j++) fine.push([lerp(path[i]![0], path[i + 1]![0], j / 5), lerp(path[i]![1], path[i + 1]![1], j / 5)]);
  fine.push(path.at(-1)!);
  const away = (p: P) => Math.min(...fine.map((q) => Math.hypot(p[0] - q[0], p[1] - q[1])));
  const size = k.pick([13, 17, 21], [19, 24, 29]);
  const crowns: P[][] = [[], [], []];
  for (let i = 0; i < 2600; i++) {
    const p: P = [80 + k.rnd() * 550, 8 + k.rnd() * 464];
    const s = i % 3;
    const r = size[s]!;
    const gap = Math.min(away(p) - 24, Math.hypot(p[0] - dot[0], p[1] - dot[1]) - 31);
    if (gap < r * 0.8 || crowns.some((list, q) => list.some((c) => Math.hypot(c[0] - p[0], c[1] - p[1]) < (r + size[q]!) * 0.8))) continue;
    crowns[s]!.push(p);
  }
  k.halo(380, 220, 290, k.c, 0.2);
  k.fade(() => {
    for (const [s, list] of crowns.entries()) {
      const r = size[s]!;
      const c = [mix(LEAF, k.c, 0.5), LEAF, mix(LEAF, SKY, 0.25)][s]!;
      k.dots(list.map(([x, y]) => [x + 3, y + 4]), r, INK, 0.7);
      k.dots(list, r, mix(c, INK, 0.72));
      k.dots(list.map(([x, y]) => [x - r * 0.16, y - r * 0.18]), r * 0.68, mix(c, INK, 0.56));
      k.dots(list.map(([x, y]) => [x - r * 0.3, y - r * 0.32]), r * 0.32, mix(c, INK, 0.3));
    }
  }, 372, 240, 330, 290);
  k.glow(() => {
    k.band(curve(path), k.c, k.pick(25, 29));
    k.dots([dot], k.pick(20, 23), k.c);
  }, 11);
  k.band(curve(path), hot(k.c, 0.72), 11);
  k.dots([dot], 11, hot(k.c, 0.72));
  k.s(curve(path), mix(k.c, INK, 0.35), 1.8, 0.8, "1 9");
};

/** A lens over a dark forest. The tree you asked for is the one that lights up. */
A.search = (k) => {
  const [x, y, R] = [364, 206, 142];
  k.halo(x, y, 270, k.c, 0.28);
  const row = (base: number, h: number, step: number, c: string) => {
    let d = "";
    for (let px = 84 + k.rnd() * step; px < 640; px += step) d += k.fir(px + k.jit(step * 0.2), base + k.jit(4), h * (0.8 + k.rnd() * 0.4), h * 0.4, k.pick(4, 3));
    k.b(d, deep(c, 0.1), mix(c, INK, 0.62), 1.2);
  };
  k.fade(() => {
    row(300, 88, k.pick(34, 54), LEAF);
    row(366, 112, k.pick(42, 66), LEAF);
    row(440, 142, k.pick(56, 82), LEAF);
  }, 380, 280, 340, 260);
  k.f(disc(x, y, R), "#07100d");
  k.f(disc(x, y, R), k.radial(x, y + 20, R, [[0, k.c, 0.34], [0.7, k.c, 0.12], [1, k.c, 0.05]]));
  k.clip(disc(x, y, R - 3), () => {
    k.b(k.fir(x - 98, y + 118, 168, 72, 5) + k.fir(x + 102, y + 122, 180, 76, 5), deep(LEAF, 0.18), mix(LEAF, INK, 0.45), 1.6);
    k.band(`M${x - R} ${y + 118}H${x + R}`, k.c, 1.6, 0.5);
    k.glow(() => k.pines([{ x, y: y + 118, h: 226 }], LIFE, { lit: 0.4, tiers: k.pick(7, 5) }), 8);
  });
  const a = rad(47);
  const [p, q, e] = [polar(x, y, R + 6, a), polar(x, y, R + 30, a), polar(x, y, R + 142, a)];
  k.band(line(...p, ...q), SOFT, 11);
  k.band(line(...q, ...e), mix(BARK, INK, 0.15), 25);
  k.band(line(...polar(x - 3, y - 4, R + 34, a), ...polar(x - 3, y - 4, R + 136, a)), hot(BARK, 0.25), 5, 0.7);
  k.glow(() => k.s(disc(x, y, R), hot(k.c, 0.35), 6), 7);
  k.s(arc(x, y, R - 14, rad(196), rad(248)), "#ffffff", 4, 0.55);
};

/* ---------- The public functions ---------- */
/** The accent of each part, used when the caller does not pass one. */
function accent(id: string) {
  if (id.startsWith("appendix")) return PARTS[8]!;
  const s = Number(id);
  if (!(s >= 1)) return id === "library" ? LEAF : id === "search" ? SKY : LIFE;
  return PARTS[[7, 13, 27, 30, 35, 40, 43].findIndex((next) => s < next) + 1]!;
}
export const hasArt = (id: string): boolean => Object.hasOwn(A, id);
/** A complete, decorative SVG for one plan entry (or "library", "questions", "search"). */
export function art(id: string, o: { colour?: string; detail?: "full" | "thumb" } = {}): string {
  const draw = A[id];
  if (!draw) throw Error(`No illustration for ${id}`);
  const colour = o.colour ?? accent(id);
  const thumb = o.detail === "thumb";
  // The key keeps definitions apart when one page holds many drawings, or one drawing twice.
  const key = `a${id.replace(/\W/g, "")}${thumb ? "t" : "f"}${colour.replace(/\W/g, "")}-`;
  unit = thumb ? 1 : 10;
  const kit = new Kit(colour, thumb, key, id);
  draw(kit);
  return kit.svg();
}
