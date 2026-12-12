// The `host-call` capability in the browser ([UI-EFFECTS]): the `browser` namespace answers
// `open-url` (HTTPS only, with `noopener,noreferrer`) and `clipboard` (read/write via the Async
// Clipboard API). Every unknown namespace, unknown operation, or non-HTTPS URL is refused.

import type { Ask, Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

interface ClipboardApi {
  readText(): Promise<string>;
  writeText(text: string): Promise<void>;
}

function openUrl(ask: Ask): Completion {
  const address = ask.pairs(3)[0]?.name ?? "";
  if (address === "") throw new Failure("open-url has no valid url");
  let url: URL;
  try {
    url = new URL(address);
  } catch {
    throw new Failure("open-url has no valid url");
  }
  if (url.protocol !== "https:") throw new Failure("Only https URLs open");
  if (window.open(url.href, "_blank", "noopener,noreferrer") === null) {
    throw new Failure(`Could not open ${address}`);
  }
  return { detail: "{}" };
}

async function clipboardCall(ask: Ask): Promise<Completion> {
  const api = (globalThis as { navigator?: { clipboard?: ClipboardApi } }).navigator?.clipboard;
  if (api === undefined) throw new Failure("browser clipboard is unavailable");
  const words = ask.pairs(3)[0]?.name ?? "";
  if (words === "") {
    const text = await api.readText();
    return { detail: JSON.stringify({ text }) };
  }
  await api.writeText(words);
  return { detail: "{}" };
}

/** Perform one `host-call` ask in the `browser` namespace. */
export async function hostCalled(ask: Ask): Promise<Completion> {
  const space = ask.text(1);
  if (space !== "browser") throw new Failure(`This host answers no ${space} host-calls`);
  const operation = ask.text(2);
  if (operation === "open-url") return openUrl(ask);
  if (operation === "clipboard") return clipboardCall(ask);
  throw new Failure(`This host answers no ${operation} host-call`);
}
