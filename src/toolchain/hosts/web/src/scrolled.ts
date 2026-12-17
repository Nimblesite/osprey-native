// The position and height of the window over FerroUI's canvas ([SHADCN-GALLERY-PAGE]), so a long page only sends what is near it.

import type { Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

const ROOT = "osprey-root";
const BAR = '[role="scrollbar"][data-ferroui-name="PART_VerticalScrollBar"]';

/** How far down the page is, in points: 0 until FerroUI shows a bar to scroll it by. */
function top(root: HTMLElement): number {
  const said = Number(root.querySelector(BAR)?.getAttribute("aria-valuenow") ?? 0);
  return Number.isFinite(said) ? said : 0;
}

/** Answer on a change of height, a movement of `by` points, or an initial request with no known position. */
export function scrolled(known: string, by: string, height: string, signal: AbortSignal): Promise<Completion> {
  if (signal.aborted) return Promise.reject(signal.reason);
  const root = document.getElementById(ROOT);
  if (root === null) return Promise.reject(new Error(`The page has no #${ROOT}`));
  const [from, step, tall] = [Number(known), Number(by), Number(height)];
  if (known !== "" && (![from, step, tall].every(Number.isFinite) || step <= 0 || tall <= 0)) {
    return Promise.reject(new Error("scrolled needs a place, a distance and a viewport height"));
  }
  const here = (): Completion => ({ detail: JSON.stringify({ top: top(root), tall: window.innerHeight }) });
  const changed = (): boolean => known === "" || window.innerHeight !== tall || Math.abs(top(root) - from) >= step;
  if (changed()) return Promise.resolve(here());
  return new Promise((resolve, reject) => {
    const done = new AbortController();
    const check = (): void => {
      if (!changed()) return;
      stop();
      resolve(here());
    };
    const watch = new MutationObserver(check);
    const stop = (): void => { watch.disconnect(); done.abort(); };
    watch.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["aria-valuenow"] });
    window.addEventListener("resize", check, { signal: done.signal });
    signal.addEventListener("abort", () => { stop(); reject(signal.reason); }, { once: true, signal: done.signal });
  });
}
