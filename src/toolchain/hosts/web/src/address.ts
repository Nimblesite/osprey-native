// The page's own address for an application with many pages ([UI-EFFECTS]): the `browser` namespace's `address` tells it,
// `visit` moves to another address of this site without loading it, and `visited` answers once back or forward has moved it.

import type { Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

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
  if (url.href !== location.href) history.pushState(null, "", url.href);
  return address();
}

/** Answer when the page is no longer at `known`: at once if it already moved, else after back or forward. */
export function visited(known: string, signal: AbortSignal): Promise<Completion> {
  if (known !== "" && known !== here()) return Promise.resolve(address());
  return new Promise((resolve, reject) => {
    const done = new AbortController();
    addEventListener("popstate", () => { done.abort(); resolve(address()); }, { signal: done.signal });
    signal.addEventListener("abort", () => { done.abort(); reject(signal.reason); }, { signal: done.signal });
  });
}
