import { expect, test } from "bun:test";
import { BufferGeometry, PMREMGenerator, ShaderMaterial, WebGLRenderer, WebGLRenderTarget } from "three";
import { copy, type Generator } from "./light";

// `reflections` builds what `fromScene` draws with before the call. It needs the generator to keep the blur's material
// and shapes from one set of targets to the next of the same size, as three.js r180 does.
test("the generator keeps its blur from one set of targets to the next", () => {
  const renderer = { compile: () => new Set() } as unknown as WebGLRenderer;
  const own = new PMREMGenerator(renderer) as unknown as Generator;
  own._setSize(256);
  const first = own._allocateTargets();
  expect(first).toBeInstanceOf(WebGLRenderTarget);
  const [blur, plane] = [own._blurMaterial, own._lodPlanes[0]];
  expect(blur).toBeInstanceOf(ShaderMaterial);
  expect(plane).toBeInstanceOf(BufferGeometry);
  // What `fromScene(room, sigma)` does first, with its default size.
  own._setSize(256);
  const second = own._allocateTargets();
  expect(second).not.toBe(first);
  expect(own._blurMaterial).toBe(blur);
  expect(own._lodPlanes[0]).toBe(plane);
});

// `compileShadows` copies each material the shadow map is drawn with, to build its program. The stand's shadow samples
// the baked trees, which three.js's own copy drops, with a warning on every page that draws the stand.
test("the copy that builds a shadow's program keeps the baked picture it samples, and warns of nothing", () => {
  const baked = new WebGLRenderTarget(4, 4);
  const m = new ShaderMaterial({ uniforms: { atlas0: { value: baked.texture }, n: { value: 3 } }, defines: { WIDE: 1 } });
  const warned: unknown[][] = [];
  const warn = console.warn;
  console.warn = (...a: unknown[]) => void warned.push(a);
  try {
    const made = copy(m) as ShaderMaterial;
    expect(made).not.toBe(m);
    expect(made.uniforms["atlas0"]!.value).toBe(baked.texture);
    expect(m.uniforms["atlas0"]!.value).toBe(baked.texture);
    expect(made.defines).toEqual({ WIDE: 1 });
    expect(warned).toEqual([]);
    // three.js's own copy leaves the picture out, and says so.
    expect((m.clone() as ShaderMaterial).uniforms["atlas0"]!.value).toBeNull();
    expect(warned).toHaveLength(1);
  } finally {
    console.warn = warn;
  }
});
