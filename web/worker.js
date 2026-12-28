/** What each file the build also writes packed with brotli is, by its name (build.ts, PACKED). The packed copy, NAME.br,
 *  is the same bytes, so it goes out with the type of NAME. */
const PACKED = {
  html: "text/html",
  js: "text/javascript",
  css: "text/css",
  wasm: "application/wasm",
  json: "application/json",
  svg: "image/svg+xml",
  txt: "text/plain",
  xml: "application/xml",
  md: "text/markdown",
};

/** Whether the browser takes brotli: it lists it, and not with a weight of 0. */
const takesBrotli = (accept) =>
  (accept ?? "").split(",").some((part) => {
    const [name, ...weights] = part.toLowerCase().split(";");
    return name.trim() === "br" && !weights.some((w) => /^\s*q\s*=\s*0(\.0*)?\s*$/.test(w));
  });

/** The file a request names, if the build packed it. A page is asked for by its folder; any other name for it is the
 *  assets binding's to redirect, so it gets none. */
const packedFile = (path) => {
  const file = path.endsWith("/") ? `${path}index.html` : path.endsWith(".html") ? "" : path;
  const type = PACKED[file.slice(file.lastIndexOf(".") + 1)];
  return file && type ? { file, type } : undefined;
};

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const www = url.hostname === "www.franken-forestry.com";
    // Only the real domain: a local preview runs over plain http.
    if (www || (url.hostname === "franken-forestry.com" && url.protocol === "http:")) {
      url.hostname = "franken-forestry.com";
      url.protocol = "https:";
      return Response.redirect(url.href, 308);
    }
    const packed = (request.method === "GET" || request.method === "HEAD") && !request.headers.has("range") && takesBrotli(request.headers.get("accept-encoding")) && packedFile(url.pathname);
    if (packed) {
      // The packed copy keeps its own validators, so a browser that has it is told it is still current.
      const headers = new Headers();
      for (const name of ["if-none-match", "if-modified-since"]) if (request.headers.has(name)) headers.set(name, request.headers.get(name));
      const copy = await env.ASSETS.fetch(new Request(new URL(`${packed.file}.br`, url), { method: request.method, headers }));
      if (copy.status === 200 || copy.status === 304) {
        const sent = new Headers(copy.headers);
        sent.set("content-type", packed.type);
        sent.set("content-encoding", "br");
        sent.append("vary", "Accept-Encoding");
        // As packed, untouched: the edge would otherwise unpack a page to add its analytics beacon (site.js adds that)
        // and pack it again, a fifth to a third larger.
        sent.set("cache-control", [copy.headers.get("cache-control"), "no-transform"].filter(Boolean).join(", "));
        return new Response(copy.body, { status: copy.status, headers: sent, encodeBody: "manual" });
      }
    }
    return env.ASSETS.fetch(request);
  },
};
