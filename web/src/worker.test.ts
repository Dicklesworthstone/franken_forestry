import { expect, test } from "bun:test";

type Worker = { fetch(request: Request, env: { ASSETS: { fetch(r: Request): Promise<Response> } }): Promise<Response> };
const where: string = "../worker.js";
const { default: worker } = (await import(where)) as { default: Worker };

/** The assets binding, holding a page, the not-found page and their packed copies, as the build writes them. */
const assets = {
  async fetch(request: Request) {
    const { pathname } = new URL(request.url);
    // As the binding does, a folder is its index page.
    const files: Record<string, string> = {
      "/": "<p>page</p>",
      "/index.html": "<p>page</p>",
      "/index.html.br": "packed",
      "/404.html": "<p>not here</p>",
      "/404.html.br": "packed not here",
    };
    const body = files[pathname];
    // And any other name gets the not-found page itself (not_found_handling "404-page").
    return body === undefined
      ? new Response(files["/404.html"], { status: 404 })
      : new Response(body, { headers: { "cache-control": "public, max-age=0, must-revalidate", etag: '"e"' } });
  },
};
const ask = (accept: string, path = "/") =>
  worker.fetch(new Request(`https://franken-forestry.com${path}`, { headers: { "accept-encoding": accept } }), { ASSETS: assets });

test("a browser that takes brotli gets the packed page, marked so the edge leaves it as it is", async () => {
  const sent = await ask("gzip, deflate, br, zstd");
  expect(await sent.text()).toBe("packed");
  expect(sent.headers.get("content-encoding")).toBe("br");
  expect(sent.headers.get("content-type")).toBe("text/html");
  expect(sent.headers.get("cache-control")).toBe("public, max-age=0, must-revalidate, no-transform");
  expect(sent.headers.get("vary")).toContain("Accept-Encoding");
});

test("one that does not, or refuses brotli, gets the page itself, unmarked", async () => {
  for (const accept of ["gzip", "br;q=0, gzip"]) {
    const sent = await ask(accept);
    expect(await sent.text()).toBe("<p>page</p>");
    expect(sent.headers.get("content-encoding")).toBeNull();
    expect(sent.headers.get("cache-control")).not.toContain("no-transform");
  }
});

test("what the browser said is taken from the edge, which tells the worker every browser takes brotli", async () => {
  const asked = (said: string | null) =>
    worker.fetch(
      Object.assign(new Request("https://franken-forestry.com/", { headers: { "accept-encoding": "br, gzip" } }), { cf: { clientAcceptEncoding: said } }),
      { ASSETS: assets },
    );
  const gzipOnly = await asked("gzip, deflate");
  expect(await gzipOnly.text()).toBe("<p>page</p>");
  expect(gzipOnly.headers.get("content-encoding")).toBeNull();
  expect(gzipOnly.headers.get("cache-control")).not.toContain("no-transform");
  // Left unset when the browser said just what the edge passes on.
  expect(await (await asked(null)).text()).toBe("packed");
});

test("a page that is not there is the packed not-found page, still a 404, marked the same way", async () => {
  const sent = await ask("gzip, deflate, br, zstd", "/no-such-page/");
  expect(sent.status).toBe(404);
  expect(await sent.text()).toBe("packed not here");
  expect(sent.headers.get("content-encoding")).toBe("br");
  expect(sent.headers.get("content-type")).toBe("text/html");
  expect(sent.headers.get("cache-control")).toContain("no-transform");
});

test("a missing script is not answered with a page labelled as packed", async () => {
  const sent = await ask("br", "/assets/gone.js");
  expect(sent.status).toBe(404);
  expect(await sent.text()).toBe("<p>not here</p>");
  expect(sent.headers.get("content-encoding")).toBeNull();
});
