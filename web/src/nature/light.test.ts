import { expect, test } from "bun:test";
import { BufferGeometry, PMREMGenerator, ShaderMaterial, WebGLRenderer, WebGLRenderTarget } from "three";
import type { Generator } from "./light";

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
