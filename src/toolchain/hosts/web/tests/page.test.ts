// The page side of the browser host, driven with no browser: the file chooser, the bridge the
// webview client calls, the page's application session and the entry that loads them in order
// ([UI-EFFECTS], [NATIVE-SHM-DELIVERY]). Each test stands in only the browser's own objects.

import test, { mock } from "node:test";
import assert from "node:assert/strict";
import { register } from "node:module";

const OSPREY_UI = new URL("../../../vscode-extension/client/src/osprey-ui/", import.meta.url).href;

// The shared client the page session builds on, stood in once for the whole file: Node caches the
// session module, so each test points these at its own doubles.
const shared = {
  startInstance: (_module: unknown, _guest: unknown): unknown => () => ({}),
  renderWorkspace: (_options: object): string => "",
  createWorkspaceSession: (_deps: unknown): unknown => ({}),
};
mock.module(`${OSPREY_UI}instance.ts`, { exports: { startInstance: (module: unknown, guest: unknown) => shared.startInstance(module, guest) } });
mock.module(`${OSPREY_UI}render.ts`, { exports: { renderWorkspace: (options: object) => shared.renderWorkspace(options) } });
mock.module(`${OSPREY_UI}session.ts`, { exports: { createWorkspaceSession: (deps: unknown) => shared.createWorkspaceSession(deps) } });

function ask(texts: Record<number, string[]>, numbers: Record<number, number>, kind = "choose-file") {
  return {
    kind,
    fields: Object.keys(numbers).map((field) => ({ field: Number(field), number: numbers[Number(field)], text: "" })),
    texts: (field: number) => texts[field] ?? [],
    text: (field: number) => (texts[field] ?? [])[0] ?? "",
    number: (field: number) => numbers[field] ?? 0,
  };
}

interface Chooser { accept: string; type: string; files?: { name: string; size: number; arrayBuffer(): Promise<ArrayBuffer> }[] }

/** A `document` whose file chooser answers `pick` (undefined cancels) and records what it offered. */
function chooserDocument(pick: Chooser["files"] | undefined, offered: Chooser[]) {
  return {
    createElement: () => {
      const listeners: Record<string, () => void> = {};
      const input: Chooser & { addEventListener(name: string, run: () => void): void; click(): void } = {
        accept: "", type: "",
        addEventListener: (name, run) => { listeners[name] = run; },
        click: () => {
          offered.push(input);
          if (pick === undefined) listeners.cancel?.();
          else { input.files = pick; listeners.change?.(); }
        },
      };
      return input;
    },
  };
}

function file(name: string, bytes: Uint8Array) {
  return { name, size: bytes.length, arrayBuffer: async () => bytes.slice().buffer };
}

test("choose-file offers only its extensions, returns the name and fills the slice with base64", async () => {
  const { chosen } = await import("../src/files.ts");
  const offered: Chooser[] = [];
  const big = Uint8Array.from({ length: 0x8000 * 2 + 5 }, (_, at) => at % 251);
  const cases = [
    { pick: [file("notes.txt", new TextEncoder().encode("héllo"))], detail: "notes.txt", text: Buffer.from("héllo").toString("base64") },
    { pick: [file("song.mp3", big)], detail: "song.mp3", text: Buffer.from(big).toString("base64") },
    { pick: [file("empty.md", new Uint8Array())], detail: "empty.md", text: "" },
  ];
  for (const { pick, detail, text } of cases) {
    (globalThis as { document?: unknown }).document = chooserDocument(pick, offered);
    const done = await chosen(ask({ 1: ["txt", "mp3", "md"], 3: ["picked"] }, { 2: 1 << 20 }) as never);
    assert.equal(done.detail, detail);
    assert.deepEqual(done.slices, [{ key: "picked", text }]);
  }
  assert.deepEqual(offered.map((input) => [input.type, input.accept]), Array(3).fill(["file", ".txt,.mp3,.md"]));
  (globalThis as { document?: unknown }).document = chooserDocument(undefined, offered);
  assert.deepEqual(await chosen(ask({ 1: ["osp"], 3: ["picked"] }, { 2: 10 }) as never), { detail: "" });
  (globalThis as { document?: unknown }).document = chooserDocument([file("huge.bin", new Uint8Array(11))], offered);
  await assert.rejects(chosen(ask({ 1: ["bin"], 3: ["picked"] }, { 2: 10 }) as never), /huge\.bin is 11 bytes, over the 10 byte limit/);
  assert.equal(offered.length, 5, "a refused filter never opens the chooser");
});

test("choose-file refuses a missing limit, slice or extension filter before opening the chooser", async () => {
  const { chosen } = await import("../src/files.ts");
  const offered: Chooser[] = [];
  (globalThis as { document?: unknown }).document = chooserDocument([file("a.txt", new Uint8Array(1))], offered);
  const refusals: [Record<number, string[]>, Record<number, number>, RegExp][] = [
    [{ 1: ["txt"], 3: ["s"] }, {}, /no valid limit between 1 and 1073741824/],
    [{ 1: ["txt"], 3: ["s"] }, { 2: 0 }, /no valid limit/],
    [{ 1: ["txt"], 3: ["s"] }, { 2: (1 << 30) + 1 }, /no valid limit/],
    [{ 1: ["txt"] }, { 2: 4 }, /no valid slice/],
    [{ 3: ["s"] }, { 2: 4 }, /no valid file extension filter/],
    [{ 1: [".txt"], 3: ["s"] }, { 2: 4 }, /no valid file extension filter/],
    [{ 1: ["t x t"], 3: ["s"] }, { 2: 4 }, /no valid file extension filter/],
    [{ 1: Array(65).fill("txt"), 3: ["s"] }, { 2: 4 }, /no valid file extension filter/],
  ];
  for (const [texts, numbers, reason] of refusals) {
    await assert.rejects(chosen(ask(texts, numbers) as never), reason, JSON.stringify([texts, numbers]));
  }
  assert.equal(offered.length, 0);
});

test("save-file downloads the staged slice under a safe filename and revokes the blob URL", async () => {
  const { saved } = await import("../src/files.ts");
  const clicked: { download: string; href: string }[] = [];
  const blobs: Blob[] = [];
  const revoked: string[] = [];
  const priorCreate = URL.createObjectURL;
  const priorRevoke = URL.revokeObjectURL;
  URL.createObjectURL = (blob: Blob) => { blobs.push(blob); return "blob:test-save-1"; };
  URL.revokeObjectURL = (url: string) => { revoked.push(url); };
  (globalThis as { document?: unknown }).document = {
    createElement: (tag: string) => {
      assert.equal(tag, "a");
      const anchor = { download: "", href: "", click: () => { clicked.push({ download: anchor.download, href: anchor.href }); } };
      return anchor;
    },
  };
  try {
    const slices = new Map<string, string>([["export", "hello world"]]);
    const done = await saved(ask({ 1: ["report.txt"], 2: ["export"] }, {}, "save-file") as never, slices);
    assert.deepEqual(done, { detail: "report.txt" });
    assert.deepEqual(clicked, [{ download: "report.txt", href: "blob:test-save-1" }]);
    assert.deepEqual(revoked, ["blob:test-save-1"]);
    assert.equal(await blobs[0]!.text(), "hello world");

    for (const bad of ["", ".", "..", "a/b.txt", "a\\b.txt", "a\0b.txt"]) {
      await assert.rejects(saved(ask({ 1: [bad], 2: ["export"] }, {}, "save-file") as never, slices), /save-file has no valid name/, bad);
    }
    await assert.rejects(saved(ask({ 1: ["ok.txt"], 2: [""] }, {}, "save-file") as never, slices), /save-file has no valid slice/);
    await assert.rejects(saved(ask({ 1: ["ok.txt"], 2: ["missing"] }, {}, "save-file") as never, slices), /save-file slice is missing/);
  } finally {
    URL.createObjectURL = priorCreate;
    URL.revokeObjectURL = priorRevoke;
  }
});

interface Started { now: number; offset: number; platform: string; home: string; dark: boolean; arguments: string[] }

test("the bridge opens the app on ready, opens only https pages and hands every other message on", async (t) => {
  const started: Started[] = [];
  const messages: unknown[] = [];
  const appearances: boolean[] = [];
  const opened: [string, string, string][] = [];
  const compiled: number[][] = [];
  let changed: (() => void) | undefined;
  let rootChanged: (() => void) | undefined;
  let colorScheme = "light dark";
  const scheme = { matches: true, addEventListener: (_: string, run: () => void) => { changed = run; } };
  const live = {
    start: async (options: Started) => { started.push(options); },
    message: async (message: unknown) => { messages.push(message); },
    appearance: (dark: boolean) => { appearances.push(dark); },
  };
  shared.startInstance = (module) => { assert.equal(module, "module"); return () => ({}); };
  shared.createWorkspaceSession = () => live;
  const globals = globalThis as Record<string, unknown>;
  globals.OSPREY_APP_WASM = Buffer.from([0, 97, 115, 109]).toString("base64");
  globals.matchMedia = (query: string) => { assert.equal(query, "(prefers-color-scheme: dark)"); return scheme; };
  globals.getComputedStyle = () => ({ colorScheme });
  globals.MutationObserver = class {
    constructor(run: () => void) { rootChanged = run; }
    observe(root: unknown, options: MutationObserverInit): void {
      assert.equal(root, document.documentElement);
      assert.equal(options.attributes, true);
    }
    disconnect(): void {}
  };
  const keyed: { name: string; run: (event: unknown) => void; first: boolean }[] = [];
  class Canvas {}
  let viewport = new Canvas();
  globals.document = { documentElement: { dataset: { ospreyArgument: "http://127.0.0.1:18790" } },
    querySelector: (selector: string) => selector === 'canvas.osp-canvas[data-ordinal="4"]' ? viewport : null,
    addEventListener: (name: string, run: (event: unknown) => void, first: boolean) => { keyed.push({ name, run, first }); } };
  globals.HTMLCanvasElement = Canvas;
  globals.location = { origin: "http://127.0.0.1:18791" };
  globals.window = { open: (...args: [string, string, string]) => { opened.push(args); } };
  t.mock.method(WebAssembly, "compile", async (bytes: Uint8Array) => { compiled.push([...bytes]); return "module"; });
  await import("../src/bridge.ts");
  const api = (globals.acquireVsCodeApi as () => { postMessage(message: unknown): void })();
  api.postMessage({ type: "external", url: "https://ospreylang.dev/docs/" });
  for (const unsafe of ["http://example.com/", "javascript:alert(1)", 7]) api.postMessage({ type: "external", url: unsafe });
  api.postMessage({ type: "ready" });
  api.postMessage({ type: "event", binding: 3 });
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.deepEqual(compiled, [[0, 97, 115, 109]]);
  // WCAG 2.1.2: Tab always leaves a canvas, so the client, which would cancel it, never hears it. Every other key goes on,
  // and so does Tab anywhere else, where the client holds focus in an open dialog.
  const [keys] = keyed;
  assert.deepEqual([keyed.length, keys?.name, keys?.first], [1, "keydown", true]);
  const stopped = [new Canvas(), {}].flatMap((target) => ["Tab", "Enter", " ", "ArrowDown", "a"].filter((key) => {
    let held = false;
    keys?.run({ key, target, stopImmediatePropagation: () => { held = true; } });
    return held;
  }).map((key) => `${key} ${target instanceof Canvas ? "canvas" : "elsewhere"}`));
  assert.deepEqual(stopped, ["Tab canvas"]);
  assert.deepEqual(opened, [["https://ospreylang.dev/docs/", "_blank", "noopener"]]);
  assert.equal(started.length, 1);
  const [first] = started;
  assert.deepEqual({ ...first, now: 0, offset: 0 }, { now: 0, offset: 0, platform: "web", home: "", dark: true, arguments: ["http://127.0.0.1:18790"] });
  assert.ok(Math.abs(first!.now - Date.now() / 1000) < 5, "now is in seconds");
  assert.equal(first!.offset, -new Date().getTimezoneOffset() * 60);
  assert.deepEqual(messages, [
    { type: "external", url: "http://example.com/" }, { type: "external", url: "javascript:alert(1)" },
    { type: "external", url: 7 }, { type: "event", binding: 3 },
  ]);
  const viewed = (x: number, y: number, ordinal = 4) => ({ type: "event", kind: 3, ordinal, x, y });
  const firstView = viewed(640, 480);
  const resized = viewed(640, 800);
  const lostCanvas = viewed(640, 480, 9);
  const invalidView = viewed(Infinity, 480);
  for (const event of [firstView, firstView, resized, resized, lostCanvas, invalidView]) api.postMessage(event);
  viewport = new Canvas();
  api.postMessage(resized);
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.deepEqual(messages.slice(4), [firstView, resized, lostCanvas, invalidView, resized]);
  scheme.matches = false;
  changed?.();
  scheme.matches = true;
  changed?.();
  assert.deepEqual(appearances, [false, true]);
  colorScheme = "light";
  rootChanged?.();
  rootChanged?.();
  scheme.matches = true;
  changed?.();
  colorScheme = "dark";
  scheme.matches = false;
  rootChanged?.();
  colorScheme = "normal";
  rootChanged?.();
  assert.deepEqual(appearances, [false, true, false, true, false]);
  // With no launch argument on the page, the application gets the page's own origin.
  globals.document = { documentElement: { dataset: {} } };
  api.postMessage({ type: "ready" });
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.deepEqual(started.map(({ arguments: arguments_, dark }) => [arguments_, dark]), [
    [["http://127.0.0.1:18790"], true], [["http://127.0.0.1:18791"], false],
  ]);
});

interface Request { id: number; call: string; now?: number; slices: (readonly [string, string])[]; [key: string]: unknown }
interface Deps {
  runtime: { open(options: object): Promise<unknown>; event(touch: object): Promise<unknown>; hold(key: string, text: string): void; dispose(): void };
  send(message: unknown): void;
  execute(ask: { kind: string }, slices: ReadonlyMap<string, string>): Promise<unknown>;
  draw(frame: { theme: string }, regions: unknown, slices: unknown): string;
  report(error: unknown): void;
}

test("the page session runs each call in order, carries held slices once and routes each ask", async (t) => {
  const requests: Request[] = [];
  const rendered: object[] = [];
  const posted: [unknown, string][] = [];
  let deps: Deps | undefined;
  shared.startInstance = (module, guest) => {
    assert.equal(module, "module");
    assert.ok(guest, "the browser's WASI guest");
    return (request: Request) => { requests.push(request); return { id: request.id }; };
  };
  shared.renderWorkspace = (options) => { rendered.push(options); return "<main/>"; };
  shared.createWorkspaceSession = (given) => { deps = given as Deps; return { given }; };
  const globals = globalThis as Record<string, unknown>;
  globals.location = { origin: "http://127.0.0.1:18791", href: "http://127.0.0.1:18791/bank/index.html" };
  globals.window = { postMessage: (message: unknown, origin: string) => { posted.push([message, origin]); } };
  const { pageSession } = await import("../src/session.ts");
  pageSession("module");
  const { runtime, send, execute, draw, report } = deps!;
  runtime.hold("a", "1");
  runtime.hold("b", "2");
  await runtime.open({ width: 390, dark: true });
  await runtime.event({ binding: 4 });
  runtime.hold("c", "3");
  runtime.dispose();
  await runtime.event({ binding: 5 });
  runtime.hold("d", "4");
  await runtime.event({ binding: 6 });
  assert.deepEqual(requests.map(({ id, call, slices }) => [id, call, slices]), [
    [1, "open", [["a", "1"], ["b", "2"]]], [2, "event", []], [3, "event", []], [4, "event", [["d", "4"]]],
  ]);
  assert.deepEqual({ width: requests[0]!.width, dark: requests[0]!.dark, binding: requests[3]!.binding }, { width: 390, dark: true, binding: 6 });
  for (const request of requests.slice(1)) assert.ok(Math.abs((request.now as number) - Date.now() / 1000) < 5);
  send({ type: "frame" });
  assert.deepEqual(posted, [[{ type: "frame" }, "http://127.0.0.1:18791"]]);
  // A file ask reaches the chooser, store asks reach browser storage, host-call reaches browser host-call, cancel aborts tracked fetches, and every other ask reaches http, which refuses what it is not.
  const empty = { ticket: "t0", fields: [], texts: () => [], text: () => "", number: () => 0, pairs: () => [] };
  const slices = new Map<string, string>();
  await assert.rejects(execute({ kind: "choose-file", ...empty }, slices) as Promise<unknown>, /choose-file has no valid limit/);
  await assert.rejects(execute({ kind: "save-file", ...empty }, slices) as Promise<unknown>, /save-file has no valid name/);
  await assert.rejects(execute({ kind: "store-read", ...empty }, slices) as Promise<unknown>, /browser storage is unavailable|store-read has no valid name/);
  await assert.rejects(execute({ kind: "host-call", ...empty }, slices) as Promise<unknown>, /answers no  host-calls/);
  await assert.rejects(execute({ kind: "reveal", ...empty }, slices) as Promise<unknown>, /answers no reveal requests/);
  assert.deepEqual(await execute({ kind: "cancel", ...empty, text: (f: number) => (f === 1 ? "unknown-ticket" : "") } as never, slices), { detail: "" });

  let seenSignal: AbortSignal | undefined;
  let resolveFetch: (() => void) | undefined;
  t.mock.method(globalThis, "fetch", (_url: unknown, init?: RequestInit) => {
    seenSignal = init?.signal ?? undefined;
    return new Promise((_resolve, reject) => {
      resolveFetch = () => reject(seenSignal?.reason ?? new Error("aborted"));
      seenSignal?.addEventListener("abort", () => reject(seenSignal?.reason ?? new Error("aborted")));
    });
  });
  const pendingHttp = execute({
    kind: "http",
    ticket: "req-42",
    fields: [],
    texts: () => [],
    text: (f: number) => (f === 1 ? "GET" : f === 2 ? "https://example.com/slow" : f === 7 ? "out" : ""),
    number: (f: number) => (f === 5 ? 1024 : f === 6 ? 10_000 : 0),
    pairs: () => [],
  } as never, slices);
  assert.equal(seenSignal?.aborted, false);
  const cancelled = await execute({ kind: "cancel", ...empty, text: (f: number) => (f === 1 ? "req-42" : "") } as never, slices);
  assert.deepEqual(cancelled, { detail: "" });
  assert.equal(seenSignal?.aborted, true);
  await assert.rejects(pendingHttp, /cancelled/);
  resolveFetch?.();
  assert.equal(draw({ theme: "dark" }, ["region"], ["slice"]), "<main/>");
  const options = rendered[0] as { resolveAsset(source: string): string; theme: string; brand: boolean; loadingText: string; regions: unknown; slices: unknown };
  assert.deepEqual({ theme: options.theme, brand: options.brand, loadingText: options.loadingText, regions: options.regions, slices: options.slices },
    { theme: "dark", brand: false, loadingText: "Loading…", regions: ["region"], slices: ["slice"] });
  assert.equal(options.resolveAsset("data:image/png;base64,AA=="), "data:image/png;base64,AA==");
  assert.equal(options.resolveAsset("BLOB:http://x/1"), "BLOB:http://x/1");
  assert.equal(options.resolveAsset("films/intro.mp4"), "http://127.0.0.1:18791/bank/films/intro.mp4");
  assert.equal(options.resolveAsset("/logo.png"), "http://127.0.0.1:18791/logo.png");
  const reported = t.mock.method(console, "error", () => {});
  report(new Error("lost"));
  assert.deepEqual(reported.mock.calls[0]!.arguments, ["Osprey Native application:", new Error("lost")]);

  // Hosting::secondary (12) and Hosting::written (13) are bridged across createWorkspaceSession (Nimblesite/osprey#801).
  const relayed: unknown[] = [];
  const delegated: string[] = [];
  let extDeps: Deps | undefined;
  shared.createWorkspaceSession = (given) => {
    extDeps = given as Deps;
    return {
      start: async () => { delegated.push("start"); },
      appearance: (dark: boolean) => { delegated.push(`appearance:${dark}`); },
      dispose: () => { delegated.push("dispose"); },
      message: (raw: unknown) => { relayed.push(raw); },
    };
  };
  const { browserSession } = await import("../src/session.ts");
  const session = browserSession("module" as never, { send: () => {}, draw: () => "" });
  await session.start({} as never);
  session.appearance(true);
  const secondary = { type: "event", kind: 12, ordinal: 0, words: "", detail: "", x: 40, y: 20, down: false, shift: false };
  const written = { type: "event", kind: 13, ordinal: 1, words: "Ada, É!", detail: "ime", x: 0, y: 0, down: false, shift: false };
  // [UI-SCENE-SCROLL] A scroll carries its distances across and down as text, and Shift.
  const scrolledBy = { type: "event", kind: 14, ordinal: 2, words: "-12.5", detail: "40", x: 7.5, y: 3, down: false, shift: true };
  session.message(secondary);
  session.message(written);
  session.message(scrolledBy);
  for (const ignored of [
    null,
    { type: "event", kind: 8, ordinal: 0, words: "", detail: "", x: 0, y: 0, down: false, shift: false },
    { type: "event", kind: 12, ordinal: -1, words: "", detail: "", x: 0, y: 0, down: false, shift: false },
    { type: "event", kind: 12, ordinal: 0, words: 7, detail: "", x: 0, y: 0, down: false, shift: false },
    { type: "event", kind: 12, ordinal: 0, words: "", detail: "", x: Number.NaN, y: 0, down: false, shift: false },
    { type: "event", kind: 13, ordinal: 0, words: "a", detail: "", x: 0, y: 0, down: "no", shift: false },
    { type: "event", kind: 14, ordinal: 0, words: "1", detail: 2, x: 0, y: 0, down: false, shift: false },
    { type: "event", kind: 14, ordinal: 0, words: "1", detail: "2", x: 0, y: Number.POSITIVE_INFINITY, down: false, shift: false },
    { type: "event", kind: 15, ordinal: 0, words: "1", detail: "2", x: 0, y: 0, down: false, shift: false },
  ]) {
    session.message(ignored);
  }
  assert.equal(relayed.length, 12);
  const bridgedSecondary = relayed[0] as Record<string, unknown>;
  const bridgedWritten = relayed[1] as Record<string, unknown>;
  assert.equal(bridgedSecondary.kind, 0);
  const bridgedScroll = relayed[2] as Record<string, unknown>;
  assert.equal(bridgedWritten.kind, 0);
  assert.equal(bridgedScroll.kind, 0);
  assert.deepEqual(relayed.slice(3).map((raw) => (raw as { kind?: number } | null)?.kind), [undefined, 8, 12, 12, 12, 13, 14, 14, 15], "a malformed event is passed on unchanged");
  await extDeps!.runtime.event(bridgedSecondary);
  await extDeps!.runtime.event(bridgedWritten);
  await extDeps!.runtime.event(bridgedScroll);
  await extDeps!.runtime.event({ kind: 0, ordinal: 0, words: "tap", detail: "plain", x: 0, y: 0, down: false, shift: false });
  const lastFour = requests.slice(-4);
  assert.deepEqual(lastFour.map(({ kind, ordinal, words, detail, x, y, shift }) => ({ kind, ordinal, words, detail, x, y, shift })), [
    { kind: 12, ordinal: 0, words: "", detail: "", x: 40, y: 20, shift: false },
    { kind: 13, ordinal: 1, words: "Ada, É!", detail: "ime", x: 0, y: 0, shift: false },
    { kind: 14, ordinal: 2, words: "-12.5", detail: "40", x: 7.5, y: 3, shift: true },
    { kind: 0, ordinal: 0, words: "tap", detail: "plain", x: 0, y: 0, shift: false },
  ]);
  session.dispose();
  assert.deepEqual(delegated, ["start", "appearance:true", "dispose"]);
});

test("the entry loads the bridge before the webview client", async () => {
  // Each module the entry imports is replaced by one that records its own evaluation.
  register(`data:text/javascript,${encodeURIComponent(`
export async function resolve(specifier, context, next) {
  const name = specifier === "./bridge" ? "bridge" : specifier.endsWith("/osprey-ui/webview/main") ? "client" : undefined;
  if (name === undefined || !context.parentURL?.endsWith("/hosts/web/src/main.ts")) return next(specifier, context);
  return { url: "data:text/javascript,globalThis.ospreyEntryOrder.push(" + JSON.stringify(name) + ")", shortCircuit: true };
}`)}`);
  const order: string[] = [];
  (globalThis as { ospreyEntryOrder?: string[] }).ospreyEntryOrder = order;
  await import("../src/main.ts");
  assert.deepEqual(order, ["bridge", "client"]);
});

