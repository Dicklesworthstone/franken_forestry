import { WebGLRenderer } from "three";

/** Ask on the figure's own canvas. A browser may support WebGL but have no free contexts. */
export function rendererFor(canvas: HTMLCanvasElement, alpha = false, antialias = true) {
  const context = canvas.getContext("webgl2", { alpha, antialias, powerPreference: "high-performance" });
  return context && new WebGLRenderer({ canvas, context });
}
