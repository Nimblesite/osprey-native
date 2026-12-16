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
  problems(): string[];
}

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

async function ferroHost(element: HTMLElement, base: URL): Promise<FerroHost> {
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

function drawn(host: FerroHost, message: HostMessage): void {
  if (message.type === "fatal") failed(message.message);
  if (message.type !== "render" && message.type !== "frame") return;
  host.draw(new Uint8Array(message.shapes), new Uint8Array(message.views), new Uint8Array(message.text), pageDark());
  for (const problem of [...message.diagnostics, ...host.problems()]) failed(problem);
}

/** Start the FerroUI WebAssembly renderer beside the application's WebAssembly module. */
export async function start(base: URL = site): Promise<void> {
  const element = document.getElementById(ROOT);
  if (element === null) throw new Error(`The page has no #${ROOT}`);
  const [module, host] = await Promise.all([WebAssembly.compileStreaming(fetch(new URL("app.wasm", base))), ferroHost(element, base)]);
  element.replaceChildren();
  const session: WorkspaceSession = browserSession(module, { send: (message) => drawn(host, message), draw: () => "" });
  host.open(ROOT, (kind, ordinal, words, detail, x, y, down, shift) =>
    session.message({ type: "event", kind, ordinal, words, detail, x, y, down, shift }));
  opened(session);
}

/** Report a startup or runtime error to the console and `#osprey-diagnostics`. */
export function reportError(problem: unknown): void {
  failed(problem instanceof Error ? problem.message : String(problem));
}

void start().catch(reportError);
