// Shared localStorage and store-ask fixtures for browser host tests ([UI-EFFECTS]).

import type { stored } from "../src/store.ts";

export interface Field {
  field: number;
  number: number;
  text: string;
}

export function textField(field: number, text: string): Field {
  return { field, number: 0, text };
}

export function numField(field: number, number: number): Field {
  return { field, number, text: "" };
}

export function storeAsk(kind: string, fields: Field[]) {
  return {
    kind,
    fields,
    text: (at: number) => fields.find((item) => item.field === at)?.text ?? "",
    texts: (at: number) => fields.filter((item) => item.field === at).map((item) => item.text),
    number: (at: number) => fields.find((item) => item.field === at)?.number ?? 0,
  } as unknown as Parameters<typeof stored>[0];
}

export function memoryStorage(initial: Record<string, string> = {}): Storage {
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

export async function withStorage<T>(bag: Storage | undefined, run: () => Promise<T>): Promise<T> {
  const globals = globalThis as { localStorage?: Storage };
  const prior = globals.localStorage;
  if (bag === undefined) delete globals.localStorage;
  else globals.localStorage = bag;
  try {
    return await run();
  } finally {
    if (prior === undefined) delete globals.localStorage;
    else globals.localStorage = prior;
  }
}
