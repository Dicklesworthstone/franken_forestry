/**
 * Measures how tall each figure is once it has drawn itself, at a phone's, a tablet's and a desktop's width, and writes
 * heights.json. The page keeps that much room free, so nothing jumps when a figure loads: Safari does not hold the
 * reader's place when something above it grows.
 *
 *   bun src/heights.ts http://127.0.0.1:8787     # a preview of the built site
 */
import { chromium } from "playwright-core";

const base = process.argv[2] ?? "http://127.0.0.1:8787";
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-gl=angle", "--use-angle=metal", "--enable-gpu"] });
const heights: Record<string, number[]> = {};
await Promise.all(
  ([[393, 800], [780, 1000], [1440, 900]] as const).map(async ([width, height], i) => {
    const page = await browser.newPage({ viewport: { width, height } });
    await page.goto(base, { waitUntil: "load" });
    // Dispatch and the paired rotations already occupy their final space in the HTML.
    // A single tablet height would shift the next section when the columns reflow.
    const ids = await page.locator("figure.fig[data-fig]:not([data-fig=haul], [data-fig=rotation])").evaluateAll((all) => all.map((e) => e.id));
    for (const id of ids) {
      await page.evaluate((x) => document.getElementById(x)!.scrollIntoView({ block: "start", behavior: "instant" }), id);
      // Until a figure says it is drawn, its height is the room this file kept for it, so that reading would only repeat
      // the last one. It is read once the figure is ready and its height has held still for a second.
      await page.waitForFunction((x) => document.getElementById(x)!.hasAttribute("data-ready"), id, { timeout: 20_000 });
      const h = await page.evaluate(async (x) => {
        const body = document.querySelector<HTMLElement>(`#${x} > .fig-body`)!;
        body.style.minHeight = "0";
        const t0 = performance.now();
        let last = -1;
        let since = t0;
        while (performance.now() - t0 < 8_000) {
          const now = Math.round(body.getBoundingClientRect().height);
          if (now !== last) [last, since] = [now, performance.now()];
          else if (performance.now() - since >= 1000) break;
          await new Promise((r) => setTimeout(r, 125));
        }
        return last;
      }, id);
      if (h > 0) (heights[id.slice(4)] ??= [])[i] = h;
    }
    await page.close();
  }),
);
await browser.close();
const lines = Object.entries(heights).map(([name, all]) => ` "${name}": ${JSON.stringify(all).replaceAll(",", ", ")}`);
await Bun.write(new URL("heights.json", import.meta.url), `{\n${lines.join(",\n")}\n}\n`);
console.log(heights);
