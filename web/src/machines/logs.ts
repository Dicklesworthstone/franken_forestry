/**
 * Loose logs, each a body of its own. Rust says where every one lies and how it is turned, and gives its length and the
 * radius at each end. The bark and the sawn ends are the ones on the truck's load.
 */
import { DynamicDrawUsage, GLSL3, InstancedBufferAttribute, InstancedBufferGeometry, Float32BufferAttribute, Mesh, NoBlending, RawShaderMaterial, type Object3D, type WebGLRenderer } from "three";
import { BARK, bakeBark } from "../nature/bark";
import type { Workshop } from "./metal";
import { LOG_F } from "./truck";

const TAU = Math.PI * 2;
/* `spot` is the share of the length, the angle round the log, and 2 on the bark, 1 at the rim of an end, 0 at its middle. */
const PLACE = `precision highp float;
in vec3 position; in vec3 middle; in vec4 turn, size; in float seed;
uniform mat4 modelMatrix, viewMatrix, projectionMatrix;
vec3 whirl(vec3 p) { return p + 2.0 * cross(turn.xyz, cross(turn.xyz, p) + turn.w * p); }
float wave(float a, float t) { return 1.0 + 0.022 * sin(3.0 * a + seed * 40.0 + t * 5.0) + 0.014 * sin(5.0 * a + t * 11.0 + seed * 9.0); }
vec3 shape() {
  float t = position.x, a = position.y, r = mix(size.z, size.w, t) * wave(a, t) * min(position.z, 1.0);
  return vec3(cos(a) * r, sin(a) * r, mix(-size.x, size.y, t));
}`;
const LOG_V = `${PLACE}
out vec3 vw, vn, vt, ve; out vec2 vb;
void main() {
  float t = position.x, a = position.y; bool side = position.z > 1.5;
  vec4 w = modelMatrix * vec4(whirl(shape()) + middle, 1.0);
  vec3 n = side ? vec3(cos(a), sin(a), 0.0) : vec3(0.0, 0.0, t > 0.5 ? 1.0 : -1.0);
  vw = w.xyz; vn = mat3(modelMatrix) * whirl(n); vt = mat3(modelMatrix) * whirl(side ? vec3(-sin(a), cos(a), 0.0) : vec3(0.0, 1.0, 0.0));
  float wraps = max(1.0, floor(6.2832 * size.z / ${(BARK.around * 0.62).toFixed(4)} + 0.5));
  vb = vec2(a / 6.2832 * wraps + seed * 7.0, t * (size.x + size.y) / ${(BARK.up * 0.62).toFixed(4)} + seed * 3.0);
  ve = side ? vec3(2.0, 0.0, seed) : vec3(position.z, a, seed * 10.0 + t);
  gl_Position = projectionMatrix * viewMatrix * w;
}`;
const CAST = `${PLACE}
void main() { gl_Position = projectionMatrix * viewMatrix * modelMatrix * vec4(whirl(shape()) + middle, 1.0); }`;

export class Logs {
  readonly mesh: Mesh<InstancedBufferGeometry, RawShaderMaterial>;
  private readonly shape = new InstancedBufferGeometry();
  private readonly skins: ReturnType<typeof bakeBark>;
  private middles!: InstancedBufferAttribute;
  private turns!: InstancedBufferAttribute;

  constructor(shop: Workshop, parent: Object3D, renderer: WebGLRenderer, detail: number, sides: number) {
    const spots: number[] = [];
    const rings = 6;
    for (let i = 0; i < rings; i++)
      for (let k = 0; k < sides; k++)
        // Counted so that the bark faces out.
        for (const [di, dk] of [[0, 0], [0, 1], [1, 1], [0, 0], [1, 1], [1, 0]] as const) spots.push((i + di) / rings, ((k + dk) / sides) * TAU, 2);
    for (const t of [0, 1])
      for (let k = 0; k < sides; k++) {
        const rim = (j: number) => spots.push(t, (j / sides) * TAU, 1);
        spots.push(t, ((k + 0.5) / sides) * TAU, 0);
        rim(t ? k : k + 1);
        rim(t ? k + 1 : k);
      }
    this.shape.setAttribute("position", new Float32BufferAttribute(spots, 3));
    this.skins = bakeBark(renderer, detail);
    const material = new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: LOG_V,
      fragmentShader: LOG_F,
      uniforms: { ...shop.shared, barkColour: { value: this.skins.colour }, barkFacing: { value: this.skins.facing }, open: { value: 0.8 } },
      blending: NoBlending,
    });
    this.size([]);
    this.mesh = new Mesh(this.shape, material);
    this.mesh.frustumCulled = false;
    parent.add(this.mesh);
    shop.also(this.mesh, CAST);
  }
  /** Four numbers a log: how far its thick and thin ends are from the middle of its weight, and both radii. */
  size(sizes: ArrayLike<number>) {
    const n = sizes.length / 4;
    const fresh = (width: number) => {
      const a = new InstancedBufferAttribute(new Float32Array(Math.max(1, n) * width), width);
      a.setUsage(DynamicDrawUsage);
      return a;
    };
    this.middles = fresh(3);
    this.turns = fresh(4);
    this.shape.setAttribute("middle", this.middles);
    this.shape.setAttribute("turn", this.turns);
    this.shape.setAttribute("size", new InstancedBufferAttribute(n ? Float32Array.from(sizes) : new Float32Array(4), 4));
    this.shape.setAttribute("seed", new InstancedBufferAttribute(Float32Array.from({ length: Math.max(1, n) }, (_, i) => (i * 0.618034 + 0.13) % 1), 1));
    this.shape.instanceCount = n;
  }
  /** Eight numbers a log: x, y, z, its turn as x, y, z, w, and one this does not need. */
  move(places: ArrayLike<number>) {
    const [m, t] = [this.middles.array, this.turns.array];
    for (let i = 0; i < this.shape.instanceCount; i++) {
      for (let k = 0; k < 3; k++) m[i * 3 + k] = places[i * 8 + k]!;
      for (let k = 0; k < 4; k++) t[i * 4 + k] = places[i * 8 + 3 + k]!;
    }
    this.middles.needsUpdate = this.turns.needsUpdate = true;
  }
  dispose() {
    this.shape.dispose();
    this.mesh.material.dispose();
    this.skins.dispose();
  }
}
