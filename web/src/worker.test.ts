import { expect, test } from "bun:test";

type Worker = { fetch(request: Request, env: { ASSETS: { fetch(r: Request): Promise<Response> } }): Promise<Response> };
const where: string = "../worker.js";
const { default: worker } = (await import(where)) as { default: Worker };

/** The assets binding, holding a page and its packed copy, as the build writes them. */
const assets = {
  asked: [] as string[],
  async fetch(request: Request) {
    const { pathname } = new URL(request.url);
    this.asked.push(pathname);
    // As the binding does, a folder is its index page.
    const files: Record<string, string> = { "/": "<p>page</p>", "/index.html": "<p>page</p>", "/index.html.br": "packed" };
    const body = files[pathname];
    return body === undefined ? new Response("missing", { status: 404 }) : new Response(body, { headers: { "cache-control": "public, max-age=0, must-revalidate", etag: '"e"' } });
  },
};
const ask = (accept: string) =>
  worker.fetch(new Request("https://franken-forestry.com/", { headers: { "accept-encoding": accept } }), { ASSETS: assets });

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
