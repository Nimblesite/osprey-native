// What the webview client calls `acquireVsCodeApi`, answered by the page itself: `ready` opens the
// application, `external` opens an https page in a new tab and every other message is a typed
// host event for the session. Imported before the client, so the client finds it at load.

import type { WorkspaceSession } from "../../../vscode-extension/client/src/osprey-ui/session";
import { pageSession } from "./session";

declare const OSPREY_APP_WASM: string;

function bytes(base64: string): Uint8Array<ArrayBuffer> {
  return Uint8Array.from(atob(base64), (char) => char.charCodeAt(0));
}

const session: Promise<WorkspaceSession> = WebAssembly.compile(bytes(OSPREY_APP_WASM)).then(pageSession);
const dark = matchMedia("(prefers-color-scheme: dark)");
let watching: AbortController | undefined;

function pageDark(): boolean {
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

function opened(live: WorkspaceSession): void {
  const argument = document.documentElement.dataset.ospreyArgument ?? location.origin;
  const initialDark = pageDark();
  void live.start({ now: Math.floor(Date.now() / 1000), offset: -new Date().getTimezoneOffset() * 60, platform: "web",
    home: "", dark: initialDark, arguments: [argument] });
  watchAppearance(live, initialDark);
}

function received(message: unknown): void {
  const raw = message as { type?: unknown; url?: unknown };
  if (raw.type === "external" && typeof raw.url === "string" && raw.url.startsWith("https://")) {
    window.open(raw.url, "_blank", "noopener");
    return;
  }
  void session.then((live) => (raw.type === "ready" ? opened(live) : live.message(message)));
}

(globalThis as { acquireVsCodeApi?: () => { postMessage(message: unknown): void } }).acquireVsCodeApi =
  () => ({ postMessage: received });

// WCAG 2.1.2: the client cancels Tab on a canvas, which traps the keyboard there (Nimblesite/osprey#624). Tab is the
// browser's: it moves on to the canvas's own controls and then to the rest of the page. Elsewhere the client keeps Tab, to hold focus in a dialog.
document.addEventListener("keydown", (event) => {
  if (event.key === "Tab" && event.target instanceof HTMLCanvasElement) event.stopImmediatePropagation();
}, true);
