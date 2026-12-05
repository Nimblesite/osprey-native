// Browser `store-read`, `store-write`, `store-list` and `store-delete` capabilities ([UI-EFFECTS],
// [NATIVE-HOSTS-FAMILY]): round-trip persistence, prefix isolation, traversal refusals, UTF-8 byte
// limits, missing slices/entries and unavailable storage.

import test from "node:test";
import assert from "node:assert/strict";
import { isStore, stored } from "../src/store.ts";
import { memoryStorage, numField, storeAsk, textField, withStorage } from "./storage.ts";

function runStore(kind: string, fields: Parameters<typeof storeAsk>[1], slices: Map<string, string>) {
  return stored(storeAsk(kind, fields), slices);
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
    for (const [name, slice] of [["./notes/first.txt", "a"], ["notes/sub/deep.json", "b"], ["notes/alpha.txt", "empty"]] as const) {
      assert.deepEqual(await runStore("store-write", [textField(1, name), textField(2, slice)], slices), { detail: "" });
    }

    assert.equal(bag.getItem("osprey-native:store:notes/first.txt"), "héllo");
    assert.equal(bag.getItem("other-app-token"), "secret");

    // UTF-8 byte length: "héllo" is 6 bytes (5 chars).
    const readOk = await runStore("store-read", [textField(1, "notes/first.txt"), numField(2, 6), textField(3, "out")], slices);
    assert.deepEqual(readOk, { detail: "", slices: [{ key: "out", text: "héllo" }] });
    await assert.rejects(
      runStore("store-read", [textField(1, "notes/first.txt"), numField(2, 5), textField(3, "out")], slices),
      /exceeds limit 5/,
    );

    // List returns immediate children sorted lexicographically, never leaking non-prefixed keys.
    const listed = await runStore("store-list", [textField(1, "notes")], slices);
    assert.deepEqual(JSON.parse(listed.detail), ["alpha.txt", "first.txt", "sub"]);
    const emptyFolder = await runStore("store-list", [textField(1, "nothing-here")], slices);
    assert.deepEqual(JSON.parse(emptyFolder.detail), []);

    // Delete removes the entry and a second delete or read fails explicitly.
    assert.deepEqual(await runStore("store-delete", [textField(1, "notes/first.txt")], slices), { detail: "" });
    await assert.rejects(runStore("store-delete", [textField(1, "notes/first.txt")], slices), /no such store entry notes\/first\.txt/);
    await assert.rejects(
      runStore("store-read", [textField(1, "notes/first.txt"), numField(2, 64), textField(3, "out")], slices),
      /no such store entry notes\/first\.txt/,
    );
  });
});

test("store refuses traversal paths, missing arguments, missing slices and unavailable storage", async () => {
  const slices = new Map<string, string>([["s", "ok"]]);
  await withStorage(undefined, async () => {
    await assert.rejects(runStore("store-read", [], slices), /browser storage is unavailable/);
  });

  await withStorage(memoryStorage(), async () => {
    for (const bad of ["/", "/etc/passwd", "a\\b", "a\0b", ".", "./.", "..", "a/../b", "a//b", "a/"]) {
      await assert.rejects(
        runStore("store-write", [textField(1, bad), textField(2, "s")], slices),
        /invalid store entry/,
        bad,
      );
    }
    const invalidCases: [string, Parameters<typeof storeAsk>[1], RegExp][] = [
      ["store-write", [textField(1, "ok.txt"), textField(2, "missing")], /store-write slice is missing/],
      ["store-read", [textField(1, "")], /store-read has no valid name/],
      ["store-read", [textField(1, "ok.txt"), textField(3, "out")], /store-read has no valid limit/],
      ["store-read", [textField(1, "ok.txt"), numField(2, -1), textField(3, "out")], /store-read has no valid limit/],
      ["store-read", [textField(1, "ok.txt"), numField(2, 8)], /store-read has no valid slice/],
    ];
    for (const [kind, fields, pattern] of invalidCases) {
      await assert.rejects(runStore(kind, fields, slices), pattern);
    }
  });
});
