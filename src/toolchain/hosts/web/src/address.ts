// The page's own address for an application with many pages ([UI-EFFECTS]): the `browser` namespace's `address` tells it,
// `visit` moves without a reload. `visited` answers when a visit or browser history changes the address.

import type { Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

const visits = new EventTarget();

/** The address within this site: its path, query and fragment. */
function here(): string {
  return location.pathname + location.search + location.hash;
}

/** Where the page is now. */
export function address(): Completion {
  return { detail: JSON.stringify({ address: here() }) };
}

/** Move to `target`, which must be on this site, as one new step of the browser's history. */
export function visit(target: string): Completion {
  if (target === "") throw new Error("visit has no address");
  const url = new URL(target, location.href);
  if (url.origin !== location.origin) throw new Error("visit stays on this site; open-url opens another");
  if (url.href !== location.href) {
    history.pushState(null, "", url.href);
    visits.dispatchEvent(new Event("visit"));
  }
  return address();
}

function titled(heading: string): void {
  const target = document.querySelector("[data-osprey-page-heading]");
  if (target !== null) target.textContent = heading;
  const site = document.querySelector<HTMLMetaElement>('meta[property="og:site_name"]')?.content;
  document.title = site ? `${heading} | ${site}` : heading;
}

/** Show the current page's heading, then answer when the address changes. */
export function visited(known: string, signal: AbortSignal, heading = ""): Promise<Completion> {
  if (signal.aborted) return Promise.reject(signal.reason);
  if (known !== "" && known !== here()) return Promise.resolve(address());
  if (known !== "" && heading !== "") titled(heading);
  return new Promise((resolve, reject) => {
    const done = new AbortController();
    const options = { signal: done.signal };
    const moved = (): void => {
      if (known === here()) return;
      done.abort();
      resolve(address());
    };
    addEventListener("popstate", moved, options);
    visits.addEventListener("visit", moved, options);
    signal.addEventListener("abort", () => { done.abort(); reject(signal.reason); }, options);
  });
}
