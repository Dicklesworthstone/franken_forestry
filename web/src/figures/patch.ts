import { keep } from "../html";

/**
 * Draws `html` into `el` by changing only what differs, so that focus stays put and CSS transitions run between two
 * states of the same figure.
 */
export function patch(el: Element, html: string) {
  const next = document.createElement("template");
  next.innerHTML = keep(html);
  sync(el, next.content);
}

function sync(now: Element, next: Element | DocumentFragment) {
  const old = [...now.childNodes];
  const wanted = [...next.childNodes];
  wanted.forEach((n, i) => {
    const o = old[i];
    if (!o) now.append(n);
    else if (o.nodeName !== n.nodeName) o.replaceWith(n);
    else if (o instanceof Element && n instanceof Element) {
      for (const a of [...o.attributes]) if (!n.hasAttribute(a.name)) o.removeAttribute(a.name);
      for (const a of n.attributes) if (o.getAttribute(a.name) !== a.value) o.setAttribute(a.name, a.value);
      sync(o, n);
    } else if (o.nodeValue !== n.nodeValue) o.nodeValue = n.nodeValue;
  });
  for (const o of old.slice(wanted.length)) o.remove();
}
