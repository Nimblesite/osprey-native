// The FerroUI WebAssembly page bridge ([SHADCN-GALLERY-FERROUI]): resolves sibling FerroUI
// scripts relative to the host script's directory (even on deep component routes), streams
// app.wasm beside FerroUI's module, enables FerroUI's accessible mirror from the first frame,
// copies runs into FerroUI, forwards input events, and reports every fatal or host diagnostic.

import test, { mock } from "node:test";
import assert from "node:assert/strict";
import { register } from "node:module";

interface FakeHost {
  open(element: string, send: (...args: unknown[]) => void): void;
  draw(shapes: Uint8Array, views: Uint8Array, text: Uint8Array, dark: boolean): void;
  enter(back?: () => void): void;
  problems(): string[];
}

interface Frame {
  status: number;
  revision: number;
  runs: { shapes: ArrayBuffer; views: ArrayBuffer; text: ArrayBuffer; asks: ArrayBuffer };
}

interface SessionDepsDouble {
  runtime: { open(options: object): Promise<Frame>; event(touch: object): Promise<Frame> };
  send(message: unknown): void;
  draw(): string;
}

class FakeElement {
  static readonly DOCUMENT_POSITION_FOLLOWING = 4;
  hidden = false;
  textContent = "";
  name = "";
  content = "";
  cleared = 0;
  blurred = 0;
  focused: unknown[] = [];
  clicked = 0;
  focusVisible = true;
  enableButton: FakeElement | null = null;
  readonly attributes = new Map<string, string>();
  readonly listeners = new Map<string, ((event: { relatedTarget: unknown }) => void)[]>();
  readonly dispatched: unknown[] = [];
  readonly children = new Set<unknown>();
  readonly following = new Set<unknown>();
  replaceChildren(): void { this.cleared += 1; }
  blur(): void { this.blurred += 1; }
  click(): void { this.clicked += 1; }
  focus(options?: unknown): void { this.focused.push(options); }
  hasAttribute(name: string): boolean { return this.attributes.has(name); }
  setAttribute(name: string, value: string): void { this.attributes.set(name, value); }
  querySelector(selector: string): FakeElement | null {
    return selector === ".ferroui-enable-accessibility" ? this.enableButton : null;
  }
  addEventListener(type: string, listener: (event: { relatedTarget: unknown }) => void): void {
    const list = this.listeners.get(type) ?? [];
    list.push(listener);
    this.listeners.set(type, list);
  }
  dispatch(type: string, relatedTarget: unknown = null): void {
    for (const listener of this.listeners.get(type) ?? []) listener({ relatedTarget });
  }
  dispatchEvent(event: unknown): boolean {
    this.dispatched.push(event);
    return true;
  }
  contains(node: unknown): boolean { return node === this || this.children.has(node); }
  matches(selector: string): boolean { return selector === ":focus-visible" && this.focusVisible; }
  compareDocumentPosition(other: unknown): number {
    return this.following.has(other) ? FakeElement.DOCUMENT_POSITION_FOLLOWING : 0;
  }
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

test("FerroUI bridge resolves assets from the script directory, enables accessibility, copies runs, forwards events and reports failures", async (t) => {
  const globals = globalThis as Record<string, unknown>;
  const errors: unknown[][] = [];
  t.mock.method(console, "error", (...args: unknown[]) => { errors.push(args); });

  let elements: Record<string, FakeElement> = {};
  let colorScheme = "light";
  const scheme = { matches: false, addEventListener: () => {} };
  const body = new FakeElement();
  const appendedMeta: FakeElement[] = [];
  const doc = {
    title: "Accordion | Osprey Native",
    body,
    head: { append: (node: FakeElement) => { appendedMeta.push(node); } },
    activeElement: body as unknown,
    documentElement: { dataset: {} },
    createElement: (_tag: string) => new FakeElement(),
    getElementById: (id: string) => elements[id] ?? null,
  };
  globals.FERROUI_ENCODING = { encoding: "br", decoder: "brotli-decode.wasm" };
  globals.HTMLElement = FakeElement;
  globals.Node = FakeElement;
  globals.KeyboardEvent = class {
    constructor(readonly type: string, readonly init: Record<string, unknown>) {}
  };
  globals.matchMedia = () => scheme;
  globals.getComputedStyle = () => ({ colorScheme });
  globals.MutationObserver = class {
    observe(): void {}
    disconnect(): void {}
  };
  globals.location = { origin: "https://nimblesite.github.io" };
  globals.document = doc;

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
  const diag = new FakeElement();
  diag.hidden = true;
  const root = new FakeElement();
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
  assert.equal(appendedMeta.length, 1);
  assert.equal(appendedMeta[0]?.name, "ferroui-wasm-encoding");
  assert.equal(appendedMeta[0]?.content, JSON.stringify({ encoding: "br", decoder: "brotli-decode.wasm" }));

  // Full live path setup.
  const drawnFrames: { shapes: number[]; views: number[]; text: number[]; dark: boolean }[] = [];
  const hostOpened: string[] = [];
  const enteredDirs: boolean[] = [];
  const forwarded: unknown[] = [];
  const startedOptions: unknown[] = [];
  let onTouch: ((...args: unknown[]) => void) | undefined;
  let hostProblems: string[] = [];
  const fakeHost: FakeHost = {
    open(element, send) { hostOpened.push(element); onTouch = send; },
    draw(shapes, views, text, dark) { drawnFrames.push({ shapes: [...shapes], views: [...views], text: [...text], dark }); },
    enter(back) {
      enteredDirs.push(back !== undefined);
      back?.();
    },
    problems: () => hostProblems,
  };
  state.loadResult = { createRuntime: async () => fakeHost };

  let deps: SessionDepsDouble | undefined;
  const bytes = (...values: number[]): ArrayBuffer => new Uint8Array(values).buffer;
  const answer = (revision: number, shapes: ArrayBuffer): Frame =>
    ({ status: 0, revision, runs: { shapes, views: bytes(3, 4), text: bytes(5), asks: bytes(6) } });
  const answers: Frame[] = [];
  state.startInstance = (module) => {
    assert.deepEqual(module, { compiledFrom: { url: "https://nimblesite.github.io/osprey-native/shadcn/components/assets/abcdef012345/app.wasm" } });
    return () => answers.shift();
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

  // Refuses a FerroUI build that offers no accessibility enable button.
  root.enableButton = null;
  await assert.rejects(start(assetBase), /FerroUI offers no accessible elements on this page/);

  // Enables accessibility, sets aria-label from document.title, blurs root, and restores non-body focus.
  const enableButton = new FakeElement();
  const priorFocus = new FakeElement();
  root.enableButton = enableButton;
  doc.activeElement = priorFocus;
  await start(assetBase);
  assert.equal(enableButton.clicked, 1);
  assert.equal(root.blurred, 1);
  assert.equal(root.attributes.get("aria-label"), "Accordion | Osprey Native");
  assert.deepEqual(priorFocus.focused, [{ preventScroll: true }]);
  assert.deepEqual(hostOpened, ["osprey-root", "osprey-root"]);
  assert.equal(state.attached.at(-1), fakeHost);
  assert.equal(startedOptions.length, 1);
  assert.equal(deps!.draw(), "");

  // Keyboard focus entry (WCAG 2.4.3): forward from preceding or null, backward from following, ignored when inside or non-keyboard.
  const preceding = new FakeElement();
  const following = new FakeElement();
  const child = new FakeElement();
  root.children.add(child);
  root.following.add(following);
  root.dispatch("focusin", preceding);
  // Staying inside does not re-enter on focusout + focusin.
  doc.activeElement = child;
  root.dispatch("focusout");
  root.dispatch("focusin", following);
  // Leaving to the page and Shift+Tabbing back enters from the last control.
  doc.activeElement = following;
  root.dispatch("focusout");
  root.dispatch("focusin", following);
  // Pointer focus (not :focus-visible) leaves the current control alone.
  doc.activeElement = body;
  root.dispatch("focusout");
  root.focusVisible = false;
  root.dispatch("focusin", null);
  assert.deepEqual(enteredDirs, [false, true]);
  assert.deepEqual(
    root.dispatched.map((event) => ({ ...(event as Record<string, unknown>) })),
    [
      { type: "keydown", init: { key: "Tab", code: "Tab", shiftKey: true, bubbles: true, cancelable: true } },
      { type: "keyup", init: { key: "Tab", code: "Tab", shiftKey: true, bubbles: true, cancelable: true } },
    ],
  );

  // Existing aria-label is preserved and document.body is not refocused.
  const customRoot = new FakeElement();
  customRoot.enableButton = new FakeElement();
  customRoot.attributes.set("aria-label", "Custom Gallery");
  elements = { "osprey-root": customRoot, "osprey-diagnostics": diag };
  doc.activeElement = body;
  await start(assetBase);
  assert.equal(customRoot.attributes.get("aria-label"), "Custom Gallery");
  assert.deepEqual(body.focused, []);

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
  // The session gets each frame without its scenes, which only FerroUI reads ([SHADCN-GALLERY-FERROUI]), and FerroUI gets them whole.
  const scenes = bytes(1, 2);
  answers.push(answer(1, scenes), answer(2, bytes(9)));
  const opened = await deps!.runtime.open({});
  assert.deepEqual(opened, answer(1, bytes()));
  deps!.send({ type: "render", html: "", ...opened.runs, diagnostics: ["frame warning"] });
  assert.deepEqual([...new Uint8Array(scenes)], [1, 2], "the application's frame is left as it was");
  colorScheme = "light";
  hostProblems = [];
  const next = await deps!.runtime.event({ binding: 4 });
  assert.deepEqual(next, answer(2, bytes()));
  deps!.send({ type: "frame", shapes: next.runs.shapes, views: bytes(8), text: bytes(7), diagnostics: [] });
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
