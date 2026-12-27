import { WebGLRenderer } from "three";
import { breathe } from "./lib";

/** Ask on the figure's own canvas. A browser may support WebGL but have no free contexts. Opening the context and
 *  setting three.js up on it took over 20 ms each at phone size with the processor slowed four times, so three.js
 *  starts after a turn of `rest`'s. */
export async function rendererFor(canvas: HTMLCanvasElement, alpha = false, antialias = true, rest: () => Promise<void> = breathe) {
  const context = canvas.getContext("webgl2", { alpha, antialias, powerPreference: "high-performance" });
  if (!context) return null;
  await rest();
  return new WebGLRenderer({ canvas, context });
}
