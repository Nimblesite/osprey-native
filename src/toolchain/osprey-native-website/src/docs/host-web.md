---
layout: layouts/docs.njk
title: "Web: the browser host"
lead: "Any Osprey Native application, compiled to WebAssembly and run on the page: each frame drawn as HTML with Codicons, each control sending a typed event back, over the same shared session loop the VS Code panel uses."
section: "Hosts & Shipping"
prevUrl: /docs/host-android/
prevTitle: "Android views"
nextUrl: /docs/self-tests-and-goldens/
nextTitle: "Self-tests and goldens"
permalink: /docs/host-web/
---

The browser host runs any Osprey Native application in a web browser. The application is compiled to WebAssembly and runs on the page. Each frame it writes is drawn as HTML, and each control sends a typed event back. Nothing in the host names an application.

## Build and serve

```sh
node src/toolchain/hosts/web/scripts/build.mjs --app <application folder> --title <title> --out <folder> \
    [--argument <launch argument>]
node src/toolchain/hosts/web/scripts/serve.mjs --root <folder> --port <port>
```

The build compiles the application with `--target=wasm32` and writes three static files to `--out`: `index.html`, `host.js` (the host with the application inlined) and `host.css`. Serve that folder from any web server; `serve.mjs` serves it on this machine. They are build output, never committed.

```sh
node src/toolchain/hosts/web/scripts/build.mjs --app my-app --title "My App" --out target/web
# [web] My App: /repo/target/web

node src/toolchain/hosts/web/scripts/serve.mjs --root target/web --port 8080
# [web] serving /repo/target/web on http://127.0.0.1:8080
```

The application gets the page's origin as its first launch argument. `--argument` names another, such as the API server Talon Bank calls; it lands in a `data-osprey-argument` attribute on the page's `<html>` element.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the build's three files in a folder beside a browser tab loading <code>http://127.0.0.1:8080</code>, the page still showing its loading spinner</figcaption></figure>

## How it works

| File | Role |
| --- | --- |
| `src/main.ts` | Loads the bridge, then the webview client the VS Code panel uses |
| `src/bridge.ts` | Answers the client's messages on the page: `ready` opens the application with the page's origin as its first launch argument |
| `src/session.ts` | Runs the instance one call at a time through the shared session loop and draws each frame with the shared renderer |
| `src/http.ts` | The `http` capability over `fetch`: HTTPS, or HTTP to the page's origin or this machine, with a deadline and a response limit |
| `src/files.ts` | The `choose-file` capability through the page's own file chooser |
| `src/store.ts` | The four `store-*` capabilities (`store-read`, `store-write`, `store-list`, `store-delete`) over prefix-isolated `localStorage` |
| `src/wasi.ts` | The WASI imports the application needs: the clock, random bytes and the console |

The boundary calls, the session loop, the renderer and the webview client live in ospreylang's extension, under `vscode-extension/client/src/osprey-ui`; `instance.ts` there holds the boundary calls. This host adds only the browser's WASI, its `fetch`, its file chooser and the page. It draws screens without the Osprey lockup the VS Code panel shows.

The whole entry is two imports, the bridge first so the client finds it when it loads:

```ts
// The web host's entry: the bridge first, so the shared webview client finds it when it loads.
import "./bridge";
import "../../../vscode-extension/client/src/osprey-ui/webview/main";
```

### Opening the application

The page stands in for the `acquireVsCodeApi` the webview client calls. When the client says `ready`, the host opens the application with the host facts a browser knows: the clock, the zone offset, the platform name `web`, no home folder, the page's appearance and the launch arguments.

```ts
const session: Promise<WorkspaceSession> = WebAssembly.compile(bytes(OSPREY_APP_WASM)).then(pageSession);
const dark = matchMedia("(prefers-color-scheme: dark)");

function opened(live: WorkspaceSession): void {
  const argument = document.documentElement.dataset.ospreyArgument ?? location.origin;
  void live.start({ now: Math.floor(Date.now() / 1000), offset: -new Date().getTimezoneOffset() * 60, platform: "web",
    home: "", dark: dark.matches, arguments: [argument] });
  dark.addEventListener("change", () => live.appearance(dark.matches));
}
```

A change of the page's color scheme reaches the application as an `appearance` event, so a theme resolves for the new look and no host code picks a colour. An `external` message whose URL starts with `https://` opens in a new tab; every other message is a typed host event for the session.

### One session, one call at a time

`pageSession` wires the WebAssembly module into the shared session loop. The runtime answers each boundary call at once and in order, and the slices a step wrote travel with the next call:

```ts
export function pageSession(module: WebAssembly.Module): WorkspaceSession {
  return createWorkspaceSession({
    runtime: runtime(module),
    send: (message) => window.postMessage(message, location.origin),
    execute: (ask, slices) => (ask.kind === "choose-file" ? chosen(ask) : isStore(ask.kind) ? stored(ask, slices) : fetched(ask)),
    draw: (frame, regions, slices) => renderWorkspace({ regions, slices, theme: frame.theme, brand: false, loadingText: "Loading…", resolveAsset }),
    report: (error) => console.error("Osprey Native application:", error),
  });
}

/** The page's media assets: data and blob URLs as the application gave them, anything else resolved against this page. */
function resolveAsset(source: string): string {
  return /^(data|blob):/i.test(source) ? source : new URL(source, location.href).href;
}
```

A frame's theme record is handed to the renderer as it arrived, so the page's colours are the application's tokens. A media source that is a data or blob URL is used as given; any other is resolved against the page, so a relative source loads from the page's own origin. An error the session reports goes to the console, prefixed with the application's name.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> DevTools' Network panel on a served page: <code>index.html</code>, <code>host.js</code> and <code>host.css</code>, each with <code>Cache-Control: no-store</code> and <code>X-Content-Type-Options: nosniff</code></figcaption></figure>

## What the build writes

`build.mjs` runs the compiler, inlines the module and bundles the host. It also runs ospreylang's `generate-native-abi.mjs` first, which generates the bridge's TypeScript for the shared client.

| Output | Contents |
| --- | --- |
| `index.html` | A page with a `#osprey-root` to draw into, a `#osprey-diagnostics` strip, a `#osprey-runtime-status` live region, and a loading spinner with the title until the first frame |
| `host.js` | The host and the application: the `wasm32` module as base64, defined into the script, and the host bundled as one classic script for `es2022` |
| `host.css` | The shared renderer's stylesheet with Codicons, plus a `@font-face` for every typeface the application bundles |

```html
<!doctype html><html lang="en" data-osprey-argument="https://api.example.test">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>My App</title><link rel="stylesheet" href="host.css"><script defer src="host.js"></script></head>
<body><div class="osp-shell"><div id="osprey-diagnostics" hidden></div>
<div id="osprey-runtime-status" role="status" hidden>Updating · previous results shown</div>
<div id="osprey-root"><div class="osp-loading"><span class="osp-spinner" aria-hidden="true"></span><p>Loading My App…</p></div></div></div></body></html>
```

The `<html>` attribute is how `--argument` reaches the application: `bridge.ts` reads it, and without one the application gets the page's own origin. The page takes its styles prebuilt, and the bundle replaces Node's `fs` with a module that throws, because the browser has none.

### Bundled typefaces

An application's `assets/fonts` folder travels inside its stylesheet. Each file named `Family.ttf` or `Family.otf` becomes a `@font-face` named by the file, so a frame's `frameFont = "Inter"` draws `fonts/Inter.ttf`:

```sh
my-app/assets/fonts/Inter.ttf      # @font-face{font-family:"Inter";src:url(data:font/ttf;base64,…)
my-app/assets/fonts/JetBrainsMono-Regular.otf
```

Names must start with a capital letter and use letters, digits and hyphens, up to 64 characters. The styles are inlined as data URLs, so one `host.css` carries the whole page.

## Serving

`serve.mjs` is for this machine only. It serves three extensions from the folder, `GET` only, and nothing outside it:

```ts
const TYPES = new Map([[".html", "text/html; charset=utf-8"], [".js", "application/javascript; charset=utf-8"], [".css", "text/css; charset=utf-8"]]);

function located(folder, url) {
  const name = decodeURIComponent(new URL(url, "http://localhost").pathname);
  const file = path.resolve(folder, `.${name === "/" ? "/index.html" : name}`);
  return file.startsWith(folder + path.sep) && TYPES.has(path.extname(file)) ? file : "";
}
```

Every answer carries `Cache-Control: no-store` and `X-Content-Type-Options: nosniff`; a path that leaves the folder or names another extension is a 404. The application's own server is a separate process it talks to over HTTP, reached through the `http` capability below.

## The WASI the application needs

The application needs no files, arguments or environment. wasi-libc still imports the clock, random bytes and the standard streams, so the host answers those and refuses the rest with `ENOSYS`:

| Import | Answers |
| --- | --- |
| `fd_write` | The text of the iovecs, to `console.debug` for stdout and stderr |
| `clock_time_get` | `Date.now()` in nanoseconds |
| `random_get` | `crypto.getRandomValues` |
| `proc_exit`, `sched_yield`, `fd_close`, `fd_seek`, `fd_fdstat_get` | Success, doing nothing |
| `args_sizes_get`, `environ_sizes_get` | No arguments and no environment |
| Anything else | `ENOSYS` (52) |

```ts
export const browserGuest: GuestHost = {
  imports: (memory) => {
    const known = calls(memory);
    return { wasi_snapshot_preview1: new Proxy(known, { get: (target, name: string) => target[name] ?? (() => ENOSYS) }) };
  },
  start: (instance) => {
    (instance.exports._start as () => void)();
    return 0;
  },
  random: (bytes) => { crypto.getRandomValues(bytes); },
};
```

## Capabilities

The host answers two capabilities. Any other completes with an error naming it, so an application that needs files or processes says so on the page instead of failing silently.

### http

HTTPS anywhere, or HTTP to the page's own origin or to this machine. No credentials, no cache, no redirects followed, a deadline and a response limit. The receipt carries the status; the body lands in the slice the request named.

```ts
function allowed(url: URL): boolean {
  const loopback = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
  return url.protocol === "https:" || url.origin === location.origin || (url.protocol === "http:" && loopback);
}

const response = await fetch(url, { method, headers, ...(body === "" ? {} : { body }), cache: "no-store",
  credentials: "omit", redirect: "manual", signal });
const text = await bounded(response, Math.max(ask.number(5), 0));
return { detail: JSON.stringify({ status: response.status, headers: [] }), slices: [{ key: ask.text(7), text }] };
```

The reply is read chunk by chunk and the stream is cancelled at the first byte past the limit, so an endless or oversized reply never holds more than the limit plus one chunk. The deadline combines `AbortSignal.timeout` with a per-ticket `AbortController`, so a `cancel` ask naming an in-flight ticket aborts its request immediately.

### host-call

The `browser` namespace answers `open-url` (HTTPS only, opening a tab with `noopener,noreferrer`) and `clipboard` (reading or writing through `navigator.clipboard`). Unknown namespaces, unknown operations, non-HTTPS URLs and unavailable clipboards complete with a typed error.

### choose-file

The person picks a file with the page's own chooser. A browser shows no paths, so the completion is the file's name, or `""` when the chooser is cancelled, and the file's bytes land base64-encoded in the slice the request named. The request's extension filter becomes the input's `accept` list, from one to 64 extensions; a file over the request's limit is refused before it is read.

```ts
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
```

<img src="/assets/images/web-bank.png" alt="Talon Bank running in Chromium via WebAssembly: an account list beside a transaction detail, drawn as HTML with Codicons" width="1440" height="960" loading="lazy">

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the page's diagnostic strip reading the refusal an application got for a <code>run</code> ask on the web host: an error naming the capability</figcaption></figure>

## Test it

The host is TypeScript `strict` with unchecked index access refused, and every warning is an error. `make _web-host` generates the ABI, installs, type-checks and runs its suites with no browser at all; they cover the WASI imports, the capabilities, the bridge, the session and the entry.

```sh
make _web-host
# which runs, in part:
node src/toolchain/vscode-extension/scripts/generate-native-abi.mjs
npm run lint --prefix src/toolchain/hosts/web
npm test --prefix src/toolchain/hosts/web
```

`npm test` runs under Node's test runner with coverage thresholds of 95 percent lines, branches and functions, and writes an lcov report for the coverage gate. The gate holds this host at 100 percent.

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> <code>build.mjs</code> writing three files, <code>serve.mjs</code> on <code>127.0.0.1</code>, Talon Bank loading its first frame from the spinner, a choice in the page's file chooser, and an <code>http</code> ask to a loopback API answered into a slice</figcaption></figure>

Next: [Self-tests and goldens →](/docs/self-tests-and-goldens/)
