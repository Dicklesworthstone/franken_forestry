/** Building for the dispatch scene: shapes merged into a few big meshes, each part with its own colour and finish. */
import { BoxGeometry, BufferAttribute, BufferGeometry, Color, CylinderGeometry, Matrix4, Quaternion, SphereGeometry, Vector3 } from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { LIVERY, SIZES } from "../machines/fleet";
import type { Piece } from "../machines/parts";
import { logMesh } from "../machines/truck";
import type { Kind } from "./haul";
import { rng } from "./lib";

export const UP = new Vector3(0, 1, 0);
export interface Look {
  /** Light the surface gives off, 0 to 1. */
  glow?: number;
  rough?: number;
  /** 1 sheet ribs, 2 windows, 3 stacked boards, 4 panels, 5 red and white bands, 6 bare metal, 7 bark, 8 a sawn end, 9 a truck's own
   * colour, 10 an open door, 11 louvres, 12 welded rings, 13 lapped siding. */
  pattern?: number;
  /** The colour of a tube's ends. */
  cap?: string;
  turn?: number;
  seg?: number;
}
export class Kit {
  private parts: BufferGeometry[] = [];
  /** Which mill's power the part's lights run on; 0 for none. */
  zone = 0;
  base = new Matrix4();
  add(g: BufferGeometry, colour: string, m: Matrix4 | null, o: Look = {}) {
    const n = g.getAttribute("position").count;
    const c = new Color(colour);
    const cap = o.cap ? new Color(o.cap) : c;
    const col = new Float32Array(n * 3);
    const look = new Float32Array(n * 4);
    const nor = g.getAttribute("normal");
    for (let i = 0; i < n; i++) {
      (o.cap && Math.abs(nor.getY(i)) > 0.9 ? cap : c).toArray(col, i * 3);
      look.set([o.glow ?? 0, o.rough ?? 0.8, o.pattern ?? 0, this.zone], i * 4);
    }
    g.setAttribute("color", new BufferAttribute(col, 3));
    g.setAttribute("look", new BufferAttribute(look, 4));
    if (m) g.applyMatrix4(m);
    g.applyMatrix4(this.base);
    this.parts.push(g);
  }
  /** A box standing on y. */
  box(x: number, y: number, z: number, w: number, h: number, d: number, colour: string, o: Look = {}) {
    const g = new BoxGeometry(w, h, d);
    const uv = g.getAttribute("uv") as BufferAttribute;
    const size = [[d, h], [d, h], [w, d], [w, d], [w, h], [w, h]];
    for (let i = 0; i < uv.count; i++) {
      const [a, b] = size[Math.floor(i / 4)]!;
      uv.setXY(i, uv.getX(i) * a!, uv.getY(i) * b!);
    }
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y + h / 2, z);
    this.add(g, colour, m, o);
    return this;
  }
  /** An upright cylinder or cone standing on y. */
  drum(x: number, y: number, z: number, r: number, h: number, colour: string, o: Look & { top?: number } = {}) {
    const seg = o.seg ?? 16;
    const g = new CylinderGeometry(o.top ?? r, r, h, seg, 1);
    const uv = g.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * Math.PI * 2 * r, uv.getY(i) * h);
    this.add(g, colour, new Matrix4().makeTranslation(x, y + h / 2, z), o);
    return this;
  }
  dome(x: number, y: number, z: number, r: number, h: number, colour: string, o: Look = {}) {
    const g = new SphereGeometry(r, 14, 6, 0, Math.PI * 2, 0, Math.PI / 2);
    this.add(g, colour, new Matrix4().makeScale(1, h / r, 1).setPosition(x, y, z), o);
  }
  /** A round or square bar between two points. */
  tube(a: Vector3, b: Vector3, r: number, colour: string, o: Look = {}) {
    const len = a.distanceTo(b);
    const g = new CylinderGeometry(r, r, len, o.seg ?? 7, 1);
    const uv = g.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * 6.28 * r, uv.getY(i) * len);
    const q = new Quaternion().setFromUnitVectors(UP, b.clone().sub(a).normalize());
    this.add(g, colour, new Matrix4().compose(a.clone().lerp(b, 0.5), q, new Vector3(1, 1, 1)), o);
    return this;
  }
  /** A gabled roof over w by d, its ridge along x, standing on y, with eaves. */
  gable(x: number, y: number, z: number, w: number, h: number, d: number, colour: string, wall: string, o: Look = {}) {
    const e = 0.7;
    const hw = w / 2 + e;
    const hd = d / 2 + e;
    const drop = (h / (d / 2)) * e;
    const slope = Math.hypot(hd, h + drop);
    const g = new BufferGeometry();
    const p: number[] = [];
    const uv: number[] = [];
    const quad = (v: number[][], t: number[][]) => {
      for (const k of [0, 1, 2, 0, 2, 3]) {
        p.push(...v[k]!);
        uv.push(...t[k]!);
      }
    };
    const t = [[0, 0], [w, 0], [w, slope], [0, slope]];
    quad([[-hw, -drop, hd], [hw, -drop, hd], [hw, h, 0], [-hw, h, 0]], t);
    quad([[hw, -drop, -hd], [-hw, -drop, -hd], [-hw, h, 0], [hw, h, 0]], t);
    g.setAttribute("position", new BufferAttribute(new Float32Array(p), 3));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(uv), 2));
    g.computeVertexNormals();
    g.setIndex(Array.from({ length: p.length / 3 }, (_, i) => i));
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y, z);
    this.add(g, colour, m, { rough: 0.42, pattern: 1, ...o });
    const tri = new BufferGeometry();
    const s = w / 2;
    tri.setAttribute("position", new BufferAttribute(new Float32Array([s, 0, d / 2, s, 0, -d / 2, s, h, 0, -s, 0, -d / 2, -s, 0, d / 2, -s, h, 0]), 3));
    tri.setAttribute("uv", new BufferAttribute(new Float32Array(12), 2));
    tri.computeVertexNormals();
    tri.setIndex([0, 1, 2, 3, 4, 5]);
    this.add(tri, wall, m, { rough: 0.8 });
  }
  /** A pile of logs along x, standing on y, its sides stepping in as it rises. `one` is a single log, `round` a bundle held in a grapple. */
  pile(...a: Parameters<Kit["piling"]>) {
    for (const _ of this.piling(...a));
  }
  /** `pile` half a pile at a time: it yields after the logs whose thick ends lie one way. */
  *piling(x: number, y: number, z: number, len: number, wide: number, high: number, kind: Kind, seed: number, o: { turn?: number; one?: boolean; round?: boolean } = {}) {
    const u = rng(seed);
    const [thin, spread] = SIZES[kind];
    const R = thin + spread * 0.55;
    const logs = [];
    if (o.one) logs.push({ butt: 0.205, top: 0.165, ends: [[0, 0.19], [0, 0.19]] as [[number, number], [number, number]], mass: 0, seed: u() });
    const across = (j: number, n: number) => (o.round ? Math.max(1, Math.round((wide * Math.sqrt(Math.max(0, 1 - ((2 * R * (1 + j * 1.7)) / high - 1) ** 2))) / (2 * R))) : n - 1 - Math.floor(u() * 2.4));
    for (let j = 0, n = o.round ? across(0, 0) : Math.floor(wide / (2 * R)); !o.one && R * (2 + j * 1.7) < high + (o.round ? R : 0) && (o.round || n > 2); j++, n = across(j, n))
      for (let i = 0; i < n; i++) {
        const butt = thin + spread * u();
        const at = (): [number, number] => [(i - (n - 1) / 2) * 2 * R + (u() - 0.5) * 0.07, R + j * R * 1.7 + (u() - 0.5) * 0.05];
        logs.push({ butt, top: butt * (0.55 + 0.12 * u()), ends: [at(), at()] as [[number, number], [number, number]], mass: 0, seed: u() });
      }
    // Half the butts lie one way and half the other.
    const m = new Matrix4().makeRotationY(o.turn ?? 0).setPosition(x, y, z);
    for (const way of [0, 1]) {
      const half = logs.filter((_, i) => i % 2 === way);
      if (!half.length) continue;
      if (way) yield;
      this.logs(logMesh(half, kind === "pulp" ? 6 : 8, 2).g, m.clone().multiply(new Matrix4().makeRotationY(way * Math.PI)).multiply(new Matrix4().makeScale(len / 12.8, 1, 1)));
    }
  }
  /** Logs from the truck's own loader of logs: bark round the outside, rings on the ends. */
  logs(g: BufferGeometry, m: Matrix4 | null = null) {
    const mark = g.getAttribute("mark");
    const n = mark.count;
    const [col, look] = [new Float32Array(n * 3), new Float32Array(n * 4)];
    const uv = g.getAttribute("uv") as BufferAttribute;
    for (let i = 0; i < n; i++) {
      const seed = mark.getZ(i);
      const bark = mark.getX(i) > 1.5;
      const v = 0.75 + 0.5 * ((seed * 7.3) % 1);
      col.set(bark ? [0.15 * v, 0.1 * v, 0.07 * v] : [0.6 * (0.85 + 0.2 * ((seed * 3.1) % 1)), 0.38, 0.17], i * 3);
      look.set([0, 0.95, bark ? 7 : 8, this.zone], i * 4);
      if (!bark) uv.setXY(i, mark.getX(i), mark.getY(i));
    }
    g.setAttribute("color", new BufferAttribute(col, 3));
    g.setAttribute("look", new BufferAttribute(look, 4));
    g.deleteAttribute("mark");
    g.deleteAttribute("around");
    this.bare(g, m);
  }
  /** Parts made for the close-up machines. */
  take(piece: Piece, m: Matrix4 | null = null) {
    const from = piece.build();
    const n = from.getAttribute("position").count;
    const [tone, look0, nor] = [from.getAttribute("tone"), from.getAttribute("look"), from.getAttribute("normal")];
    const [col, look, normal] = [new Float32Array(n * 3), new Float32Array(n * 4), new Float32Array(n * 3)];
    const livery = new Color(LIVERY);
    // Straight from the arrays Piece.build makes, read as getX reads them: tone and look in bytes over 255, normals in
    // signed bytes over 127. Through getX, with a few small arrays made for each point, this was most of the time a
    // close-up part took.
    const [t, l0, n0] = [tone.array, look0.array, nor.array];
    if (!(t instanceof Uint8Array && l0 instanceof Uint8Array && n0 instanceof Int8Array && tone.normalized && look0.normalized && nor.normalized))
      throw Error("A piece's tone, look and normals are not in the bytes Piece.build makes");
    for (let i = 0, j = 0, q = 0; i < n; i++, j += 3, q += 4) {
      const r = (t[j]! / 255) ** 2;
      const g = (t[j + 1]! / 255) ** 2;
      const b = (t[j + 2]! / 255) ** 2;
      const own = Math.abs(r - livery.r) + Math.abs(g - livery.g) + Math.abs(b - livery.b) < 0.01;
      col[j] = own ? 1 : r;
      col[j + 1] = own ? 1 : g;
      col[j + 2] = own ? 1 : b;
      look[q] = l0[q + 3]! / 255;
      look[q + 1] = l0[q]! / 255;
      look[q + 2] = own ? 9 : l0[q + 1]! / 255 > 0.5 ? 6 : 0;
      look[q + 3] = this.zone;
      normal[j] = Math.max(n0[j]! / 127, -1);
      normal[j + 1] = Math.max(n0[j + 1]! / 127, -1);
      normal[j + 2] = Math.max(n0[j + 2]! / 127, -1);
    }
    const g = new BufferGeometry();
    g.setAttribute("position", from.getAttribute("position"));
    g.setAttribute("normal", new BufferAttribute(normal, 3));
    g.setAttribute("uv", new BufferAttribute(new Float32Array(n * 2), 2));
    g.setAttribute("color", new BufferAttribute(col, 3));
    g.setAttribute("look", new BufferAttribute(look, 4));
    this.bare(g, m);
  }
  private bare(g: BufferGeometry, m: Matrix4 | null) {
    if (!g.index) g.setIndex(Array.from({ length: g.getAttribute("position").count }, (_, i) => i));
    if (m) g.applyMatrix4(m);
    g.applyMatrix4(this.base);
    this.parts.push(g);
  }
  build() {
    const g = mergeGeometries(this.parts, false);
    if (!g) throw Error("Parts did not merge");
    this.parts.forEach((p) => p.dispose());
    this.parts = [];
    return g;
  }
}
export const V = (x: number, y: number, z: number) => new Vector3(x, y, z);
