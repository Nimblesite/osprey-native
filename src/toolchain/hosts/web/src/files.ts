// The `choose-file` capability in the browser ([UI-EFFECTS]): the person picks a file with the
// page's own file chooser. A browser shows no paths, so the completion is the file's name, or ""
// when the chooser is cancelled, and the file's bytes land base64-encoded in the slice it named.

import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

const MOST_BYTES = 1 << 30;
const CHUNK = 0x8000;

function required(ask: Ask, field: number, name: string): string {
  const value = ask.text(field);
  if (value === "") throw new Failure(`${ask.kind} has no valid ${name}`);
  return value;
}

function limitOf(ask: Ask, field: number, most: number): number {
  const value = ask.number(field);
  if (!ask.fields.some((item) => item.field === field) || value <= 0 || value > most) {
    throw new Failure(`${ask.kind} has no valid limit between 1 and ${most}`);
  }
  return value;
}

function picked(types: readonly string[]): Promise<File | undefined> {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = types.map((type) => `.${type}`).join(",");
  return new Promise((resolve) => {
    input.addEventListener("change", () => resolve(input.files?.[0]));
    input.addEventListener("cancel", () => resolve(undefined));
    input.click();
  });
}

function base64(bytes: Uint8Array): string {
  let binary = "";
  for (let at = 0; at < bytes.length; at += CHUNK) binary += String.fromCharCode(...bytes.subarray(at, at + CHUNK));
  return btoa(binary);
}

/** Let the person choose one file of `types`; its bytes, at most the request's limit, fill its slice. */
export async function chosen(ask: Ask): Promise<Completion> {
  const limit = limitOf(ask, 2, MOST_BYTES);
  const slice = required(ask, 3, "slice");
  const types = ask.texts(1);
  if (types.length === 0 || types.length > 64 || !types.every((type) => /^[a-z0-9][a-z0-9_-]*$/i.test(type))) throw new Failure("choose-file has no valid file extension filter");
  const file = await picked(types);
  if (file === undefined) return { detail: "" };
  if (file.size > limit) throw new Failure(`${file.name} is ${file.size} bytes, over the ${limit} byte limit`);
  return { detail: file.name, slices: [{ key: slice, text: base64(new Uint8Array(await file.arrayBuffer())) }] };
}

function safeFilename(name: string): string {
  if (name === "." || name === ".." || name.includes("/") || name.includes("\\") || name.includes("\0")) {
    throw new Failure(`save-file has no valid name`);
  }
  return name;
}

/** Trigger a browser download of the staged slice under `name` ([UI-EFFECTS]). */
export async function saved(ask: Ask, slices: ReadonlyMap<string, string>): Promise<Completion> {
  const name = safeFilename(required(ask, 1, "name"));
  const text = slices.get(required(ask, 2, "slice"));
  if (text === undefined) throw new Failure("save-file slice is missing");
  const url = URL.createObjectURL(new Blob([text], { type: "application/octet-stream" }));
  try {
    const anchor = document.createElement("a");
    anchor.download = name;
    anchor.href = url;
    anchor.click();
  } finally {
    URL.revokeObjectURL(url);
  }
  return { detail: name };
}
