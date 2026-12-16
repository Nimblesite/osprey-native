// The browser host's page addresses (`browser`: `address`, `visit`, `visited`) ([UI-EFFECTS]).

import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { hostCalled } from "../src/host_call.ts";

const globals = globalThis as unknown as Record<string, unknown>;
const held = ["location", "history", "addEventListener"].map((name) => [name, globals[name]] as const);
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

function call(operation: string, argument?: string, signal = new AbortController().signal): Promise<{ detail: string }> {
  const ask = {
    kind: "host-call",
    ticket: "t1",
    text: (at: number) => (at === 1 ? "browser" : operation),
    pairs: () => (argument === undefined ? [] : [{ name: argument, value: "" }]),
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
