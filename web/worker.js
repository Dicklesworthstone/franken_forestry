export default {
  fetch(request, env) {
    const url = new URL(request.url);
    const www = url.hostname === "www.franken-forestry.com";
    // Only the real domain: a local preview runs over plain http.
    if (www || (url.hostname === "franken-forestry.com" && url.protocol === "http:")) {
      url.hostname = "franken-forestry.com";
      url.protocol = "https:";
      return Response.redirect(url.href, 308);
    }
    return env.ASSETS.fetch(request);
  },
};
