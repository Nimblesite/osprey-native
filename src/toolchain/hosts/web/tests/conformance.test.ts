// Implements [NATIVE-HOSTS-CONFORMANCE]: loads the checked-in @osprey/native probe conformance
// fixture, verifies every step's told-row wire integrity and runs the fixture's store-read ask
// through the browser host's store capability.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import assert from "node:assert/strict";
import { stored } from "../src/store.ts";

interface Expected {
  dark: boolean;
  problem: string;
  asked: string;
  tickets: string;
  written: string;
  rows: string[];
}

interface Fixture {
  spec: string;
  start: { now: number; offset: number; platform: string; home: string; dark: boolean };
  initial: Expected;
  steps: { name: string; event: { now: number; kind: number; ordinal: number; words: string; detail: string; down: boolean }; expected: Expected }[];
}

function assertValidRows(rows: string[], label: string): void {
  assert.ok(rows.length > 0, `${label} has told rows`);
  for (let i = 0; i < rows.length; i += 1) {
    const parts = rows[i]!.split("/");
    assert.ok(parts.length >= 4, `${label} row ${i} has wire fields`);
    const kind = Number(parts[0]);
    const parent = Number(parts[1]);
    assert.ok(kind === 33 || kind === 34 || kind === 35, `${label} row ${i} is a told row kind`);
    assert.ok(parent === -1 || (parent >= 0 && parent < i), `${label} row ${i} parent ${parent} in bounds`);
  }
}

test("probe conformance fixture rows and store-read capability pass in the browser host", async () => {
  const here = path.dirname(fileURLToPath(import.meta.url));
  const fixturePath = path.resolve(here, "../../../../osprey/packages/native/conformance/probe.json");
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8")) as Fixture;

  assert.equal(fixture.spec, "NATIVE-HOSTS-CONFORMANCE");
  assert.equal(fixture.steps.length, 6);
  assertValidRows(fixture.initial.rows, "initial");
  assert.ok(fixture.initial.rows.some((r) => r.endsWith("/Count 0")));
  assert.ok(fixture.initial.rows.some((r) => r.endsWith(`/${fixture.start.platform}`)));

  for (const step of fixture.steps) {
    assertValidRows(step.expected.rows, step.name);
    assert.ok(step.expected.rows.some((r) => r.endsWith("/Count 1")), step.name);
  }
  assert.equal(fixture.steps[1]!.expected.written, "echo=hello");
  assert.equal(fixture.steps[2]!.expected.asked, "store-read");
  assert.equal(fixture.steps[2]!.expected.tickets, "load:1");
  assert.ok(fixture.steps[3]!.expected.rows.some((r) => r.endsWith("/from-store")));
  assert.equal(fixture.steps[4]!.expected.dark, true);
  assert.equal(fixture.steps[5]!.expected.problem, "Unknown control 99");

  // Run the fixture's store-read ask (load:1 -> memo.txt) through the browser host's store adapter.
  const map = new Map<string, string>([["osprey-native:store:memo.txt", "from-store"]]);
  const globals = globalThis as { localStorage?: Storage };
  const prior = globals.localStorage;
  globals.localStorage = {
    get length() { return map.size; },
    clear: () => { map.clear(); },
    getItem: (k: string) => map.get(k) ?? null,
    key: (i: number) => [...map.keys()][i] ?? null,
    removeItem: (k: string) => { map.delete(k); },
    setItem: (k: string, v: string) => { map.set(k, v); },
  };
  try {
    const fields = [
      { field: 1, number: 0, text: "memo.txt" },
      { field: 2, number: 100, text: "" },
      { field: 3, number: 0, text: "memo" },
    ];
    const ask = {
      kind: "store-read",
      fields,
      text: (at: number) => fields.find((f) => f.field === at)?.text ?? "",
      texts: (at: number) => fields.filter((f) => f.field === at).map((f) => f.text),
      number: (at: number) => fields.find((f) => f.field === at)?.number ?? 0,
    } as unknown as Parameters<typeof stored>[0];
    const done = await stored(ask, new Map());
    assert.deepEqual(done, { detail: "", slices: [{ key: "memo", text: "from-store" }] });
  } finally {
    if (prior === undefined) delete globals.localStorage;
    else globals.localStorage = prior;
  }
});
