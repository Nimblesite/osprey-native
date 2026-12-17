# The browser host

This host runs any [Osprey Native](../../../osprey/packages/native/README.md) application in a web browser ([NATIVE-HOSTS-FAMILY](https://github.com/Nimblesite/osprey-native/blob/main/docs/specs/applications/0047-OspreyNativeHosts.md)). The application is compiled to WebAssembly and runs on the page. Each frame it writes is drawn as HTML, and each control sends a typed event back. Nothing here names an application. Coverage: [Web column](../../../osprey/packages/native/COVERAGE.md) ([NATIVE-HOSTS-COVERAGE]).

```sh
node src/toolchain/hosts/web/scripts/build.mjs --app <application folder> --title <title> --out <folder> \
    [--argument <launch argument>]
node src/toolchain/hosts/web/scripts/serve.mjs --root <folder> --port <port>
```

The build compiles the application with `--target=wasm32` and writes `index.html`, `host.js` (the host with the application inlined) and `host.css` to `--out`. Serve that folder from any web server; `serve.mjs` serves it on this machine. They are build output, never committed. The application gets the page's origin as its first launch argument; `--argument` names another, such as the API server [Talon Bank](https://github.com/Nimblesite/osprey-native/blob/main/src/osprey/examples/talon/README.md) calls.

## How it works

| File | Role |
| --- | --- |
| [`src/main.ts`](src/main.ts) | Loads the bridge, then the webview client the VS Code panel uses |
| [`src/bridge.ts`](src/bridge.ts) | Answers the client's messages on the page: `ready` opens the application with the page's origin as its first launch argument |
| [`src/session.ts`](src/session.ts) | Runs the instance one call at a time through the shared session loop and draws each frame with the shared renderer |
| [`src/files.ts`](src/files.ts) | The `choose-file` capability over the browser's file chooser and `save-file` via a blob download |
| [`src/host_call.ts`](src/host_call.ts) | The `host-call` capability in the `browser` namespace (`open-url` for HTTPS URLs and `clipboard` read/write) |
| [`src/address.ts`](src/address.ts) | The page's own address, for an application with many pages: `address` tells it, `visit` moves to another on the same site as one step of history, and `visited` answers once back or forward has moved it |
| [`src/http.ts`](src/http.ts) | The `http` capability over `fetch` with `cancel` (`AbortController`) support, a deadline and a response limit |
| [`src/store.ts`](src/store.ts) | The four `store-*` capabilities (`store-read`, `store-write`, `store-list`, `store-delete`) over prefix-isolated `localStorage` |
| [`src/wasi.ts`](src/wasi.ts) | The WASI imports the application needs: the clock, random bytes and the console |

The boundary calls, the session loop, the renderer and the webview client live in [`vscode-extension/client/src/osprey-ui`](https://github.com/Nimblesite/osprey/tree/main/src/toolchain/vscode-extension/client/src/osprey-ui) and are shared with the VS Code panel ([`instance.ts`](https://github.com/Nimblesite/osprey/blob/main/src/toolchain/vscode-extension/client/src/osprey-ui/instance.ts) holds the boundary calls). This host adds only the browser's WASI, its `fetch` and the page. It draws screens without the Osprey lockup the VS Code panel shows.

The host answers `http`, `cancel`, `host-call` (`browser`: `open-url`, `clipboard`, `address`, `visit`, `visited`, `frame`, `scrolled`), `choose-file`, `save-file` and the four `store-*` capabilities. Any other capability completes with an error naming it, so an application that needs processes or native folder pickers says so on the page instead of failing silently.
