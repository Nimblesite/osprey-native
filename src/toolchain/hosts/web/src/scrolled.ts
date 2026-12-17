// Where a page drawn on FerroUI's canvas is scrolled ([SHADCN-GALLERY-PAGE]): the `browser` namespace's `scrolled` answers once
// the page has moved far enough from where the application last knew it, so a long page sends only what is near the screen.

import type { Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

const ROOT = "osprey-root";
const BAR = '[role="scrollbar"][data-ferroui-name="PART_VerticalScrollBar"]';

/** How far down the page is, in points: 0 until FerroUI shows a bar to scroll it by. */
function top(root: HTMLElement): number {
  const said = Number(root.querySelector(BAR)?.getAttribute("aria-valuenow") ?? 0);
  return Number.isFinite(said) ? said : 0;
}

/** Answer when the page is `by` points or more from `known`, or at once when `known` is empty. */
export function scrolled(known: string, by: string, signal: AbortSignal): Promise<Completion> {
  if (signal.aborted) return Promise.reject(signal.reason);
  const root = document.getElementById(ROOT);
  if (root === null) return Promise.reject(new Error(`The page has no #${ROOT}`));
  const [from, step] = [Number(known), Number(by)];
  if (known !== "" && !(Number.isFinite(from) && step > 0)) return Promise.reject(new Error("scrolled needs a place and a distance"));
  const here = (): Completion => ({ detail: JSON.stringify({ top: top(root), tall: window.innerHeight }) });
  const moved = (): boolean => known === "" || Math.abs(top(root) - from) >= step;
  if (moved()) return Promise.resolve(here());
  return new Promise((resolve, reject) => {
    const done = new AbortController();
    const watch = new MutationObserver(() => {
      if (!moved()) return;
      watch.disconnect();
      done.abort();
      resolve(here());
    });
    watch.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["aria-valuenow"] });
    signal.addEventListener("abort", () => { watch.disconnect(); reject(signal.reason); }, { once: true, signal: done.signal });
  });
}
