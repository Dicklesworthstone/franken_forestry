import { expect, test } from "bun:test";
import { LinearFilter, LinearMipmapLinearFilter, RepeatWrapping, UnsignedByteType, WebGLRenderTarget, type Texture, type WebGLRenderer } from "three";
import { shed } from "./needles";

/** A renderer that records what `shed` asks of it. */
function recorder(bound: WebGLRenderTarget | null) {
  const calls: string[] = [];
  const copies: [Texture, Texture][] = [];
  const renderer = {
    getRenderTarget: () => bound,
    setRenderTarget: (t: WebGLRenderTarget | null) => {
      bound = t;
      calls.push("set");
    },
    initRenderTarget: (t: WebGLRenderTarget) => calls.push(`init ${t.width}x${t.height}`),
    copyTextureToTexture: (a: Texture, b: Texture) => {
      copies.push([a, b]);
      calls.push("copy");
    },
  } as unknown as WebGLRenderer;
  return { renderer, calls, copies, bound: () => bound };
}

test("a bake's textures go to a plain target sampled the same way, and the multisampled target is let go", () => {
  const drawn = new WebGLRenderTarget(1024, 512, {
    count: 2,
    samples: 4,
    type: UnsignedByteType,
    minFilter: LinearMipmapLinearFilter,
    magFilter: LinearFilter,
    generateMipmaps: true,
    wrapS: RepeatWrapping,
    wrapT: RepeatWrapping,
  });
  drawn.textures.forEach((t) => (t.anisotropy = 8));
  let gone = false;
  drawn.addEventListener("dispose", () => (gone = true));
  const before = new WebGLRenderTarget(4, 4);
  const r = recorder(before);

  const kept = shed(r.renderer, drawn);

  expect([kept.width, kept.height, kept.samples, kept.depthBuffer]).toEqual([1024, 512, 0, false]);
  expect(kept.textures).toHaveLength(2);
  for (const t of kept.textures)
    expect([t.type, t.format, t.minFilter, t.magFilter, t.wrapS, t.wrapT, t.anisotropy, t.generateMipmaps]).toEqual([
      UnsignedByteType, drawn.texture.format, LinearMipmapLinearFilter, LinearFilter, RepeatWrapping, RepeatWrapping, 8, true,
    ]);
  // Each texture into its own place, after the plain target is made, and the renderer's target bound again after.
  expect(r.copies.map(([a, b]) => [drawn.textures.indexOf(a), kept.textures.indexOf(b)])).toEqual([[0, 0], [1, 1]]);
  expect(r.calls).toEqual(["init 1024x512", "copy", "copy", "set"]);
  expect(r.bound()).toBe(before);
  expect(gone).toBe(true);
});

test("a bake that clamps keeps clamping", () => {
  const drawn = new WebGLRenderTarget(64, 64, { count: 2, samples: 4, minFilter: LinearMipmapLinearFilter, generateMipmaps: true });
  const kept = shed(recorder(null).renderer, drawn);
  for (const t of kept.textures) expect([t.wrapS, t.wrapT]).toEqual([drawn.texture.wrapS, drawn.texture.wrapT]);
  expect(kept.texture.wrapS).not.toBe(RepeatWrapping);
});
