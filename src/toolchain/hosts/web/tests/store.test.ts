// Browser `store-read`, `store-write`, `store-list` and `store-delete` capabilities ([UI-EFFECTS],
// [NATIVE-HOSTS-FAMILY]): round-trip persistence, prefix isolation, traversal refusals, UTF-8 byte
// limits, missing slices/entries and unavailable storage.

import test from "node:test";
import assert from "node:assert/strict";
import { isStore, stored } from "../src/store.ts";

interface Field { field: number; number: number; text: string }

function ask(kind: string, fields: Field[]) {
  return {
    kind,
    fields,
    text: (at: number) => fields.find((item) => item.field === at)?.text ?? "",
    texts: (at: number) => fields.filter((item) => item.field === at).map((item) => item.text),
    number: (at: number) => fields.find((item) => item.field === at)?.number ?? 0,
  } as unknown as Parameters<typeof stored>[0];
}

function memoryStorage(initial: Record<string, string> = {}): Storage {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    get length() { return map.size; },
    clear: () => { map.clear(); },
    getItem: (key: string) => map.get(key) ?? null,
    key: (index: number) => [...map.keys()][index] ?? null,
    removeItem: (key: string) => { map.delete(key); },
    setItem: (key: string, value: string) => { map.set(key, value); },
  };
}

async function withStorage<T>(bag: Storage | undefined, run: () => Promise<T>): Promise<T> {
  const globals = globalThis as { localStorage?: Storage };
  const prior = globals.localStorage;
  if (bag === undefined) delete globals.localStorage;
  else globals.localStorage = bag;
  try { return await run(); } finally {
    if (prior === undefined) delete globals.localStorage;
    else globals.localStorage = prior;
  }
}

test("isStore recognises only the four store capabilities", () => {
  for (const kind of ["store-read", "store-write", "store-list", "store-delete"]) assert.equal(isStore(kind), true, kind);
  for (const kind of ["http", "choose-file", "reveal", "store", ""]) assert.equal(isStore(kind), false, kind);
});

test("store write, read, list and delete round-trip under an isolated key prefix", async () => {
  const bag = memoryStorage({ "other-app-token": "secret", "osprey-native:store:notes/": "ignored-empty" });
  const slices = new Map<string, string>([
    ["a", "héllo"],
    ["b", '{"count":2}'],
    ["empty", ""],
  ]);
  await withStorage(bag, async () => {
    assert.deepEqual(await stored(ask("store-write", [{ field: 1, number: 0, text: "./notes/first.txt" }, { field: 2, number: 0, text: "a" }]), slices), { detail: "" });
    assert.deepEqual(await stored(ask("store-write", [{ field: 1, number: 0, text: "notes/sub/deep.json" }, { field: 2, number: 0, text: "b" }]), slices), { detail: "" });
    assert.deepEqual(await stored(ask("store-write", [{ field: 1, number: 0, text: "notes/alpha.txt" }, { field: 2, number: 0, text: "empty" }]), slices), { detail: "" });

    assert.equal(bag.getItem("osprey-native:store:notes/first.txt"), "héllo");
    assert.equal(bag.getItem("other-app-token"), "secret");

    // UTF-8 byte length: "héllo" is 6 bytes (5 chars).
    const readOk = await stored(ask("store-read", [{ field: 1, number: 0, text: "notes/first.txt" }, { field: 2, number: 6, text: "" }, { field: 3, number: 0, text: "out" }]), slices);
    assert.deepEqual(readOk, { detail: "", slices: [{ key: "out", text: "héllo" }] });
    await assert.rejects(
      stored(ask("store-read", [{ field: 1, number: 0, text: "notes/first.txt" }, { field: 2, number: 5, text: "" }, { field: 3, number: 0, text: "out" }]), slices),
      /exceeds limit 5/,
    );

    // List returns immediate children sorted lexicographically, never leaking non-prefixed keys.
    const listed = await stored(ask("store-list", [{ field: 1, number: 0, text: "notes" }]), slices);
    assert.deepEqual(JSON.parse(listed.detail), ["alpha.txt", "first.txt", "sub"]);
    const emptyFolder = await stored(ask("store-list", [{ field: 1, number: 0, text: "nothing-here" }]), slices);
    assert.deepEqual(JSON.parse(emptyFolder.detail), []);

    // Delete removes the entry and a second delete or read fails explicitly.
    assert.deepEqual(await stored(ask("store-delete", [{ field: 1, number: 0, text: "notes/first.txt" }]), slices), { detail: "" });
    await assert.rejects(stored(ask("store-delete", [{ field: 1, number: 0, text: "notes/first.txt" }]), slices), /no such store entry notes\/first\.txt/);
    await assert.rejects(
      stored(ask("store-read", [{ field: 1, number: 0, text: "notes/first.txt" }, { field: 2, number: 64, text: "" }, { field: 3, number: 0, text: "out" }]), slices),
      /no such store entry notes\/first\.txt/,
    );
  });
});

test("store refuses traversal paths, missing arguments, missing slices and unavailable storage", async () => {
  const slices = new Map<string, string>([["s", "ok"]]);
  await withStorage(undefined, async () => {
    await assert.rejects(stored(ask("store-read", []), slices), /browser storage is unavailable/);
  });

  await withStorage(memoryStorage(), async () => {
    for (const bad of ["/", "/etc/passwd", "a\\b", "a\0b", ".", "./.", "..", "a/../b", "a//b", "a/"]) {
      await assert.rejects(
        stored(ask("store-write", [{ field: 1, number: 0, text: bad }, { field: 2, number: 0, text: "s" }]), slices),
        /invalid store entry/,
        bad,
      );
    }
    await assert.rejects(stored(ask("store-write", [{ field: 1, number: 0, text: "ok.txt" }, { field: 2, number: 0, text: "missing" }]), slices), /store-write slice is missing/);
    await assert.rejects(stored(ask("store-read", [{ field: 1, number: 0, text: "" }]), slices), /store-read has no valid name/);
    await assert.rejects(stored(ask("store-read", [{ field: 1, number: 0, text: "ok.txt" }, { field: 3, number: 0, text: "out" }]), slices), /store-read has no valid limit/);
    await assert.rejects(stored(ask("store-read", [{ field: 1, number: 0, text: "ok.txt" }, { field: 2, number: -1, text: "" }, { field: 3, number: 0, text: "out" }]), slices), /store-read has no valid limit/);
    await assert.rejects(stored(ask("store-read", [{ field: 1, number: 0, text: "ok.txt" }, { field: 2, number: 8, text: "" }]), slices), /store-read has no valid slice/);
  });
});
