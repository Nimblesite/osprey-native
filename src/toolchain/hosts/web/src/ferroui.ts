// The page's FerroUI renderer ([SHADCN-GALLERY-FERROUI]): the application's module and FerroUI's run side by side.
// Each frame the application draws is copied to FerroUI, which paints it on its WebGL canvas; what the person does
// there comes back as the application's typed events. Nothing here draws.

import { opened, pageDark } from "./opening";
import { browserSession } from "./session";
import type { HostMessage } from "../../../vscode-extension/client/src/osprey-ui/webview/events";
import type { WorkspaceSession } from "../../../vscode-extension/client/src/osprey-ui/session";

/** The module ferroui/browser/page builds. */
interface FerroHost {
  open(element: string, send: Send): void;
  draw(shapes: Uint8Array, views: Uint8Array, text: Uint8Array, dark: boolean): void;
  enter(back?: () => void): void;
  problems(): string[];
}

/** How FerroUI's build packed its module, as its loader reads it from a page; build.mjs writes it here. */
declare const FERROUI_ENCODING: Readonly<Record<string, unknown>>;

type Send = (kind: number, ordinal: number, words: string, detail: string, x: number, y: number, down: boolean, shift: boolean) => void;

/** FerroUI's own page scripts, which its build writes beside its module. */
interface FerroLoader {
  loadModule(options: { script: string; element: HTMLElement }): Promise<{ createRuntime(): Promise<FerroHost> } | null>;
}
interface FerroScripts {
  readonly FerroExports: { attach(runtime: FerroHost): void };
}

const ROOT = "osprey-root";
const site = new URL(".", import.meta.url);

/** Tell FerroUI's loader, which reads it from the page, how its module is packed. */
function packed(): void {
  const marker = document.createElement("meta");
  marker.name = "ferroui-wasm-encoding";
  marker.content = JSON.stringify(FERROUI_ENCODING);
  document.head.append(marker);
}

async function ferroHost(element: HTMLElement, base: URL): Promise<FerroHost> {
  packed();
  const loader = await import(new URL("ferroui-loader.js", base).href) as FerroLoader;
  const scripts = await import(new URL("ferroui.js", base).href) as FerroScripts;
  const loaded = await loader.loadModule({ script: new URL("ferroui-osprey-page.js", base).href, element });
  if (loaded === null) throw new Error("The page must reload before FerroUI can start");
  const host = await loaded.createRuntime();
  scripts.FerroExports.attach(host);
  return host;
}

function failed(message: string): void {
  console.error("Osprey Native on FerroUI:", message);
  const shown = document.getElementById("osprey-diagnostics");
  if (shown === null) return;
  shown.hidden = false;
  shown.textContent = message;
}

function drawn(host: FerroHost, scenes: ArrayBuffer, message: HostMessage): void {
  if (message.type === "fatal") failed(message.message);
  if (message.type !== "render" && message.type !== "frame") return;
  host.draw(new Uint8Array(scenes), new Uint8Array(message.views), new Uint8Array(message.text), pageDark());
  for (const problem of [...message.diagnostics, ...host.problems()]) failed(problem);
}

/**
 * Build FerroUI's accessible elements from the first frame ([UI-MACHINE-A11Y], WCAG 4.1.2): a person, a voice or an
 * agent reads the page without first finding FerroUI's own button, and the page's focus stays where it was.
 */
function readable(element: HTMLElement): void {
  const enable = element.querySelector<HTMLElement>(".ferroui-enable-accessibility");
  if (enable === null) throw new Error("FerroUI offers no accessible elements on this page");
  const before = document.activeElement;
  if (!element.hasAttribute("aria-label")) element.setAttribute("aria-label", document.title);
  enable.click();
  element.blur();
  if (before instanceof HTMLElement && before !== document.body) before.focus({ preventScroll: true });
}

function shiftTab(element: HTMLElement): void {
  for (const type of ["keydown", "keyup"]) {
    element.dispatchEvent(new KeyboardEvent(type, { key: "Tab", code: "Tab", shiftKey: true, bubbles: true, cancelable: true }));
  }
}

/** Tab enters the view at its first control and Shift+Tab at its last (WCAG 2.4.3); a window coming back keeps the place. */
function entered(element: HTMLElement, host: FerroHost): void {
  let outside = true;
  element.addEventListener("focusout", () => { outside = !element.contains(document.activeElement); });
  element.addEventListener("focusin", (event) => {
    const arrived = outside && element.matches(":focus-visible");
    outside = false;
    const from = event.relatedTarget;
    const follows = from instanceof Node && (element.compareDocumentPosition(from) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
    if (arrived) host.enter(follows ? () => shiftTab(element) : undefined);
  });
}

/** Start the FerroUI WebAssembly renderer beside the application's WebAssembly module. */
export async function start(base: URL = site): Promise<void> {
  const element = document.getElementById(ROOT);
  if (element === null) throw new Error(`The page has no #${ROOT}`);
  const [module, host] = await Promise.all([WebAssembly.compileStreaming(fetch(new URL("app.wasm", base))), ferroHost(element, base)]);
  element.replaceChildren();
  let scenes = new ArrayBuffer(0);
  const session: WorkspaceSession = browserSession(module, {
    scenes: (run) => { scenes = run; },
    send: (message) => drawn(host, scenes, message),
    draw: () => "",
  });
  host.open(ROOT, (kind, ordinal, words, detail, x, y, down, shift) =>
    session.message({ type: "event", kind, ordinal, words, detail, x, y, down, shift }));
  readable(element);
  entered(element, host);
  opened(session);
}

/** Report a startup or runtime error to the console and `#osprey-diagnostics`. */
export function reportError(problem: unknown): void {
  failed(problem instanceof Error ? problem.message : String(problem));
}

void start().catch(reportError);
