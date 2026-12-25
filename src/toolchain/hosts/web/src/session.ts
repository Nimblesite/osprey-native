// The page's one application session ([NATIVE-SHM-DELIVERY]): the wasm instance runs on the page,
// one call at a time, the VS Code host's session loop reads each frame, the shared renderer draws
// it, and the frame reaches the webview client through this window's own messages.

import { startInstance } from "../../../vscode-extension/client/src/osprey-ui/instance";
import { renderWorkspace } from "../../../vscode-extension/client/src/osprey-ui/render";
import { createWorkspaceSession, type SessionDeps, type WorkspaceSession } from "../../../vscode-extension/client/src/osprey-ui/session";
import type { FrameResult, NativeRuntime, SliceDelta } from "../../../vscode-extension/client/src/osprey-ui/wasi-runner";
import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";
import { chosen, saved } from "./files";
import { hostCalled } from "./host_call";
import { fetched } from "./http";
import { isStore, stored } from "./store";
import { browserGuest } from "./wasi";

/** Where a page's frames go. A host that reads the scenes itself takes them with `scenes`, before their frame is sent;
 * the session then reads every other part of the frame and no scene. */
export interface PageOutput extends Pick<SessionDeps, "send" | "draw"> {
  readonly scenes?: (run: ArrayBuffer) => void;
}

interface DeferredKind {
  readonly kind: number;
  readonly detail: string;
}

/** Workaround for Nimblesite/osprey#801: admit Hosting::secondary (12), Hosting::written (13) and
 * Hosting::scrolled (14, [UI-SCENE-SCROLL]) through `createWorkspaceSession`, whose `parseTouch` drops kinds above `EVENT.lasso` (7). */
function extendedTouch(raw: unknown): DeferredKind | undefined {
  if (typeof raw !== "object" || raw === null) return undefined;
  const e = raw as Record<string, unknown>;
  if (e.type !== "event" || (e.kind !== 12 && e.kind !== 13 && e.kind !== 14)) return undefined;
  if (typeof e.ordinal !== "number" || !Number.isInteger(e.ordinal) || e.ordinal < 0) return undefined;
  if (typeof e.words !== "string" || typeof e.detail !== "string") return undefined;
  if (typeof e.x !== "number" || !Number.isFinite(e.x) || typeof e.y !== "number" || !Number.isFinite(e.y)) return undefined;
  if (typeof e.down !== "boolean" || typeof e.shift !== "boolean") return undefined;
  return { kind: e.kind, detail: e.detail };
}

/** The instance as the session's runtime: once it has started, each call answers at once, in order. */
function runtime(module: WebAssembly.Module, scenes: PageOutput["scenes"], deferred: Map<string, DeferredKind>): NativeRuntime {
  const call = startInstance(module, browserGuest);
  let held: (readonly [string, string])[] = [];
  let id = 0;
  const delta = (): SliceDelta => held.splice(0);
  const now = (): number => Math.floor(Date.now() / 1000);
  const told = (frame: FrameResult): FrameResult => {
    if (scenes === undefined) return frame;
    scenes(frame.runs.shapes);
    return { ...frame, runs: { ...frame.runs, shapes: new ArrayBuffer(0) } };
  };
  return {
    open: async (options) => told((await call)({ id: (id += 1), call: "open", ...options, slices: delta() })),
    event: async (touch) => {
      const saved = touch.kind === 0 ? deferred.get(touch.detail) : undefined;
      if (saved !== undefined) {
        deferred.delete(touch.detail);
        touch = { ...touch, kind: saved.kind, detail: saved.detail };
      }
      return told((await call)({ id: (id += 1), call: "event", now: now(), ...touch, slices: delta() }));
    },
    hold: (key, text) => { held = [...held, [key, text] as const]; },
    dispose: () => { held = []; deferred.clear(); },
  };
}

/** The page's media assets ([UI-COMPONENTS-MEDIA]): data and blob URLs as the application gave them,
 * anything else resolved against this page, so a relative source loads from the page's own origin. */
function resolveAsset(source: string): string {
  return /^(data|blob):/i.test(source) ? source : new URL(source, location.href).href;
}

/** Run an Osprey app with browser capabilities and deliver frames to the selected host. */
export function browserSession(module: WebAssembly.Module, { scenes, ...output }: PageOutput): WorkspaceSession {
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
  const deferred = new Map<string, DeferredKind>();
  const nonce = new Uint8Array(8);
  browserGuest.random(nonce);
  const tag = Array.from(nonce, (byte) => byte.toString(16).padStart(2, "0")).join("");
  let seq = 0;
  const inner = createWorkspaceSession({
    ...output,
    runtime: runtime(module, scenes, deferred),
    execute,
    report: (error) => console.error("Osprey Native application:", error),
  });
  return {
    start: (options) => inner.start(options),
    appearance: (dark) => inner.appearance(dark),
    dispose: () => { deferred.clear(); inner.dispose(); },
    message: (raw) => {
      const ext = extendedTouch(raw);
      if (ext === undefined) { inner.message(raw); return; }
      const token = `${tag}:${(seq += 1)}`;
      deferred.set(token, ext);
      inner.message({ ...(raw as Record<string, unknown>), kind: 0, detail: token });
    },
  };
}

/** Start the application in `module`, drawing into the shared browser client. */
export function pageSession(module: WebAssembly.Module): WorkspaceSession {
  return browserSession(module, {
    send: (message) => window.postMessage(message, location.origin),
    draw: (frame, regions, slices) => renderWorkspace({ regions, slices, theme: frame.theme, brand: false, loadingText: "Loading…", resolveAsset }),
  });
}
