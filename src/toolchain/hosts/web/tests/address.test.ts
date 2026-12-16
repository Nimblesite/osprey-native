// The browser host's page addresses and display frames (`browser`: `address`, `visit`, `visited`, `frame`) ([UI-EFFECTS]).

import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { hostCalled } from "../src/host_call.ts";

const globals = globalThis as unknown as Record<string, unknown>;
const held = ["location", "history", "addEventListener", "document"].map((name) => [name, globals[name]] as const);
let steps: URL[] = [];
let page = new EventTarget();

/** A page at `first`, with a history that only `pushState` and `back` change. */
beforeEach(() => {
  steps = [new URL("https://gallery.test/shadcn/components/accordion/?tab=base#usage")];
  page = new EventTarget();
  Object.defineProperty(globalThis, "location", { configurable: true, get: () => steps.at(-1) });
  globals["history"] = { pushState: (_state: unknown, _title: string, url: string) => steps.push(new URL(url)) };
  globals["addEventListener"] = page.addEventListener.bind(page);
});

afterEach(() => {
  for (const [name, value] of held) Object.defineProperty(globalThis, name, { configurable: true, writable: true, value });
});

function back(): void {
  steps.pop();
  page.dispatchEvent(new Event("popstate"));
}

function call(operation: string, argument?: string, signal = new AbortController().signal, value = ""): Promise<{ detail: string }> {
  const ask = {
    kind: "host-call",
    ticket: "t1",
    text: (at: number) => (at === 1 ? "browser" : operation),
    pairs: () => (argument === undefined ? [] : [{ name: argument, value }]),
  } as unknown as Parameters<typeof hostCalled>[0];
  return hostCalled(ask, signal) as Promise<{ detail: string }>;
}

const at = async (answer: Promise<{ detail: string }>): Promise<string> => (JSON.parse((await answer).detail) as { address: string }).address;

test("the application learns its address and visits others on this site, each one step of history", async () => {
  assert.equal(await at(call("address")), "/shadcn/components/accordion/?tab=base#usage");
  assert.equal(await at(call("visit", "/shadcn/components/button/")), "/shadcn/components/button/");
  assert.equal(await at(call("visit", "#sizes")), "/shadcn/components/button/#sizes");
  assert.equal(await at(call("visit", "../card/?tab=aria")), "/shadcn/components/card/?tab=aria");
  assert.equal(steps.length, 4);
  assert.equal(await at(call("visit", "https://gallery.test/shadcn/components/card/?tab=aria")), "/shadcn/components/card/?tab=aria");
  assert.equal(steps.length, 4, "visiting the address already shown adds no step");
  assert.equal(await at(call("address")), "/shadcn/components/card/?tab=aria");
});

test("no address on another site, and no script, is visited", async () => {
  for (const target of ["https://example.com/", "//example.com/a", "http://gallery.test/", "javascript:alert(1)", "data:text/html,x"]) {
    await assert.rejects(call("visit", target), /stays on this site/, target);
  }
  await assert.rejects(call("visit", "https://"), /Invalid URL/);
  await assert.rejects(call("visit", ""), /visit has no address/);
  await assert.rejects(call("visit"), /visit has no address/);
  assert.equal(steps.length, 1);
});

test("back and forward reach the application, and none is missed between two questions", async () => {
  await call("visit", "/shadcn/components/button/");
  await call("visit", "/shadcn/components/card/");
  const first = call("visited", "/shadcn/components/card/");
  back();
  assert.equal(await at(first), "/shadcn/components/button/");
  back();
  assert.equal(await at(call("visited", "/shadcn/components/button/")), "/shadcn/components/accordion/?tab=base#usage");
  const unsaid = call("visited");
  page.dispatchEvent(new Event("popstate"));
  assert.equal(await at(unsaid), "/shadcn/components/accordion/?tab=base#usage");
});

test("a question that is cancelled ends, and a later step of history does not answer it", async () => {
  const asked = new AbortController();
  const waiting = call("visited", undefined, asked.signal);
  asked.abort(new Error("cancelled"));
  await assert.rejects(waiting, /cancelled/);
  page.dispatchEvent(new Event("popstate"));
  await assert.rejects(waiting, /cancelled/);
  await assert.rejects(call("visited", undefined, asked.signal), /cancelled/);
});

test("a canvas link and the browser's Back button answer the same address subscription", async () => {
  const initial = await at(call("address"));
  const waiting = at(call("visited", initial));
  let answered = false;
  void waiting.then(() => { answered = true; });
  page.dispatchEvent(new Event("popstate"));
  await call("visit", initial);
  assert.equal(answered, false);
  const destination = "/shadcn/components/aria/accordion/";
  assert.equal(await at(call("visit", destination)), destination);
  assert.equal(await waiting, destination);
  const next = at(call("visited", destination));
  back();
  assert.equal(await next, initial);
  assert.equal(steps.length, 1);
});

test("only the current canvas page sets the heading and title", async () => {
  const initial = await at(call("address"));
  const heading = { textContent: "Accordion" };
  const site = { content: "Gallery" };
  let embedded = true;
  const document = {
    title: "Accordion | Gallery",
    querySelector: (selector: string) => {
      if (!embedded) return null;
      return selector === "[data-osprey-page-heading]" ? heading : site;
    },
  };
  globals["document"] = document;
  const target = "/shadcn/components/card/";
  assert.equal(await at(call("visited", target, undefined, "Card")), initial);
  assert.equal(document.title, "Accordion | Gallery");

  await call("visit", target);
  const card = call("visited", target, undefined, "Card");
  assert.equal(document.title, "Card | Gallery");
  assert.equal(heading.textContent, "Card");
  back();
  assert.equal(await at(card), initial);

  embedded = false;
  const restored = call("visited", initial, undefined, "Accordion");
  assert.equal(document.title, "Accordion");
  assert.equal(await at(call("visit", target)), target);
  assert.equal(await at(restored), target);
});

test("each display frame is told once with its moment and the person's motion setting, and a cancelled one never comes", async (t) => {
  const due = new Map<number, (now: number) => void>();
  let next = 0;
  let still = false;
  const doubles: Record<string, unknown> = {
    requestAnimationFrame: (tell: (now: number) => void) => { due.set((next += 1), tell); return next; },
    cancelAnimationFrame: (id: number) => { due.delete(id); },
    matchMedia: (query: string) => ({ matches: query === "(prefers-reduced-motion: reduce)" && still }),
  };
  for (const [name, value] of Object.entries(doubles)) globals[name] = value;
  t.after(() => { for (const name of Object.keys(doubles)) delete globals[name]; });
  const shown = (now: number): void => {
    const told = [...due.values()];
    due.clear();
    for (const tell of told) tell(now);
  };
  const told = async (answer: Promise<{ detail: string }>): Promise<unknown> => JSON.parse((await answer).detail) as unknown;

  const first = told(call("frame"));
  let answered = false;
  void first.then(() => { answered = true; });
  await Promise.resolve();
  assert.equal(answered, false, "nothing is told before the display draws");
  shown(1000.5);
  assert.deepEqual(await first, { now: 1000.5, reduced: false });
  assert.equal(due.size, 0, "one question asks for one frame");

  still = true;
  const second = told(call("frame"));
  shown(1008.8);
  assert.deepEqual(await second, { now: 1008.8, reduced: true });

  const asked = new AbortController();
  const waiting = call("frame", undefined, asked.signal);
  assert.equal(due.size, 1);
  asked.abort(new Error("cancelled"));
  await assert.rejects(waiting, /cancelled/);
  assert.equal(due.size, 0);
  await assert.rejects(call("frame", undefined, asked.signal), /cancelled/);
  assert.equal(due.size, 0, "a question already cancelled asks for no frame");
});
