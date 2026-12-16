// The FerroUI WebAssembly page bridge ([SHADCN-GALLERY-FERROUI]): resolves sibling FerroUI
// scripts relative to the host script's directory (even on deep component routes), streams
// app.wasm beside FerroUI's module, copies runs into FerroUI, forwards input events, and
// reports every fatal or host diagnostic cleanly.

import test, { mock } from "node:test";
import assert from "node:assert/strict";
import { register } from "node:module";

interface FakeHost {
  open(element: string, send: (...args: unknown[]) => void): void;
  draw(shapes: Uint8Array, views: Uint8Array, text: Uint8Array, dark: boolean): void;
  problems(): string[];
}

interface SessionDepsDouble {
  send(message: unknown): void;
  draw(): string;
}

const OSPREY_UI = new URL("../../../vscode-extension/client/src/osprey-ui/", import.meta.url).href;

const state = {
  loadResult: null as { createRuntime(): Promise<FakeHost> } | null,
  loadedScripts: [] as string[],
  attached: [] as unknown[],
  createWorkspaceSession: (_deps: SessionDepsDouble): unknown => ({}),
  startInstance: (_module: unknown, _guest: unknown): unknown => () => ({}),
};

(globalThis as Record<string, unknown>).__ferrouiTestState = state;

register(`data:text/javascript,${encodeURIComponent(`
export async function resolve(specifier, context, next) {
  if (specifier.endsWith("/ferroui-loader.js")) {
    return { url: "data:text/javascript,export async function loadModule(o){globalThis.__ferrouiTestState.loadedScripts.push(o.script);return globalThis.__ferrouiTestState.loadResult;}", shortCircuit: true };
  }
  if (specifier.endsWith("/ferroui.js")) {
    return { url: "data:text/javascript,export const FerroExports={attach(h){globalThis.__ferrouiTestState.attached.push(h);}};", shortCircuit: true };
  }
  return next(specifier, context);
}`)}`);

mock.module(`${OSPREY_UI}instance.ts`, {
  exports: { startInstance: (module: unknown, guest: unknown) => state.startInstance(module, guest) },
});
mock.module(`${OSPREY_UI}render.ts`, {
  exports: { renderWorkspace: () => "" },
});
mock.module(`${OSPREY_UI}session.ts`, {
  exports: { createWorkspaceSession: (deps: SessionDepsDouble) => state.createWorkspaceSession(deps) },
});

test("FerroUI bridge resolves assets from the script directory, copies runs, forwards events and reports failures", async (t) => {
  const globals = globalThis as Record<string, unknown>;
  const errors: unknown[][] = [];
  t.mock.method(console, "error", (...args: unknown[]) => { errors.push(args); });

  let elements: Record<string, { hidden: boolean; textContent: string; cleared: number; replaceChildren(): void }> = {};
  let colorScheme = "light";
  const scheme = { matches: false, addEventListener: () => {} };
  globals.matchMedia = () => scheme;
  globals.getComputedStyle = () => ({ colorScheme });
  globals.MutationObserver = class {
    observe(): void {}
    disconnect(): void {}
  };
  globals.location = { origin: "https://nimblesite.github.io" };
  globals.document = {
    documentElement: { dataset: {} },
    getElementById: (id: string) => elements[id] ?? null,
  };

  const fetched: string[] = [];
  globals.fetch = async (url: URL) => {
    fetched.push(String(url));
    return { url: String(url) };
  };
  t.mock.method(WebAssembly, "compileStreaming", async (source: Promise<unknown>) => ({ compiledFrom: await source }));

  // Initial top-level start runs with missing #osprey-root and missing #osprey-diagnostics.
  const { start, reportError } = await import("../src/ferroui.ts");
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.match(String(errors[0]?.[1]), /The page has no #osprey-root/);

  // With #osprey-diagnostics present and missing #osprey-root.
  const diag = { hidden: true, textContent: "", cleared: 0, replaceChildren() { this.cleared += 1; } };
  const root = { hidden: false, textContent: "Loading", cleared: 0, replaceChildren() { this.cleared += 1; } };
  elements = { "osprey-diagnostics": diag };
  await assert.rejects(start(), /The page has no #osprey-root/);

  // Reload-required path when loadModule returns null; script URL must resolve against assetBase, not document.baseURI.
  elements = { "osprey-root": root, "osprey-diagnostics": diag };
  state.loadResult = null;
  const assetBase = new URL("https://nimblesite.github.io/osprey-native/shadcn/components/assets/abcdef012345/");
  await assert.rejects(start(assetBase), /The page must reload before FerroUI can start/);
  assert.deepEqual(state.loadedScripts, [
    "https://nimblesite.github.io/osprey-native/shadcn/components/assets/abcdef012345/ferroui-osprey-page.js",
  ]);
  assert.equal(fetched[0], "https://nimblesite.github.io/osprey-native/shadcn/components/assets/abcdef012345/app.wasm");

  // Full live path: open, draw render/frame, ignore busy, report fatal + diagnostics + host problems, forward events.
  const drawnFrames: { shapes: number[]; views: number[]; text: number[]; dark: boolean }[] = [];
  const hostOpened: string[] = [];
  const forwarded: unknown[] = [];
  const startedOptions: unknown[] = [];
  let onTouch: ((...args: unknown[]) => void) | undefined;
  let hostProblems: string[] = [];
  const fakeHost: FakeHost = {
    open(element, send) { hostOpened.push(element); onTouch = send; },
    draw(shapes, views, text, dark) { drawnFrames.push({ shapes: [...shapes], views: [...views], text: [...text], dark }); },
    problems: () => hostProblems,
  };
  state.loadResult = { createRuntime: async () => fakeHost };

  let deps: SessionDepsDouble | undefined;
  state.startInstance = (module) => {
    assert.deepEqual(module, { compiledFrom: { url: "https://nimblesite.github.io/osprey-native/shadcn/components/assets/abcdef012345/app.wasm" } });
    return () => ({});
  };
  state.createWorkspaceSession = (given) => {
    deps = given;
    return {
      start: async (options: unknown) => { startedOptions.push(options); },
      message: (raw: unknown) => { forwarded.push(raw); },
      appearance: () => {},
      dispose: () => {},
    };
  };

  await start(assetBase);
  assert.equal(root.cleared, 1);
  assert.deepEqual(hostOpened, ["osprey-root"]);
  assert.equal(state.attached.at(-1), fakeHost);
  assert.equal(startedOptions.length, 1);
  assert.equal(deps!.draw(), "");

  // Non-render/frame messages: busy ignored, fatal surfaces in #osprey-diagnostics.
  deps!.send({ type: "busy", active: true });
  assert.equal(drawnFrames.length, 0);
  assert.equal(diag.hidden, true);
  deps!.send({ type: "fatal", message: "bridge crashed" });
  assert.equal(diag.hidden, false);
  assert.equal(diag.textContent, "bridge crashed");

  // Render and frame messages copy bytes to FerroUI with current pageDark and report diagnostics + host problems.
  colorScheme = "dark";
  hostProblems = ["host warning"];
  deps!.send({
    type: "render",
    html: "",
    shapes: new Uint8Array([1, 2]).buffer,
    views: new Uint8Array([3, 4]).buffer,
    text: new Uint8Array([5]).buffer,
    diagnostics: ["frame warning"],
  });
  colorScheme = "light";
  hostProblems = [];
  deps!.send({
    type: "frame",
    shapes: new Uint8Array([9]).buffer,
    views: new Uint8Array([8]).buffer,
    text: new Uint8Array([7]).buffer,
    diagnostics: [],
  });
  assert.deepEqual(drawnFrames, [
    { shapes: [1, 2], views: [3, 4], text: [5], dark: true },
    { shapes: [9], views: [8], text: [7], dark: false },
  ]);
  assert.equal(diag.textContent, "host warning");

  // Typed events from FerroUI reach the application session verbatim.
  onTouch!(2, 11, "enter", "detail", 12.5, 34.5, true, false);
  assert.deepEqual(forwarded, [{
    type: "event", kind: 2, ordinal: 11, words: "enter", detail: "detail", x: 12.5, y: 34.5, down: true, shift: false,
  }]);

  // Cover non-Error values through reportError.
  reportError("string-failure");
  assert.equal(diag.textContent, "string-failure");
});
