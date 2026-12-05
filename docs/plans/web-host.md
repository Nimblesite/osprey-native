# Plan: shared web renderer and browser host [NATIVE-HOSTS-FAMILY]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md). The browser's shared-memory boundary is in [shm-browser](shm-browser.md). Index: [plans](README.md).

- [ ] Extract `osprey-ui` (`protocol.ts`, `render.ts`, `styles.ts`, `theme.ts`, `icons.ts`, `session.ts`, `wasi.ts`) from `src/toolchain/vscode-extension/client/src/osprey-ui` into `packages/web` as an npm package; `capabilities.ts` and the webview plumbing stay in the extension. Check: `vscode-extension` still builds and its renderer suite is green.
- [ ] Browser host (`src/toolchain/hosts/web`, which answers `http` only today): run the WASM module in a worker and answer the file and store capabilities that exist in browser APIs. Check: `src/toolchain/hosts/web/test` covers each.
- [ ] Run the probe application in a browser tab and pass the conformance set.
