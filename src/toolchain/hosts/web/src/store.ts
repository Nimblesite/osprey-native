// App-scoped persistent store capabilities in the browser ([UI-EFFECTS], [NATIVE-HOSTS-FAMILY]):
// `store-read`, `store-write`, `store-list` and `store-delete` over `localStorage`, confined under
// a dedicated key prefix so an application cannot inspect or overwrite other keys on this origin.

import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

const PREFIX = "osprey-native:store:";
const KINDS = new Set(["store-read", "store-write", "store-list", "store-delete"]);

/** Whether `kind` is one of the four store capabilities this module answers. */
export function isStore(kind: string): boolean {
  return KINDS.has(kind);
}

function storage(): Storage {
  const bag = (globalThis as { localStorage?: Storage }).localStorage;
  if (bag === undefined) throw new Failure("browser storage is unavailable");
  return bag;
}

function required(ask: Ask, field: number, name: string): string {
  const found = ask.fields.find((item) => item.field === field);
  if (found === undefined || found.text === "") throw new Failure(`${ask.kind} has no valid ${name}`);
  return found.text;
}

function limitOf(ask: Ask, field: number): number {
  const found = ask.fields.find((item) => item.field === field);
  if (found === undefined || !Number.isSafeInteger(found.number) || found.number < 0) {
    throw new Failure(`${ask.kind} has no valid limit`);
  }
  return found.number;
}

function entry(name: string): string {
  if (name === "" || name.startsWith("/") || name.includes("\\") || name.includes("\0")) {
    throw new Failure(`invalid store entry ${name}`);
  }
  const parts = name.split("/").filter((part) => part !== ".");
  if (parts.length === 0 || parts.some((part) => part === "" || part === "..")) {
    throw new Failure(`invalid store entry ${name}`);
  }
  return parts.join("/");
}

function read(ask: Ask, bag: Storage): Completion {
  const name = required(ask, 1, "name");
  const key = entry(name);
  const limit = limitOf(ask, 2);
  const slice = required(ask, 3, "slice");
  const value = bag.getItem(PREFIX + key);
  if (value === null) throw new Failure(`no such store entry ${name}`);
  if (new TextEncoder().encode(value).byteLength > limit) {
    throw new Failure(`store entry ${name} exceeds limit ${limit}`);
  }
  return { detail: "", slices: [{ key: slice, text: value }] };
}

function write(ask: Ask, slices: ReadonlyMap<string, string>, bag: Storage): Completion {
  const key = entry(required(ask, 1, "name"));
  const text = slices.get(required(ask, 2, "slice"));
  if (text === undefined) throw new Failure("store-write slice is missing");
  bag.setItem(PREFIX + key, text);
  return { detail: "" };
}

function list(ask: Ask, bag: Storage): Completion {
  const prefix = `${PREFIX}${entry(required(ask, 1, "folder"))}/`;
  const names = new Set<string>();
  for (let at = 0; at < bag.length; at += 1) {
    const key = bag.key(at);
    if (key !== null && key.startsWith(prefix)) {
      const child = key.slice(prefix.length).split("/")[0];
      if (child !== undefined && child !== "") names.add(child);
    }
  }
  return { detail: JSON.stringify([...names].sort()) };
}

function remove(ask: Ask, bag: Storage): Completion {
  const name = required(ask, 1, "name");
  const key = entry(name);
  if (bag.getItem(PREFIX + key) === null) throw new Failure(`no such store entry ${name}`);
  bag.removeItem(PREFIX + key);
  return { detail: "" };
}

/** Answer one `store-read`, `store-write`, `store-list` or `store-delete` ask in browser storage. */
export async function stored(ask: Ask, slices: ReadonlyMap<string, string>): Promise<Completion> {
  const bag = storage();
  switch (ask.kind) {
    case "store-read": return read(ask, bag);
    case "store-write": return write(ask, slices, bag);
    case "store-list": return list(ask, bag);
    default: return remove(ask, bag);
  }
}
