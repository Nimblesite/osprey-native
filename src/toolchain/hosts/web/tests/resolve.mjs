// The host's sources are TypeScript that esbuild bundles: imports name no extension, or `.js`, and
// the shared webview client uses syntax Node's type stripping refuses. The tests run them straight
// from source, so a specifier that names no file is retried as its `.ts` file, and the shared client's
// `.ts` files are transpiled by esbuild; the host's own sources Node strips itself, so coverage
// counts their lines exactly.
// Registered with `node --import ./tests/resolve.mjs`.
import { register } from "node:module";

register(new URL("./hooks.mjs", import.meta.url));
