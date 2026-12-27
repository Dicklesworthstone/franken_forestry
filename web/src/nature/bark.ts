/**
 * Loblolly bark: thick, broken into tall plates by dark furrows, each plate built of thin scales, reddish brown where a
 * scale has just come off and grey where it has weathered. Drawn once on the graphics card as height, colour and the
 * way the surface faces. The tile is 0.6 m around the trunk and 1.2 m up it, and repeats without a seam.
 */
import {
  GLSL3,
  HalfFloatType,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  NoBlending,
  OrthographicCamera,
  PlaneGeometry,
  RawShaderMaterial,
  RepeatWrapping,
  Scene,
  UnsignedByteType,
  WebGLRenderTarget,
  type WebGLRenderer,
} from "three";
import { finish } from "../figures/lib";

export const BARK = { around: 0.6, up: 1.2, deep: 0.022 };

const HEAD = `precision highp float;
in vec2 at;
vec2 hash2(vec2 p) { p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3))); return fract(sin(p) * 43758.5453); }
float hash1(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5453); }
float noise(vec2 p, vec2 wrap) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  #define H(o) hash1(mod(i + o, wrap))
  return mix(mix(H(vec2(0, 0)), H(vec2(1, 0)), f.x), mix(H(vec2(0, 1)), H(vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p, vec2 wrap) {
  float s = 0.0, a = 0.5;
  for (int i = 0; i < 5; i++) { s += a * noise(p, wrap); p *= 2.0; wrap *= 2.0; a *= 0.5; }
  return s;
}
/* Distance to the nearest edge between cells, and a number for the cell. */
vec2 cells(vec2 p, vec2 wrap) {
  vec2 i = floor(p), f = fract(p), near, id; float best = 9.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(x, y), o = hash2(mod(i + g, wrap)) * 0.8 + 0.1, r = g + o - f; float d = dot(r, r);
    if (d < best) { best = d; near = r; id = mod(i + g, wrap); }
  }
  float edge = 9.0;
  for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
    vec2 g = vec2(x, y), o = hash2(mod(i + g, wrap)) * 0.8 + 0.1, r = g + o - f;
    if (dot(r - near, r - near) > 1e-5) edge = min(edge, dot(0.5 * (near + r), normalize(r - near)));
  }
  return vec2(edge, hash1(id + 7.0));
}`;
const SHAPE = `
/* Height of the bark, 0 in the furrows to 1 on the plates, with the plate's number and how fresh the surface is. */
vec4 bark(vec2 uv) {
  vec2 bend = vec2(fbm(uv * vec2(6.0, 6.0), vec2(6.0)) - 0.5, fbm(uv * vec2(6.0, 6.0) + 17.0, vec2(6.0)) - 0.5);
  vec2 fray = vec2(fbm(uv * vec2(30.0, 34.0), vec2(30.0, 34.0)) - 0.5, fbm(uv * vec2(30.0, 34.0) + 5.0, vec2(30.0, 34.0)) - 0.5);
  vec2 p = uv + bend * vec2(0.13, 0.10) + fray * vec2(0.055, 0.045);
  vec2 big = cells(p * vec2(8.0, 7.0), vec2(8.0, 7.0));
  vec2 half_ = cells(p * vec2(13.0, 11.0) + 2.3, vec2(13.0, 11.0));
  float rough = fbm(uv * vec2(24.0, 24.0), vec2(24.0));
  // Furrows open and close along their length, so some plates run together. Side to side they are only cracks.
  float open = smoothstep(0.30, 0.62, fbm(uv * vec2(9.0, 7.0) + 31.0, vec2(9.0, 7.0)));
  float furrow = smoothstep(0.0, 0.05 + 0.20 * open * rough + 0.05 * open, big.x);
  furrow *= mix(1.0, smoothstep(0.0, 0.07, half_.x) * 0.45 + 0.55, 0.8);
  // Thin scales lie over each other on a plate, each with a sharp lip.
  vec2 q = uv + bend * 0.12 + fray * 0.05;
  vec2 one = cells(q * vec2(21.0, 17.0) + 3.7, vec2(21.0, 17.0));
  vec2 two = cells(q * vec2(43.0, 31.0) + 9.1, vec2(43.0, 31.0));
  float scale = 0.6 * one.y + 0.4 * two.y;
  float crack = smoothstep(0.0, 0.05, two.x + 0.03 * rough);
  float h = furrow * (0.42 + 0.16 * big.y + 0.10 * half_.y + 0.26 * scale) + 0.10 * rough * furrow + 0.04 * rough;
  h -= (1.0 - crack) * 0.05 * furrow;
  return vec4(clamp(h, 0.0, 1.0), half_.y, one.y * 0.6 + two.y * 0.4, furrow);
}`;
const HEIGHT = `${HEAD}${SHAPE}
out vec4 colour;
void main() { colour = bark(at); }`;
const FINISH = `${HEAD}
uniform sampler2D shape; uniform vec2 texel; uniform vec3 size;
layout(location = 0) out vec4 colour; layout(location = 1) out vec4 facing;
void main() {
  vec4 s = texture(shape, at);
  float l = texture(shape, at - vec2(texel.x, 0.0)).r, r = texture(shape, at + vec2(texel.x, 0.0)).r;
  float d = texture(shape, at - vec2(0.0, texel.y)).r, u = texture(shape, at + vec2(0.0, texel.y)).r;
  vec3 n = normalize(vec3((l - r) * size.z / (2.0 * texel.x * size.x), (d - u) * size.z / (2.0 * texel.y * size.y), 1.0));
  // How much sky a point sees: less at the bottom of a furrow.
  float open = 0.0;
  for (int i = 0; i < 24; i++) {
    float a = float(i) * 2.39996, q = sqrt((float(i) + 0.5) / 24.0) * 0.035;
    open += clamp(1.0 - (texture(shape, at + vec2(cos(a), 0.5 * sin(a)) * q).r - s.r) * 1.6, 0.0, 1.0);
  }
  open /= 24.0;
  float grain = fbm(at * vec2(90.0, 40.0), vec2(90.0, 40.0));
  float stain = fbm(at * vec2(4.0, 5.0) + 3.0, vec2(4.0, 5.0));
  vec3 red = vec3(0.175, 0.105, 0.070), grey = vec3(0.178, 0.145, 0.120), fresh = vec3(0.270, 0.155, 0.095);
  vec3 c = mix(red, grey, smoothstep(0.25, 0.80, 0.35 * s.g + 0.35 * s.b + 0.5 * stain));
  c = mix(c, fresh, smoothstep(0.72, 0.95, s.b) * 0.55);
  c *= 0.55 + 0.80 * grain;
  c = mix(vec3(0.036, 0.026, 0.020), c, smoothstep(0.02, 0.62, s.r));
  colour = vec4(sqrt(c), s.r);
  facing = vec4(n * 0.5 + 0.5, open);
}`;
const FULL = `precision highp float; in vec3 position; out vec2 at; void main() { at = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

export const bakeBark = (renderer: WebGLRenderer, size: number) => finish(bakingBark(renderer, size));

/** The same in two steps, for `pace`: the height, then the colour and the facing. Each pass builds its program as it
 *  draws, so the two at once took over 50 ms at phone size with the processor slowed four times. The renderer's target
 *  is left as it was found between steps. */
export function* bakingBark(renderer: WebGLRenderer, size: number) {
  const make = (count: number, mips: boolean) => {
    const t = new WebGLRenderTarget(size, size * 2, {
      count,
      // The height needs finer steps than a byte has, or slopes come out as terraces.
      type: mips ? UnsignedByteType : HalfFloatType,
      depthBuffer: false,
      wrapS: RepeatWrapping,
      wrapT: RepeatWrapping,
      magFilter: LinearFilter,
      minFilter: mips ? LinearMipmapLinearFilter : LinearFilter,
      generateMipmaps: mips,
    });
    return t;
  };
  const height = make(1, false);
  const out = make(2, true);
  out.textures.forEach((t) => (t.anisotropy = 8));
  const plane = new PlaneGeometry(2, 2);
  const camera = new OrthographicCamera();
  const pass = (fragmentShader: string, uniforms: Record<string, { value: unknown }>, target: WebGLRenderTarget) => {
    const material = new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: FULL, fragmentShader, uniforms, blending: NoBlending, depthTest: false, depthWrite: false });
    const scene = new Scene();
    const mesh = new Mesh(plane, material);
    mesh.frustumCulled = false;
    scene.add(mesh);
    renderer.setRenderTarget(target);
    renderer.render(scene, camera);
    material.dispose();
  };
  let before = renderer.getRenderTarget();
  pass(HEIGHT, {}, height);
  renderer.setRenderTarget(before);
  yield;
  before = renderer.getRenderTarget();
  pass(FINISH, { shape: { value: height.texture }, texel: { value: [1 / size, 0.5 / size] }, size: { value: [BARK.around, BARK.up, BARK.deep] } }, out);
  renderer.setRenderTarget(before);
  plane.dispose();
  height.dispose();
  return { colour: out.textures[0]!, facing: out.textures[1]!, dispose: () => out.dispose() };
}
