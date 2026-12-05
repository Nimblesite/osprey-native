// The browser host's `host-call` capability (`browser`: `open-url`, `clipboard`) ([UI-EFFECTS]).

import test from "node:test";
import assert from "node:assert/strict";
import { hostCalled } from "../src/host_call.ts";

function makeAsk(space: string, operation: string, pairs: { name: string; value: string }[] = []) {
  return {
    kind: "host-call",
    text: (field: number) => (field === 1 ? space : field === 2 ? operation : ""),
    pairs: (field: number) => (field === 3 ? pairs : []),
  } as unknown as Parameters<typeof hostCalled>[0];
}

test("host-call browser open-url opens HTTPS URLs and refuses non-HTTPS, invalid, empty, or blocked opens", async () => {
  const globals = globalThis as Record<string, unknown>;
  const priorWindow = globals.window;
  const opened: [string, string, string][] = [];
  let allowOpen = true;
  globals.window = {
    open: (url: string, target: string, features: string) => {
      opened.push([url, target, features]);
      return allowOpen ? {} : null;
    },
  };
  try {
    const done = await hostCalled(makeAsk("browser", "open-url", [{ name: "https://ospreylang.dev/docs/", value: "" }]));
    assert.deepEqual(done, { detail: "{}" });
    assert.deepEqual(opened, [["https://ospreylang.dev/docs/", "_blank", "noopener,noreferrer"]]);

    await assert.rejects(hostCalled(makeAsk("browser", "open-url", [])), /open-url has no valid url/);
    await assert.rejects(hostCalled(makeAsk("browser", "open-url", [{ name: "not a url", value: "" }])), /open-url has no valid url/);
    await assert.rejects(hostCalled(makeAsk("browser", "open-url", [{ name: "http://example.com/", value: "" }])), /Only https URLs open/);
    await assert.rejects(hostCalled(makeAsk("browser", "open-url", [{ name: "javascript:alert(1)", value: "" }])), /Only https URLs open/);

    allowOpen = false;
    await assert.rejects(hostCalled(makeAsk("browser", "open-url", [{ name: "https://ospreylang.dev/", value: "" }])), /Could not open/);
  } finally {
    if (priorWindow === undefined) delete globals.window;
    else globals.window = priorWindow;
  }
});

test("host-call browser clipboard reads, writes, and refuses unavailable clipboard or unknown namespace/operation", async () => {
  const globals = globalThis as Record<string, unknown>;
  const hadNavigator = Object.prototype.hasOwnProperty.call(globals, "navigator");
  const priorDescriptor = Object.getOwnPropertyDescriptor(globals, "navigator");
  let held = "initial-clip";
  const setNavigator = (value: unknown) => {
    Object.defineProperty(globals, "navigator", { value, configurable: true, writable: true });
  };
  try {
    setNavigator({
      clipboard: {
        readText: async () => held,
        writeText: async (text: string) => { held = text; },
      },
    });
    const read1 = await hostCalled(makeAsk("browser", "clipboard", []));
    assert.deepEqual(read1, { detail: JSON.stringify({ text: "initial-clip" }) });

    const written = await hostCalled(makeAsk("browser", "clipboard", [{ name: "hello osprey", value: "" }]));
    assert.deepEqual(written, { detail: "{}" });
    assert.equal(held, "hello osprey");

    const read2 = await hostCalled(makeAsk("browser", "clipboard", [{ name: "", value: "" }]));
    assert.deepEqual(read2, { detail: JSON.stringify({ text: "hello osprey" }) });

    setNavigator({});
    await assert.rejects(hostCalled(makeAsk("browser", "clipboard", [])), /browser clipboard is unavailable/);

    await assert.rejects(hostCalled(makeAsk("apple", "open-url", [])), /answers no apple host-calls/);
    await assert.rejects(hostCalled(makeAsk("browser", "reboot", [])), /answers no reboot host-call/);
  } finally {
    if (hadNavigator && priorDescriptor !== undefined) Object.defineProperty(globals, "navigator", priorDescriptor);
    else delete globals.navigator;
  }
});
