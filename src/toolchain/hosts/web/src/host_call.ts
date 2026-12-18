// The `host-call` capability in the browser ([UI-EFFECTS]): the `browser` namespace answers
// `open-url` (HTTPS only, with `noopener,noreferrer`) and `clipboard` (read/write via the Async
// Clipboard API), the page's own address (address.ts), the display's next frame (frame.ts) and how far the page is scrolled (scrolled.ts). Every unknown namespace, unknown operation, or non-HTTPS URL is refused.

import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";
import { address, visit, visited } from "./address";
import { frame } from "./frame";
import { scrolled } from "./scrolled";

interface ClipboardApi {
  readText(): Promise<string>;
  writeText(text: string): Promise<void>;
}

function openUrl(ask: Ask): Completion {
  const address = ask.pairs(3)[0]?.name ?? "";
  if (address === "") throw new Error("open-url has no valid url");
  let url: URL;
  try {
    url = new URL(address);
  } catch {
    throw new Error("open-url has no valid url");
  }
  if (url.protocol !== "https:") throw new Error("Only https URLs open");
  // The call completes when dispatched. A successful noopener open also returns null.
  window.open(url.href, "_blank", "noopener,noreferrer");
  return { detail: "{}" };
}

async function clipboardCall(ask: Ask): Promise<Completion> {
  const api = (globalThis as { navigator?: { clipboard?: ClipboardApi } }).navigator?.clipboard;
  if (api === undefined) throw new Error("browser clipboard is unavailable");
  const words = ask.pairs(3)[0]?.name ?? "";
  if (words === "") {
    const text = await api.readText();
    return { detail: JSON.stringify({ text }) };
  }
  await api.writeText(words);
  return { detail: "{}" };
}

/** Perform one `host-call` ask in the `browser` namespace; `signal` ends one that waits. */
export async function hostCalled(ask: Ask, signal: AbortSignal): Promise<Completion> {
  const space = ask.text(1);
  if (space !== "browser") throw new Error(`This host answers no ${space} host-calls`);
  const operation = ask.text(2);
  if (operation === "open-url") return openUrl(ask);
  if (operation === "clipboard") return clipboardCall(ask);
  const [destination, viewport] = ask.pairs(3);
  const target = destination?.name ?? "";
  if (operation === "address") return address();
  if (operation === "visit") return visit(target);
  if (operation === "visited") return visited(target, signal, destination?.value);
  if (operation === "frame") return frame(signal);
  if (operation === "scrolled") return scrolled(target, destination?.value ?? "", viewport?.value ?? "", signal);
  throw new Error(`This host answers no ${operation} host-call`);
}
