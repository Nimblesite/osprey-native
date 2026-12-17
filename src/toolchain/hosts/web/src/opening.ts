// Opens the page's application and follows the page's appearance: one start for the markup client (bridge.ts) and FerroUI (ferroui.ts).

import type { WorkspaceSession } from "../../../vscode-extension/client/src/osprey-ui/session";

const dark = matchMedia("(prefers-color-scheme: dark)");
let watching: AbortController | undefined;

/** Whether the page shows its dark appearance: its own colour scheme, else the system's. */
export function pageDark(): boolean {
  const scheme = getComputedStyle(document.documentElement).colorScheme;
  return scheme === "dark" || (scheme !== "light" && dark.matches);
}

function watchAppearance(live: WorkspaceSession, initial: boolean): void {
  watching?.abort();
  watching = new AbortController();
  let current = initial;
  const changed = (): void => {
    const next = pageDark();
    if (current === next) return;
    current = next;
    live.appearance(next);
  };
  const observer = new MutationObserver(changed);
  observer.observe(document.documentElement, { attributes: true });
  watching.signal.addEventListener("abort", () => observer.disconnect(), { once: true });
  dark.addEventListener("change", changed, { signal: watching.signal });
}

/** Open the application for this page, then follow the page's appearance. */
export function opened(live: WorkspaceSession): void {
  const argument = document.documentElement.dataset.ospreyArgument ?? location.origin;
  const initialDark = pageDark();
  void live.start({ now: Math.floor(Date.now() / 1000), offset: -new Date().getTimezoneOffset() * 60, platform: "web",
    home: "", dark: initialDark, arguments: [argument] });
  watchAppearance(live, initialDark);
}
