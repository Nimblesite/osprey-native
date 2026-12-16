// The page's one application session ([NATIVE-SHM-DELIVERY]): the wasm instance runs on the page,
// one call at a time, the VS Code host's session loop reads each frame, the shared renderer draws
// it, and the frame reaches the webview client through this window's own messages.

import { startInstance } from "../../../vscode-extension/client/src/osprey-ui/instance";
import { renderWorkspace } from "../../../vscode-extension/client/src/osprey-ui/render";
import { createWorkspaceSession, type SessionDeps, type WorkspaceSession } from "../../../vscode-extension/client/src/osprey-ui/session";
import type { NativeRuntime, SliceDelta } from "../../../vscode-extension/client/src/osprey-ui/wasi-runner";
import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";
import { chosen, saved } from "./files";
import { hostCalled } from "./host_call";
import { fetched } from "./http";
import { isStore, stored } from "./store";
import { browserGuest } from "./wasi";

/** The instance as the session's runtime: each call answers at once, in order. */
function runtime(module: WebAssembly.Module): NativeRuntime {
  const call = startInstance(module, browserGuest);
  let held: (readonly [string, string])[] = [];
  let id = 0;
  const delta = (): SliceDelta => held.splice(0);
  const now = (): number => Math.floor(Date.now() / 1000);
  return {
    open: async (options) => call({ id: (id += 1), call: "open", ...options, slices: delta() }),
    event: async (touch) => call({ id: (id += 1), call: "event", now: now(), ...touch, slices: delta() }),
    hold: (key, text) => { held = [...held, [key, text] as const]; },
    dispose: () => { held = []; },
  };
}

/** The page's media assets ([UI-COMPONENTS-MEDIA]): data and blob URLs as the application gave them,
 * anything else resolved against this page, so a relative source loads from the page's own origin. */
function resolveAsset(source: string): string {
  return /^(data|blob):/i.test(source) ? source : new URL(source, location.href).href;
}

/** Run an Osprey app with browser capabilities and deliver frames to the selected host. */
export function browserSession(module: WebAssembly.Module, output: Pick<SessionDeps, "send" | "draw">): WorkspaceSession {
  const pending = new Map<string, AbortController>();
  const cancel = (ticket: string): Completion => {
    const controller = pending.get(ticket);
    if (controller !== undefined) {
      pending.delete(ticket);
      controller.abort(new Error("cancelled"));
    }
    return { detail: "" };
  };
  const tracked = async (ask: Ask, perform: (ask: Ask, signal: AbortSignal) => Promise<Completion>): Promise<Completion> => {
    const controller = new AbortController();
    pending.set(ask.ticket, controller);
    try {
      return await perform(ask, controller.signal);
    } finally {
      pending.delete(ask.ticket);
    }
  };
  const execute = (ask: Ask, slices: ReadonlyMap<string, string>): Promise<Completion> => (
    ask.kind === "choose-file" ? chosen(ask)
      : ask.kind === "save-file" ? saved(ask, slices)
        : isStore(ask.kind) ? stored(ask, slices)
          : ask.kind === "host-call" ? tracked(ask, hostCalled)
            : ask.kind === "cancel" ? Promise.resolve(cancel(ask.text(1)))
              : ask.kind === "http" ? tracked(ask, fetched)
                : fetched(ask)
  );
  return createWorkspaceSession({
    ...output,
    runtime: runtime(module),
    execute,
    report: (error) => console.error("Osprey Native application:", error),
  });
}

/** Start the application in `module`, drawing into the shared browser client. */
export function pageSession(module: WebAssembly.Module): WorkspaceSession {
  return browserSession(module, {
    send: (message) => window.postMessage(message, location.origin),
    draw: (frame, regions, slices) => renderWorkspace({ regions, slices, theme: frame.theme, brand: false, loadingText: "Loading…", resolveAsset }),
  });
}
