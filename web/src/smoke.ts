/**
 * Drives a running site in Chrome: every figure mounts, the controls change what they should, search and the palette
 * work, nothing overflows on a phone, and every share card is an image of the size it claims.
 *
 *   bun run smoke                                    # the local preview
 *   bun run smoke https://franken-forestry.com       # a deployment
 */
import assert from "node:assert/strict";
import { chromium, type Page } from "playwright-core";

const base = new URL(process.argv[2] ?? "http://localhost:8787").origin;
const browser = await chromium.launch({
  channel: "chrome",
  headless: true,
  args: ["--use-gl=angle", "--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"],
});
const errors: string[] = [];
const watch = (page: Page) => {
  page.on("pageerror", (e) => errors.push(`${page.url()}: ${e.message}`));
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
  assert.match((await truck.getAttribute("aria-label"))!, /waiting at Ridge, closed/);
  await best.click();
  await total(761351);
  await reset.click();
  await best.click();
  await total(917280);
  assert.equal(await figure.locator("[data-load].moved").count(), 8);
  await sum.filter({ hasText: "$9,172.80" }).waitFor({ timeout: 5_000 });
}

/** The numbers must follow the clock, management choice and reader even on the still picture. */
async function stand(page: Page) {
  const read = async (n: string) => Number((await page.locator(`#fig-hero [data-n=${n}]`).innerText()).replace(/\D/g, ""));
  await slide(page, "fig-hero", "clock", 2041.5);
  assert.match(await page.locator("#fig-hero output").innerText(), /2041, final cut/);
  assert.equal(await read("volume"), 0);
  await slide(page, "fig-hero", "clock", 2030.5);
  const thinned = await read("volume");
  await page.locator("#fig-hero [data-seg=thin] button", { hasText: "Leave it alone" }).click();
  assert((await read("volume")) > thinned, "Leaving the stand alone should leave more standing in 2030");
  await page.locator("#fig-hero [data-seg=role] button", { hasText: "Forester" }).click();
  assert.match(await page.locator("#fig-hero [data-read]").innerText(), /Basal area/);
}

async function figures() {
  const page = watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));
  await page.goto("/");
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  await stand(page);
  assert.equal(await page.locator(".steps .step").count(), 6);

  /* Every figure mounts when it comes on screen. */
  const ids = await page.locator("figure[data-fig]").evaluateAll((all) => all.map((e) => e.id));
  assert.equal(ids.length, 12);
  for (const id of ids) await mounted(page, id);
  assert.equal(new URL(page.url()).pathname, "/");

  /* The answers the README prints, and what changes them. */
  const said = (id: string) => page.locator(`#${id} .answer`).innerText();
  assert.match(await said("fig-bids"), /Take Ridge.*\$116,979\.50/s);
  await slide(page, "fig-bids", "cash", 125_000);
  assert.match(await said("fig-bids"), /Take Oak.*\$103,500\.00/s);
  assert.match(await said("fig-cruise"), /\$5,356\.50/);
  await slide(page, "fig-cruise", "fee", 8_000);
  assert.doesNotMatch(await said("fig-cruise"), /\$5,356\.50/);
  assert.match(await page.locator("#fig-cut [data-said]").innerText(), /\$6 a stem/);
  await page.locator("#fig-cut [data-seg=first] button", { hasText: "One quarter up" }).click();
  assert.match(await page.locator("#fig-cut [data-said]").innerText(), /Best of every way to cut it/);
  await mounted(page, "fig-haul");
  await page.locator("#fig-haul[data-live]").waitFor({ timeout: 20_000 });
  await dispatch(page);
  assert.match(await said("fig-audit"), /gross shortage of \$1,180\.00/);
  await page.locator("#fig-audit [data-seg=statement] button", { hasText: "Corrected" }).click();
  assert.match(await said("fig-audit"), /Every ticket is credited/);
  assert.match(await said("fig-hold"), /Cut and replant/);
  await slide(page, "fig-hold", "price", 230);
  assert.match(await said("fig-hold"), /Hold/);
  assert.match(await page.locator("#lidar .sec-head").innerText(), /16,781.*22,156.*Mean cell P95/s);
  assert.match(await said("fig-map"), /1,277 of 2,748/);
  await page.locator("#fig-map [data-seg=measure] button", { hasText: "Removals" }).click();
  await page.locator("#fig-map .answer", { hasText: /14 of 2,748 reporting areas.*annual removals/ }).waitFor();
  await page.locator("[data-county]").fill("ware, g");
  await page.locator("[data-county]").press("Enter");
  await page.locator(".mapcard", { hasText: /Ware, GA/i }).waitFor();
  await page.locator("[data-ask='223']").click();
  assert(await page.locator("#ask-223").isVisible());
  assert(!(await page.locator("#ask-106").isVisible()));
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
  const page = watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));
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

/** Phones: no sideways scrolling anywhere, the menu opens, and the reader has its dock. */
async function phones() {
  const phone = watch(await browser.newPage({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }));
  for (const path of ["/", "/questions/", "/plan/", "/plan/14/", "/plan/appendix-i/", "/search/"]) {
    await phone.goto(path);
    await phone.evaluate(() => document.fonts.ready);
    if (path === "/")
      assert(
        await phone.locator(".step-pay b, .tiles a").evaluateAll((els) => els.length === 24 && els.every((e) => e.scrollWidth <= Math.ceil(e.getBoundingClientRect().width))),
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
  assert(await page.locator("#fig-haul [data-sketch] svg").isVisible());
  assert.equal(await page.locator("#fig-haul [data-load]").count(), 12);
  assert.equal(await page.locator("#fig-haul [data-sum]").innerText(), "$7,766.40");
  assert(await page.locator("#ask-325").isVisible());
  await page.goto("/questions/");
  assert.equal(await page.locator(".card.ask:visible").count(), 120);
  await context.close();
}

/** A failed scene download must leave a working map and keyboard controls. */
async function flatDispatch() {
  const page = watch(await browser.newPage({ baseURL: base, viewport: { width: 393, height: 800 }, reducedMotion: "reduce" }));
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
    const page = watch(await software.newPage({ baseURL: base, reducedMotion: "reduce", viewport: { width: 1240, height: 860 } }));
    await page.goto("/");
    assert.equal(await page.evaluate(() => !!document.createElement("canvas").getContext("webgl2")), false);
    await page.locator("#fig-hero[data-flat][data-ready]").waitFor();
    await stand(page);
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

/** Visitors who ask for less motion get a still stand that the slider moves. */
async function calm() {
  const context = await browser.newContext({ reducedMotion: "reduce", baseURL: base, viewport: { width: 1280, height: 800 } });
  const page = watch(await context.newPage());
  await page.goto("/");
  await page.locator("#fig-hero[data-live]").waitFor({ timeout: 20_000 });
  const before = await page.locator("#fig-hero output").innerText();
  await page.waitForTimeout(1500);
  assert.equal(await page.locator("#fig-hero output").innerText(), before, "The years move under reduced motion");
  await context.close();
}

try {
  await Promise.all([figures(), pages(), phones(), plain(), calm(), flatDispatch()]);
  await noWebGL();
  assert.deepEqual(errors, []);
  console.log(`${base}: figures, search, share cards, phones, no-WebGL, no-JavaScript and reduced-motion checks passed.`);
} finally {
  await browser.close();
}
