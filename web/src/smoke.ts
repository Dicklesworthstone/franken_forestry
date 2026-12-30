/**
 * Drives a running site in Chrome, Firefox or WebKit. Check the figures, controls,
 * search, palette, phone layout and actual image sizes on the share cards.
 *
 *   bun run smoke                                    # the local preview
 *   bun run smoke http://127.0.0.1:8787 firefox      # also accepts webkit
 *   bun run smoke https://franken-forestry.com       # a deployment
 */
import assert from "node:assert/strict";
import { chromium, firefox, webkit, type Page } from "playwright-core";

const base = new URL(process.argv[2] ?? "http://localhost:8787").origin;
const name = process.argv[3] ?? "chrome";
assert(name === "chrome" || name === "firefox" || name === "webkit", "Choose chrome, firefox or webkit");
const browser = name === "chrome"
  ? await chromium.launch({
      channel: "chrome",
      headless: true,
      args: ["--use-gl=angle", "--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"],
    })
  : await (name === "firefox" ? firefox : webkit).launch({ headless: true });
const errors: string[] = [];
let beacons = 0;
const watch = async (page: Page) => {
  // On the real site every page asks for Cloudflare's analytics beacon (site.js). Answered here with nothing, so a check
  // of a deployment, about a hundred pages over the three browsers, counts no visits.
  await page.route("https://static.cloudflareinsights.com/**", (route) => {
    beacons++;
    return route.fulfill({ status: 200, contentType: "text/javascript", body: "" });
  });
  /** When WebKit last said it could not load one of the site's own files. */
  let cut = -Infinity;
  const cutOff = (said: string) => said.includes(new URL(base).host) && said.endsWith("due to access control checks.");
  page.on("console", (m) => {
    if (m.type() === "error" && cutOff(m.text())) cut = Date.now();
    // A draw the driver refuses leaves its part of the picture empty and throws nothing; only ANGLE says so. So it was
    // that the biophysical stand drew no shadows at all.
    if (/GL_INVALID_[A-Z_]+/.test(m.text())) errors.push(`${page.url()}: ${m.text()}`);
  });
  page.on("pageerror", (e) => {
    // WebKit says this of the site's own files when a download starts just as the page is left, even if the page caught it.
    if (cutOff(e.message)) return;
    // A worker that starts then, one of whose files is cut off that way, fails to start, and WebKit says so as well.
    if (e.message === "Importing a module script failed." && Date.now() - cut < 1000) return;
    errors.push(`${page.url()}: ${e.message}`);
  });
  page.on("response", (r) => {
    if (r.status() >= 400 && !r.url().endsWith("/no-such-page/")) errors.push(`${r.status()} ${r.url()}`);
  });
  return page;
};
const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
const mounted = async (page: Page, id: string) => {
  await page.evaluate((x) => document.getElementById(x)!.scrollIntoView({ block: "center", behavior: "instant" }), id);
  await page.locator(`#${id}[data-ready]`).waitFor({ timeout: 20_000 }).catch(() => {
    throw Error(`${id} did not mount`);
  });
};
/** Sets a slider the way a drag does. */
const slide = (page: Page, fig: string, name: string, value: number) =>
  page.evaluate(
    ([f, n, v]) => {
      const input = document.querySelector<HTMLInputElement>(`#${f} [data-range="${n}"] input`)!;
      input.value = String(v);
      input.dispatchEvent(new Event("input", { bubbles: true }));
    },
    [fig, name, value] as const,
  );

/** Check the current plan. The best price is visible even before the first move. */
async function dispatch(page: Page) {
  const figure = page.locator("#fig-haul");
  const sum = figure.locator("[data-sum]");
  const total = async (cents: number | "") => assert.equal(await sum.getAttribute("data-sum"), String(cents));
  const best = figure.locator("[data-best]");
  const reset = figure.locator("[data-reset]");
  assert.equal(await figure.locator("[data-load]").count(), 12);
  await total(776640);

  const truck = figure.locator("[data-load=T01]");
  await truck.press("Enter");
  assert.equal(await truck.getAttribute("aria-pressed"), "true");
  assert(await figure.locator("[data-drop=Ridge]").isDisabled());
  const fork = figure.locator("[data-drop=Fork]");
  await fork.press("Enter");
  assert(await truck.evaluate((el) => el === document.activeElement), "Keyboard focus lost after sending T01");
  await total(771642);
  await figure.locator("[data-load=T02]").press("Enter");
  assert(await fork.isDisabled(), "Fork should be full");
  await reset.click();
  await total(776640);

  for (const [mill, fit] of [["Fork", 11], ["Valley", 10]] as const) {
    const gate = figure.locator(`[data-gate=${mill}]`);
    await gate.click();
    await total("");
    assert((await figure.locator(".answer").innerText()).replace(/\s+/g, " ").includes(`${fit} of the 12 loads fit`));
    await gate.click();
    await total(776640);
  }
  await figure.locator("[data-gate=Ridge]").click();
  await total("");
  assert.match(await truck.innerText(), /Waiting/);
  assert.match((await truck.getAttribute("aria-label"))!, /^T01 Waiting at Ridge, closed, [\d.,]+ tons of [a-z]/);
  await best.click();
  await total(761351);
  await reset.click();
  await best.click();
  await total(917280);
  assert.equal(await figure.locator("[data-load].moved").count(), 8);
  await sum.filter({ hasText: "$9,172.80" }).waitFor({ timeout: 5_000 });
}

/** Asks until the answer is yes, for figures that reply through a worker. */
async function expectSoon(ask: () => Promise<boolean>, message: string, found?: () => Promise<string>, tries = 100) {
  for (let i = 0; i < tries; i++) {
    if (await ask()) return;
    await new Promise((r) => setTimeout(r, 100));
  }
  assert.fail(found ? `${message}. It says: ${await found()}` : message);
}

/** Every lab must reach the engine and answer to its controls. */
async function labs(page: Page) {
  const text = (id: string, part = "[data-said]") => page.locator(`#${id} ${part}`).innerText();
  const changes = async (id: string, act: () => Promise<unknown>, part = "[data-said]") => {
    const before = await text(id, part);
    await act();
    await expectSoon(async () => (await text(id, part)) !== before, `${id} did not answer`);
  };
  // These calculations begin when the reader reaches each chart. Scrolling
  // once through the figures can skip a frame on a fast initial load.
  await mounted(page, "fig-race");
  await page.locator("#fig-race[data-raced]").waitFor({ timeout: 60_000 });
  assert.match(await text("fig-race", "[data-count]"), /7,680 acre-years/);
  await changes("fig-race", () => slide(page, "fig-race", "saw", 48));
  await page.locator("#fig-race [data-grid]").press("ArrowLeft");
  assert.match(await text("fig-race", "[data-tip]"), /an acre/);
  await mounted(page, "fig-proof");
  await page.locator("#fig-proof[data-grown]").waitFor();
  assert.match(await text("fig-proof", "[data-took]"), /45 comparisons on 25 plots/);
  const pairs = page.locator("#fig-proof [data-host]");
  const activePair = pairs.locator(".plot.on");
  await pairs.press("Escape");
  await changes("fig-proof", () => pairs.press("ArrowLeft"));
  assert.equal(await activePair.getAttribute("data-i"), "44");
  await changes("fig-proof", () => pairs.press("ArrowRight"));
  assert.equal(await activePair.getAttribute("data-i"), "0");
  await pairs.press("Escape");
  assert.equal(await activePair.count(), 0);
  await changes("fig-proof", () => pairs.press("ArrowRight"));
  assert.equal(await activePair.getAttribute("data-i"), "0");
  const bills = page.locator("#fig-stem .cut-prices");
  await bills.locator("summary").click();
  await changes("fig-stem", () => slide(page, "fig-stem", "flaw", 40), "[data-host]");
  assert(await bills.locator("table").first().isVisible());
  assert.deepEqual(await bills.locator("tfoot td").allInnerTexts(), await page.locator("#fig-stem .buckmap .price").allTextContents());
  await bills.locator("summary").click();
  assert.match(await text("fig-stem", "[data-ways]"), /ways to cut this stem/);
  await page.locator("#fig-roads[data-miles]").waitFor();
  await changes("fig-roads", () => page.locator("#fig-roads [data-shut]").first().click(), "[data-mills]");
  await changes("fig-roads", () => page.locator("#fig-roads [data-open]").click(), "[data-mills]");
  // Junction 2387, in the south-east, 34.5 miles by road from the farthest mill: the engine shipped until 2026-12-29
  // refused it, and the page then kept the routes it had.
  const near = await page.locator("#fig-roads").getAttribute("data-miles");
  const far = await page.evaluate(async () => {
    const c = (await (await fetch("/data/sabine-roads.json")).json()) as { size: [number, number]; nodes: number[] };
    const b = document.querySelector("#fig-roads canvas")!.getBoundingClientRect();
    const scale = Math.min((b.width - 28) / c.size[0], (b.height - 28) / c.size[1]);
    return { x: (b.width - c.size[0] * scale) / 2 + c.nodes[2 * 2387]! * scale, y: (b.height - c.size[1] * scale) / 2 + c.nodes[2 * 2387 + 1]! * scale };
  });
  await page.locator("#fig-roads canvas").click({ position: far });
  await expectSoon(async () => (await page.locator("#fig-roads").getAttribute("data-miles")) !== near, "A tap far out on the roads got no route");
  const hauls = (await page.locator("#fig-roads").getAttribute("data-miles"))!.split(" ").map(Number);
  assert(Math.max(...hauls) > 30, `The far tract's hauls: ${hauls.join(", ")} miles`);
  await slide(page, "fig-scale", "light", 0);
  await expectSoon(async () => /honest scale|false alarm/i.test(await text("fig-scale")), "The scale did not answer");
  await slide(page, "fig-scale", "light", 3);
  await expectSoon(async () => /Caught \d+\sloads/.test(await text("fig-scale")), "A scale 3% light was not caught", () => text("fig-scale"));
  for (const [i, code] of [[2, 105], [4, 140], [6, 139]] as const) {
    await page.locator(`#fig-attempts [data-try="${i}"]`).click();
    await page.locator("#fig-attempts .no b", { hasText: `FFOREST-REF-${code}` }).waitFor();
  }
  await mounted(page, "fig-same");
  await page.locator('#fig-same[data-same="true"]').waitFor({ timeout: 20_000 });
  await changes("fig-same", () => slide(page, "fig-same", "rate", 7), "[data-land]");
}

/** The numbers must follow the clock, management choice and reader even on the still picture. */
async function stand(page: Page) {
  const basal = async () => Number((await page.locator("#fig-hero .tally b").innerText()).replace(/\D/g, ""));
  const settle = (then: (v: number) => boolean) =>
    expectSoon(async () => then(await basal()), "The stand did not follow its controls");
  await slide(page, "fig-hero", "clock", 2050.9);
  assert.match(await page.locator("#fig-hero [data-range=clock] output").innerText(), /2050, final harvest/);
  assert.equal(await basal(), 0);
  await slide(page, "fig-hero", "clock", 2030.5);
  const thinned = await basal();
  // Leaving more trees sends the acre back through the engine.
  await slide(page, "fig-hero", "leave", 120);
  await settle((v) => v > thinned + 20);
  const light = await basal();
  await page.locator("#fig-hero [data-seg=thin] button", { hasText: "Leave it alone" }).click();
  await settle((v) => v > light);
  await page.locator("#fig-hero [data-seg=role] button", { hasText: "Forester" }).click();
  assert.match(await page.locator("#fig-hero [data-read]").innerText(), /Basal area/);
  assert.match(await page.locator("#fig-hero [data-speed]").innerText(), /[\d,]+ tree-years grown in/);
}

/** A hill slows a loaded truck, and an empty one weighs only what the tractor and trailer weigh. */
async function haulage(page: Page) {
  await page.locator("#fig-truck").scrollIntoViewIfNeeded();
  await page.locator("#fig-truck[data-live]").waitFor({ timeout: 20_000 });
  const reads = async () =>
    (await page.locator("#fig-truck [data-reads] dd").allInnerTexts()).map((t) => Number(t.replace(/[^\d.]/g, "")));
  // A close view runs through half a minute of driving at once when something changes.
  await page.locator("#fig-truck [data-seg=look] button", { hasText: "Gearbox" }).click();
  await slide(page, "fig-truck", "grade", 6);
  await expectSoon(async () => (await reads())[1]! < 50, "The hill did not slow the truck");
  await slide(page, "fig-truck", "grade", 0);
  await slide(page, "fig-truck", "tons", 0);
  await expectSoon(async () => (await reads()).at(-1)! < 31_000, "The truck kept the weight of its logs");
}

/** The loader takes logs off the pile and puts them on the truck, and a new order starts it over. */
async function landing(page: Page) {
  await page.locator("#fig-loader").scrollIntoViewIfNeeded();
  await page.locator("#fig-loader[data-live]").waitFor({ timeout: 30_000 });
  const reads = async () =>
    (await page.locator("#fig-loader [data-reads] dd").allInnerTexts()).map((t) => Number(t.replace(/[^\d.]/g, "")));
  await page.locator("#fig-loader [data-toggle=fast]").click();
  await expectSoon(async () => (await reads())[0]! > 0.5, "The loader put nothing on the truck", undefined, 600);
  await slide(page, "fig-loader", "inches", 20);
  await expectSoon(async () => (await reads())[0] === 0, "Thicker logs did not start a new load");
}

/** The biophysical forest switches regions, uses milestone jump chips, selects a tree, toggles light vectors and moves the camera. */
async function biophysical(page: Page) {
  const fig = page.locator("#fig-biophysical");
  await fig.scrollIntoViewIfNeeded();
  await page.locator("#fig-biophysical[data-live]").waitFor({ timeout: 25_000 });
  const digestBefore = await fig.locator("[data-bio-digest]").innerText();
  await fig.locator('[data-bio-scenario="inland-west-wildfire"]').click();
  assert.match(await fig.locator("[data-bio-title]").innerText(), /Inland West/);
  assert.notEqual(await fig.locator("[data-bio-digest]").innerText(), digestBefore);
  await fig.locator('[data-bio-jump="2031"]').click();
  assert.match(await fig.locator("[data-bio-status]").innerText(), /Wildfire/);
  await fig.locator('[data-bio-jump="2032"]').click();
  assert.match(await fig.locator("[data-bio-said]").innerText(), /snags|saplings/i);
  await fig.locator("canvas").press("]");
  assert.match(await fig.locator("[data-bio-inspect]").innerText(), /#\d+/);
  const vecBtn = fig.locator("[data-bio-vectors]");
  await vecBtn.click();
  assert.equal(await vecBtn.getAttribute("aria-pressed"), "true");
  await fig.locator('[data-seg="bioview"] button', { hasText: "Side view" }).click();
  await fig.locator('[data-seg="bioview"] button', { hasText: "Forest floor" }).click();
}

async function figures() {
  const page = await watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));
  await page.goto("/");
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  await stand(page);
  assert.equal(await page.locator(".bentogrid li").count(), 8);

  /* Every figure mounts when it comes on screen. */
  const ids = await page.locator("figure[data-fig]").evaluateAll((all) => all.map((e) => e.id));
  const required = [
    "race", "proof", "rotation", "biophysical", "hold", "bids", "cruise", "stem", "rules", "roads",
    "haul", "loader", "truck", "audit", "scale", "lidar", "map", "attempts", "gym", "chain", "same",
  ];
  assert.deepEqual([...ids].sort(), required.map((id) => `fig-${id}`).sort());
  for (const id of ids) await mounted(page, id);
  assert.equal(new URL(page.url()).pathname, "/");
  await biophysical(page);
  await landing(page);
  await haulage(page);

  /* The first visit, the thinning and the harvest, grown again by the engine in the page. */
  const paired = page.locator("#fig-rotation");
  await slide(page, "fig-rotation", "year", 2041);
  assert.equal(await paired.locator(".stump").count(), 2);
  assert.equal(await paired.locator(".crown").count(), 0);
  assert.match(await paired.locator("[data-said]").innerText(), /Harvest at 31/);
  await paired.locator("[data-year='2026']").click();
  assert.match(await paired.locator("[data-said]").innerText(), /smallest first/);
  assert.equal(await paired.locator(".plot.thinned .stump").count(), 1);
  assert.equal(await paired.locator(".plot.left .stump").count(), 0);
  await paired.locator("[data-year='2020']").click();
  assert.match(await paired.locator("[data-said]").innerText(), /first visit/);
  assert.equal(await paired.locator(".plot-name span", { hasText: "54 t standing" }).count(), 2);

  /* The answers the README prints, and what changes them. */
  const said = (id: string) => page.locator(`#${id} .answer`).innerText();
  assert.match(await said("fig-bids"), /Take Ridge.*\$116,979\.50/s);
  await slide(page, "fig-bids", "cash", 125_000);
  assert.match(await said("fig-bids"), /Take Oak.*\$103,500\.00/s);
  assert.match(await said("fig-cruise"), /\$5,356\.50/);
  await slide(page, "fig-cruise", "fee", 8_000);
  assert.doesNotMatch(await said("fig-cruise"), /\$5,356\.50/);
  await labs(page);
  await mounted(page, "fig-haul");
  await page.locator("#fig-haul[data-live]").waitFor({ timeout: 20_000 });
  await dispatch(page);
  assert.match(await said("fig-audit"), /gross shortage of \$1,180\.00/);
  await page.locator("#fig-audit [data-seg=statement] button", { hasText: "Corrected" }).click();
  assert.match(await said("fig-audit"), /Every ticket is credited/);
  assert.match(await said("fig-hold"), /Cut and replant/);
  await slide(page, "fig-hold", "price", 230);
  assert.match(await said("fig-hold"), /Hold/);
  assert.match(await page.locator("#lidar .sec-head").innerText(), /16,781.*22,156.*Canopy height, averaged over the cells/s);
  assert.match(await said("fig-map"), /1,277 of 2,748/);
  await page.locator("#fig-map [data-seg=measure] button", { hasText: "Removals" }).click();
  await page.locator("#fig-map .answer", { hasText: /14 of 2,748 reporting areas.*annual removals/ }).waitFor();
  await page.locator("[data-county]").fill("ware, g");
  await page.locator("[data-county]").press("Enter");
  await page.locator(".mapcard", { hasText: /Ware, GA/i }).waitFor();
  assert.match(await said("fig-chain"), /The chain checks out/);
  await slide(page, "fig-chain", "price", 35);
  assert.match(await said("fig-chain"), /Caught at line 3/);
  await page.locator("#fig-chain [data-toggle=relink]").click();
  assert.match(await said("fig-chain"), /Caught by the receipt/);
  await page.locator("#fig-chain [data-undo]").click();
  assert.match(await said("fig-chain"), /The chain checks out/);
  await page.locator("[data-tab=audit]").click();
  assert(await page.locator("#run-audit").isVisible());
  assert(!(await page.locator("#run-compare").isVisible()));

  // Only the header and the palette are fixed to the window.
  const fixed = await page.evaluate(() => [...document.querySelectorAll("main *")].filter((e) => getComputedStyle(e).position === "fixed").map((e) => e.className));
  assert.deepEqual(fixed, []);
  const unnamed = await page.evaluate(() => [...document.querySelectorAll("input")].filter((e) => !e.getAttribute("aria-label") && !e.labels?.length).length);
  assert.equal(unnamed, 0, "Unnamed controls");

  /* The palette, from the keyboard. */
  await page.evaluate(() => (document.activeElement as HTMLElement).blur());
  await page.keyboard.press("/");
  const palette = page.locator("dialog.palette[open]");
  await palette.waitFor();
  await page.keyboard.type("growth");
  await palette.locator('[role="option"]').first().waitFor({ timeout: 20_000 });
  await page.keyboard.press("Escape");
  await palette.waitFor({ state: "hidden" });
  await page.close();
}

async function pages() {
  const page = await watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));
  /* Questions filter as you type. */
  await page.goto("/questions/");
  assert.equal(await page.locator(".card.ask").count(), 120);
  await page.locator("[data-filter] input").fill("loan");
  await page.waitForFunction(() => [...document.querySelectorAll<HTMLElement>(".card.ask")].filter((e) => e.offsetParent).length < 60);
  assert((await page.locator(".card.ask:visible").count()) > 0);

  /* The library and the search page. */
  await page.goto("/plan/");
  assert((await page.locator('a[href^="/plan/"]').count()) >= 57);
  await page.goto("/search/?q=stumpage");
  // Section titles that match come first; the excerpts with the word marked follow once the index has loaded.
  await page.locator("#results mark").first().waitFor({ timeout: 20_000 });
  await page.locator("#results a").first().click();
  await page.waitForURL((u) => /^\/plan\/.+/.test(u.pathname));
  // The questions page gives one hit per question that matched, and opens at the one picked, below the stuck filter.
  await page.goto("/search/?q=truck");
  const asked = page.locator('#results a.hit[href*="/questions/#q-"]');
  await asked.nth(1).waitFor({ timeout: 20_000 });
  assert((await asked.count()) <= 6, `${await asked.count()} questions for one search`);
  const [question] = await asked.first().locator("strong").allTextContents();
  await asked.first().click();
  await page.waitForURL((u) => u.pathname === "/questions/" && u.hash.startsWith("#q-"));
  await page.waitForFunction(() => document.querySelector(".filter.stuck"));
  const opened = await page.evaluate(() => {
    const target = document.querySelector(":target")!;
    const box = target.getBoundingClientRect();
    return { text: target.textContent, clear: box.top >= document.querySelector(".filter")!.getBoundingClientRect().bottom && box.bottom <= innerHeight };
  });
  assert.equal(opened.text, question);
  assert(opened.clear, `“${question}” opened under the filter or off screen`);
  await page.goto('/search/?q="jzqxvfjzqxvf"');
  await page.getByRole("status").filter({ hasText: /no (matching|sections)/i }).waitFor({ timeout: 20_000 });
  assert.equal((await page.goto("/no-such-page/"))!.status(), 404);

  /* Headings step down one level at a time. */
  for (const path of ["/", "/questions/", "/plan/14/", "/plan/appendix-i/"]) {
    await page.goto(path);
    const skip = await page.evaluate(() => {
      let last = 0;
      for (const h of document.querySelectorAll("main h1, main h2, main h3, main h4, main h5, main h6")) {
        const n = Number(h.tagName[1]);
        if (last && n > last + 1) return `h${last} to h${n}: ${h.textContent}`;
        last = n;
      }
      return "";
    });
    assert.equal(skip, "", `${path} skips a heading level, ${skip}`);
  }

  /* Share cards. */
  for (const path of ["/", "/questions/", "/plan/", "/search/", "/plan/introduction/", "/plan/14/", "/plan/appendix-e/"]) {
    await page.goto(path);
    const meta = await page.evaluate(() =>
      Object.fromEntries(
        [...document.querySelectorAll<HTMLMetaElement>('meta[property^="og:"],meta[name^="twitter:"]')].map((m) => [m.getAttribute("property") ?? m.name, m.content]),
      ),
    );
    for (const key of ["og:title", "og:description", "og:image:alt", "twitter:title", "twitter:image:alt"]) assert(meta[key], `${path} has no ${key}`);
    for (const [key, height] of [["og:image", 630], ["twitter:image", 600]] as const) {
      const at = new URL(meta[key]!);
      assert(at.searchParams.get("v"), `${path} ${key} has no content hash`);
      const image = await page.evaluate(async (src) => {
        const r = await fetch(src);
        const blob = await r.blob();
        const bitmap = await createImageBitmap(blob);
        return { type: r.headers.get("content-type"), bytes: blob.size, w: bitmap.width, h: bitmap.height };
      }, at.pathname + at.search);
      assert.equal(image.type, "image/jpeg");
      assert(image.bytes > 20_000, `${path} ${key} is ${image.bytes} bytes`);
      assert.deepEqual([image.w, image.h], [1200, height], `${path} ${key}`);
    }
  }
  await page.close();
}

async function narrowPlots(page: Page) {
  await mounted(page, "fig-proof");
  // The figure is taller than a short phone, and its chart waits until enough of it is on screen.
  await page.evaluate('document.querySelector("#fig-proof [data-host]").scrollIntoView({ block: "center", behavior: "instant" })');
  await page.locator("#fig-proof[data-grown]").waitFor();
  const labelsFit = await page.locator("#fig-proof").evaluate((figure) => {
    const gap = 2;
    const charts = [...figure.querySelectorAll(".proofmap, .missmap")];
    return charts.length === 2 && charts.every((chart) => {
      const box = chart.getBoundingClientRect();
      const labels = [...chart.querySelectorAll("text")].map((t) => t.getBoundingClientRect());
      return labels.length && labels.every((r, i) =>
        r.width > 0 && r.left >= box.left && r.right <= box.right && r.top >= box.top && r.bottom <= box.bottom &&
        labels.slice(i + 1).every((s) =>
          r.right + gap <= s.left || s.right + gap <= r.left || r.bottom + gap <= s.top || s.bottom + gap <= r.top,
        ),
      );
    });
  });
  assert(labelsFit, "Field chart labels must fit with at least 2px between them at 320px");
}

/** The page can fit even when the dispatch panel clips its final price column. */
async function narrowPrices(page: Page) {
  await mounted(page, "fig-haul");
  const figure = page.locator("#fig-haul");
  const trucks = await figure.locator("[data-load]").evaluateAll((els) => els.map((el) => el.getAttribute("data-load")!));
  assert.equal(trucks.length, 12);
  for (const id of [null, ...trucks]) {
    if (id) await figure.locator(`[data-load="${id}"]`).press("Enter");
    const fits = await figure.locator(".wb-worth").evaluate((frame) => {
      const table = frame.querySelector("table")!;
      const box = frame.getBoundingClientRect();
      const prices = table.getBoundingClientRect();
      return frame.scrollWidth <= frame.clientWidth && prices.left >= box.left && prices.right <= box.right &&
        [...table.querySelectorAll("th,td,caption")].every((cell) => cell.scrollWidth <= cell.clientWidth + 1);
    });
    assert(fits, `Clipped prices on a narrow phone for ${id ?? "initial dispatch"}`);
  }
}

/** Phones: no sideways scrolling anywhere, the menu opens, and the reader has its dock. */
async function phones() {
  // Firefox supports a narrow touch viewport but has no mobile device emulation.
  const phone = await watch(await browser.newPage({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: name !== "firefox", hasTouch: true }));
  for (const path of ["/", "/questions/", "/plan/", "/plan/14/", "/plan/17/", "/plan/20/", "/plan/appendix-i/", "/search/"]) {
    await phone.goto(path);
    await phone.evaluate(() => document.fonts.ready);
    if (path === "/")
      assert(
        await phone.locator(".tiles a").evaluateAll((els) => els.length === 18 && els.every((e) => e.scrollWidth <= Math.ceil(e.getBoundingClientRect().width))),
        "A headline number overflows",
      );
    const end = await phone.evaluate(() => document.documentElement.scrollHeight);
    for (let y = 0; y < Math.min(end, 30_000); y += 2500) {
      await phone.evaluate((to) => scrollTo({ top: to, behavior: "instant" }), y);
      await phone.waitForTimeout(40);
    }
    assert((await overflow(phone)) <= 0, `${path} scrolls sideways by ${await overflow(phone)} px`);
    await phone.setViewportSize({ width: 320, height: 740 });
    assert((await overflow(phone)) <= 0, `${path} scrolls sideways on a narrow phone`);
    if (path === "/") {
      await narrowPlots(phone);
      await narrowPrices(phone);
    }
    if (path.startsWith("/plan/") && path !== "/plan/") {
      const fits = await phone.locator(".reader-title h1").evaluate((h) =>
        h.scrollWidth <= h.clientWidth + 1 && h.getBoundingClientRect().right <= innerWidth,
      );
      assert(fits, `Clipped plan title on a narrow phone at ${path}`);
    }
    if (path === "/search/") {
      const fits = await phone.locator(".search-top").evaluate((top) => {
        const heading = top.querySelector("h1")!;
        const art = top.querySelector(".search-art svg")!.getBoundingClientRect();
        const text = heading.getBoundingClientRect();
        return heading.scrollWidth <= heading.clientWidth + 1 && art.left >= text.right + 8 && art.right <= innerWidth;
      });
      assert(fits, "Search heading overlaps the illustration on a narrow phone");
    }
    await phone.setViewportSize({ width: 390, height: 844 });
    assert.equal(await phone.locator(".dock").isVisible(), path.startsWith("/plan/") && path !== "/plan/");
    await phone.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
    await phone.locator(".menu summary").click();
    assert(await phone.locator(".menu nav").isVisible());
  }
  await phone.close();
}

/** Without JavaScript the words, the first answers and every refusal are still there. */
async function plain() {
  const context = await browser.newContext({ javaScriptEnabled: false, baseURL: base });
  const page = await context.newPage();
  await page.goto("/");
  assert.match(await page.locator("#fig-bids .answer").innerText(), /Take Ridge/);
  assert.equal(await page.locator("#fig-stem input:disabled").count(), 5);
  assert.equal(await page.locator("#fig-stem .tagged.wasm").count(), 0);
  await page.locator("#fig-stem .cut-prices summary").click();
  const totals = await page.locator("#fig-stem tfoot td").allInnerTexts();
  assert.deepEqual(totals, await page.locator("#fig-stem .buckmap .price").allTextContents());
  assert.equal(await overflow(page), 0);
  assert.equal(await page.locator("#fig-rotation .acre").count(), 2);
  assert.equal(await page.locator("#fig-rotation .timebar").isVisible(), false);
  await page.setViewportSize({ width: 320, height: 900 });
  const legible = await page.locator("#fig-rotation .host").evaluate((host) => {
    const box = host.getBoundingClientRect();
    const labels = [...host.querySelectorAll("text")].map((t) => t.getBoundingClientRect()).filter((t) => t.width);
    return labels.length >= 8 && labels.every((t) =>
      t.height >= 10 && t.left >= box.left && t.right <= box.right && t.top >= box.top && t.bottom <= box.bottom);
  });
  assert(legible, "The static chart needs legible dates and axis labels");
  const stem = page.locator("#fig-cut .stemmap:visible");
  await page.locator("#fig-cut input[value='3']").focus();
  for (const total of [23, 26, 29]) {
    if (total !== 23) await page.keyboard.press("ArrowLeft");
    assert((await stem.getAttribute("aria-label"))!.includes(`$${total} in all`));
  }
  await page.locator("#ask-106 summary").click();
  assert.equal(JSON.parse(await page.locator("#ask-106 pre").innerText()).code, "FFOREST-REF-106");
  const milestones = page.locator("#fig-milestones");
  assert.match((await milestones.locator(".chip").getAttribute("href"))!, /registries\/allowlist\.toml$/);
  const stages = milestones.locator(".roadmap a");
  assert.equal(await stages.count(), 5);
  for (let i = 0; i < 5; i++) {
    assert.equal(await stages.nth(i).getAttribute("href"), "/plan/40/#s-40." + (i + 2));
  }
  assert(await page.locator("#fig-haul [data-sketch] svg").isVisible());
  assert.equal(await page.locator("#fig-haul [data-load]").count(), 12);
  assert.equal(await page.locator("#fig-haul [data-sum]").innerText(), "$7,766.40");
  assert.equal(await page.locator(".trysteps pre code").last().innerText(), "python3 timber_sale --new my-sale");
  assert.equal(await page.locator(".trysteps span code").last().innerText(), "python3 timber_sale");
  const zip = await page.request.get((await page.locator(".trysteps a[download]").getAttribute("href"))!);
  assert(zip.ok() && (await zip.body()).subarray(0, 2).toString() === "PK", "The calculator did not download.");
  await page.goto("/questions/");
  assert.equal(await page.locator(".card.ask:visible").count(), 120);
  await context.close();
}

/** Opening #cut on a phone must keep it below the fixed header while the preceding chart loads. */
async function firstCutBookmark() {
  const page = await watch(await browser.newPage({ baseURL: base, viewport: { width: 320, height: 920 }, reducedMotion: "reduce" }));
  const held = Promise.withResolvers<void>();
  await page.route("**/assets/engine-*.wasm", async (route) => {
    await held.promise;
    await route.continue();
  });
  // The chart settles a little shorter than its reserved space, and the page lines the bookmark up again.
  const location = async () => {
    for (let tries = 0; ; tries++) {
      const cut = await page.locator("#cut").boundingBox();
      const header = await page.locator("header.top").boundingBox();
      if (cut && header && cut.y >= header.y + header.height - 1 && cut.y < 300) return;
      assert(tries < 20, `Cut starts at ${cut?.y} px`);
      await page.waitForTimeout(100);
    }
  };
  try {
    await page.goto("/#cut");
    await page.locator("#fig-stem input[aria-valuetext]").first().waitFor();
    await page.evaluate(async () => { await document.fonts.ready; });
    assert.equal(await page.locator("#fig-stem input:disabled").count(), 5);
    await location();
    // Any scroll, even by script, makes Safari let go of the bookmark.
    await page.evaluate("scrollBy(0, 1)");
    await page.waitForTimeout(150);
    await page.evaluate("scrollBy(0, -1)");
  } finally {
    held.resolve();
  }
  await page.locator("#fig-stem[data-ready] [data-took]", { hasText: "logs priced" }).waitFor();
  assert.equal(await page.locator("#fig-stem input:enabled").count(), 5);
  await location();
  await page.close();
}

/** A missing engine leaves the saved prices intact, with working first cuts below them. */
async function savedCuts() {
  const page = await watch(await browser.newPage({ baseURL: base, viewport: { width: 320, height: 920 }, reducedMotion: "reduce" }));
  let requests = 0;
  await page.route("**/assets/engine-*.wasm", async (route) => {
    requests++;
    await route.abort("internetdisconnected");
  });
  await page.goto("/#cut");
  const source = page.locator("#fig-stem");
  await source.locator("[data-took]", { hasText: "Reload for live pricing" }).waitFor();
  assert.equal(requests, 1);
  assert.equal(await source.locator("input:disabled").count(), 5);
  assert.equal(await source.locator(".tagged.wasm").count(), 0);
  assert.equal(await source.locator(".buckmap.saved .price").count(), 2);
  const cut = await page.locator("#cut").boundingBox();
  const header = await page.locator("header.top").boundingBox();
  assert(cut && header && cut.y >= header.y + header.height - 1 && cut.y < 300);
  await page.locator("#fig-cut input[value='1']").check();
  assert.match((await page.locator("#fig-cut .stemmap:visible").getAttribute("aria-label"))!, /\$29 in all/);
  await page.close();
}

/** Static hosts can send a generic content type. Keep the actual engine bytes. */
async function binaryType() {
  const page = await watch(await browser.newPage({ baseURL: base, reducedMotion: "reduce" }));
  let downloads = 0;
  await page.route("**/assets/engine-*.wasm", async (route) => {
    downloads++;
    // A CDN sends zstd to a browser that asks for it, and Playwright's own fetch in Firefox passes it on still packed, so
    // it asks for what it can unpack.
    const response = await route.fetch({ headers: { ...route.request().headers(), "accept-encoding": "gzip, br" } });
    await route.fulfill({ response, contentType: "application/octet-stream" });
  });
  await page.goto("/");
  await mounted(page, "fig-proof");
  await page.locator("#fig-proof[data-grown]").waitFor();
  assert.equal(downloads, 1, "A fallback must reuse the engine response");
  await page.close();
}

/** An engine that never arrives fails the hero with its note, and leaves no error the page did not catch. */
async function engineLost() {
  const page = await watch(await browser.newPage({ baseURL: base, reducedMotion: "reduce" }));
  await page.route("**/assets/engine-*.wasm", (route) => route.abort("failed"));
  await page.goto("/");
  await page.locator("#fig-hero[data-failed] .noscript").waitFor();
  // A promise turned away with nothing yet waiting on it is reported a moment later.
  await page.waitForTimeout(500);
  await page.close();
}

/** A graphics context the browser takes away and gives back, as a phone may for a tab left in the background, starts
 *  the scene again: the canvas stands aside while it is gone, and after, the stand follows its controls once more. */
async function contextBack() {
  const page = await watch(await browser.newPage({ baseURL: base, reducedMotion: "reduce", viewport: { width: 1280, height: 800 } }));
  await page.goto("/");
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  await page.evaluate(() => {
    const gl = document.querySelector<HTMLCanvasElement>("#fig-hero canvas")!.getContext("webgl2")!;
    const ext = gl.getExtension("WEBGL_lose_context")!;
    Object.assign(window, { giveBack: () => ext.restoreContext() });
    ext.loseContext();
  });
  await page.locator("#fig-hero:not([data-live])").waitFor();
  assert(await page.locator("#fig-hero canvas").isHidden(), "A lost canvas stayed in view");
  await page.evaluate(() => (window as unknown as { giveBack: () => void }).giveBack());
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  await stand(page);
  await page.close();
}

/** A failed scene download must leave a working map and keyboard controls. */
async function flatDispatch() {
  const page = await watch(await browser.newPage({ baseURL: base, viewport: { width: 393, height: 800 }, reducedMotion: "reduce" }));
  await page.route("**/assets/basket-*.js", (route) => route.abort("failed"));
  await page.goto("/");
  await mounted(page, "fig-haul");
  await page.locator("#fig-haul[data-flat] [data-sketch] svg").waitFor({ timeout: 10_000 });
  await dispatch(page);
  await page.evaluate(() => document.fonts.ready);
  for (const width of [320, 393, 780, 900, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    const visible = await page.locator("#fig-haul").evaluate((root) => {
      const frame = root.querySelector(".wb-view")!.getBoundingClientRect();
      const panels = [...root.querySelectorAll(".hud-card")].map((el) => el.getBoundingClientRect());
      return [...root.querySelectorAll("[data-sketch] text, [data-sketch] .pad")].filter((el) => {
        const b = el.getBoundingClientRect();
        return b.left >= frame.left && b.right <= frame.right && b.top >= frame.top && b.bottom <= frame.bottom &&
          !panels.some((p) => b.left < p.right && b.right > p.left && b.top < p.bottom && b.bottom > p.top);
      }).length;
    });
    assert.equal(visible, 6, `A mill or its name is obscured at ${width}px`);
    assert.equal(await overflow(page), 0);
  }
  await page.close();
}

/** Exercise the real browser with context creation disabled, including the smaller paired sample. */
async function noWebGL() {
  const software = await chromium.launch({ channel: "chrome", headless: true, args: ["--disable-webgl"] });
  try {
    const page = await watch(await software.newPage({ baseURL: base, reducedMotion: "reduce", viewport: { width: 1240, height: 860 } }));
    await page.goto("/");
    assert.equal(await page.evaluate(() => !!document.createElement("canvas").getContext("webgl2")), false);
    await page.locator("#fig-hero[data-flat][data-ready]").waitFor();
    await stand(page);
    await mounted(page, "fig-biophysical");
    await page.locator("#fig-biophysical[data-flat][data-ready]").waitFor();
    await mounted(page, "fig-haul");
    await page.locator("#fig-haul[data-flat] [data-sketch] svg").waitFor();
    await dispatch(page);

    const figure = page.locator("#fig-lidar[data-flat]");
    const canvas = figure.locator("canvas");
    const image = () => canvas.evaluate(async (el) => {
      // Input schedules a paint on the next animation frame.
      await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      const c = el as HTMLCanvasElement;
      const { data } = c.getContext("2d")!.getImageData(0, 0, c.width, c.height);
      let hits = 0;
      let green = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i + 3]) hits++;
        if (data[i + 1]! > data[i]!) green++;
      }
      return { hits, green };
    });
    for (const partial of [false, true]) {
      if (partial) {
        await page.route("**/data/sabine-rest.bin", (route) => route.abort("failed"));
        await page.reload();
      }
      await mounted(page, "fig-lidar");
      assert.equal((await figure.locator("figcaption").innerText()).includes("24,000"), partial);
      await slide(page, "fig-lidar", "wipe", 0);
      assert.equal(await figure.locator("output").innerText(), "All after");
      const after = await image();
      await slide(page, "fig-lidar", "wipe", 100);
      assert.equal(await figure.locator("output").innerText(), "All before");
      const before = await image();
      assert(after.hits > 1000 && before.hits > 1000 && before.green > after.green, "Expected a denser canopy in the first sample");
      await canvas.press("ArrowRight");
      assert.notDeepEqual(await image(), before, "Turning the survey left it unchanged");
    }
  } finally {
    await software.close();
  }
}

/** A flick down the page, as a finger scrolls (on the compositor, so in Chrome only), brings every block in whole: none
 *  crosses the screen blank or still rising (home.css `.reveal`, client/home.ts entrances). Every frame of the flick is
 *  looked at, since a block that rose as it passed is in place by the end. */
async function flick() {
  if (name !== "chrome") return;
  const context = await browser.newContext({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const page = await watch(await context.newPage());
  await page.goto("/");
  /** Blocks over the top four fifths of the screen that are not wholly shown, each by its place among the blocks. */
  const faint = () => {
    const out: string[] = [];
    document.querySelectorAll(".reveal").forEach((e, i) => {
      const r = e.getBoundingClientRect();
      if (r.height > 0 && r.bottom > 0 && r.top < innerHeight * 0.8 && Number(getComputedStyle(e).opacity) < 0.99) out.push(`block ${i} (${e.className})`);
    });
    return out;
  };
  // The first screen's blocks rise in as the page opens.
  await page.waitForFunction(`(${faint})().length === 0`, undefined, { timeout: 10_000 });
  await page.evaluate(`(() => {
    const found = (window.faintFound = new Set());
    const look = () => { for (const f of (${faint})()) found.add(f); requestAnimationFrame(look); };
    requestAnimationFrame(look);
  })()`);
  const cdp = await context.newCDPSession(page);
  await cdp.send("Input.synthesizeScrollGesture", {
    x: 195, y: 640, yDistance: -590, speed: 2000, gestureSourceType: "touch", preventFling: true, repeatCount: 9, repeatDelayMs: 0,
  });
  await page.waitForTimeout(150);
  assert((await page.evaluate(() => scrollY)) > 3000, "The flick did not scroll the page");
  const found = (await page.evaluate("[...window.faintFound]")) as string[];
  assert.deepEqual(found, [], "A flick brought blocks in blank or still rising");
  await context.close();
}

/** Visitors who ask for less motion get a still stand that the slider moves. */
async function calm() {
  const context = await browser.newContext({ reducedMotion: "reduce", baseURL: base, viewport: { width: 1280, height: 800 } });
  const page = await watch(await context.newPage());
  await page.goto("/");
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  const before = await page.locator("#fig-hero [data-range=clock] output").innerText();
  await page.waitForTimeout(1500);
  assert.equal(await page.locator("#fig-hero [data-range=clock] output").innerText(), before, "The years move under reduced motion");
  await context.close();
}

try {
  await Promise.all([figures(), pages(), phones(), plain(), calm(), flatDispatch()]);
  await firstCutBookmark();
  await savedCuts();
  await binaryType();
  await engineLost();
  await contextBack();
  await flick();
  await noWebGL();
  assert.deepEqual(errors, []);
  console.log(`${base} passed figures, search, share cards, phones, no-JavaScript and reduced-motion checks in ${name}, plus Chrome without WebGL. Beacons answered here: ${beacons}.`);
} finally {
  await browser.close();
}
