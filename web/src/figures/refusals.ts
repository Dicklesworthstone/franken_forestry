/** Requests an agent might make, and the registry's answer to each. The build writes every panel into the page. */
import { $$ } from "./lib";

export default function (root: HTMLElement) {
  const buttons = $$<HTMLButtonElement>(root, "[data-ask]");
  const panels = $$(root, ".ask-panel");
  for (const b of buttons)
    b.addEventListener("click", () => {
      for (const x of buttons) x.setAttribute("aria-pressed", String(x === b));
      for (const p of panels) p.classList.toggle("on", p.id === `ask-${b.dataset.ask}`);
    });
}
