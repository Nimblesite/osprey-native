// Builds an Osprey Native application for the browser ([NATIVE-HOSTS-FAMILY]): the application is
// compiled to wasm32 and inlined into one script beside the shared renderer, its stylesheet and a
// page, all static files any web server can serve (serve.mjs does, on this machine).
//   node scripts/build.mjs --app <folder> --title <title> --out <folder> [--argument <launch argument>]
//   node scripts/build.mjs --kit <folder>
// `--ferroui <folder>` has FerroUI paint the application ([SHADCN-GALLERY-FERROUI]): <folder> is the site
// `make _ferroui-page` builds, copied beside the application's own module.
// `--kit` writes the host with no application ([NATIVE-KIT-WEB]): `__OSPREY_APP_WASM__` stands where
// an application's WebAssembly goes, `__OSPREY_TITLE__` where its name goes and `__OSPREY_FACES__`
// where its bundled typefaces go, and `osprey-native` fills them in for each project, so a developer
// needs no Node.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "../../../../..");
const extension = path.resolve(repo, "src/toolchain/vscode-extension");

function option(name, fallback) {
  const at = process.argv.indexOf(name);
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1];
  if (fallback === undefined) throw new Error(`build.mjs needs ${name}`);
  return fallback;
}

function compiled(app, out, optimised) {
  const wasm = path.join(out, "app.wasm");
  const compiler = process.env.OSPREY_BIN ?? path.join(repo, "target/release/osprey");
  execFileSync(compiler, [app, "--compile", "--target=wasm32", "--quiet", "--no-warnings", "-o", wasm], { stdio: "inherit" });
  // A browser refuses to start a module over 8 MB on its main thread (Nimblesite/osprey#668), and the compiler's output is
  // unoptimised: for the FerroUI gallery, binaryen's `wasm-opt` halves it, and must be on the PATH.
  if (optimised) execFileSync("wasm-opt", ["-Oz", "--detect-features", wasm, "-o", wasm], { stdio: "inherit" });
  return readFileSync(wasm).toString("base64");
}

// Node's `fs` is the Codicon loader's alone, and the page takes its styles prebuilt.
const noFs = { name: "no-fs", setup(on) {
  on.onResolve({ filter: /^fs$/ }, () => ({ path: "fs", namespace: "no-fs" }));
  on.onLoad({ filter: /.*/, namespace: "no-fs" }, () => ({ contents: "export const readFileSync = () => { throw new Error('no files in the browser'); };" }));
} };

async function styles(out) {
  const script = path.join(out, "styles.cjs");
  await build({ entryPoints: [path.join(here, "styles.ts")], bundle: true, platform: "node", format: "cjs", outfile: script, logLevel: "warning" });
  return execFileSync(process.execPath, [script], { env: { ...process.env, NODE_PATH: path.join(extension, "node_modules") }, maxBuffer: 1 << 26 }).toString();
}

async function script(wasm) {
  const result = await build({ entryPoints: [path.join(here, "../src/main.ts")], bundle: true, format: "iife", target: "es2022",
    minify: true, write: false, plugins: [noFs], define: { OSPREY_APP_WASM: JSON.stringify(wasm) }, logLevel: "warning" });
  return result.outputFiles[0].text;
}

// FerroUI fills the element its canvas is in.
// FerroUI rings the focused control itself, so the view is ringed only while none has the focus (WCAG 2.4.7).
const PAGE_STYLE = "#osprey-root{position:relative;inline-size:100%;block-size:100dvh}#osprey-root[aria-activedescendant]:focus-visible{outline:none}";

// FerroUI's module and what it needs, as its own build names them. The module is Brotli, which GitHub Pages does not
// negotiate: a browser that cannot decode it fetches the decoder.
const FERROUI = ["ferroui_osprey_page.wasm.br", "ferroui-osprey-page.js", "ferroui.js", "ferroui-loader.js", "storage.js",
  "ferroui-brotli.js", "ferroui-brotli.wasm", "ferroui-brotli.LICENSE.txt"];

async function ferroui(from, out) {
  for (const file of FERROUI) copyFileSync(path.join(from, file), path.join(out, file));
  // FerroUI's loader looks beside the page for what is beside the loader; a page may be in any folder.
  const loader = readFileSync(path.join(from, "ferroui-loader.js"), "utf8");
  const beside = loader.replace("new URL(address, globalThis.document.baseURI)", "new URL(address, import.meta.url)");
  if (beside === loader) throw new Error("FerroUI's loader no longer resolves addresses as build.mjs expects");
  writeFileSync(path.join(out, "ferroui-loader.js"), beside);
  const marker = /<meta name="ferroui-wasm-encoding" content='([^']+)'>/.exec(readFileSync(path.join(from, "index.html"), "utf8"));
  if (marker === null) throw new Error(`${from} was not built with --brotli`);
  await build({ entryPoints: [path.join(here, "../src/ferroui.ts")], bundle: true, format: "esm", target: "es2022",
    minify: true, outfile: path.join(out, "host.js"), plugins: [noFs], define: { FERROUI_ENCODING: marker[1] }, logLevel: "warning" });
  // What a site that embeds the application publishes, side by side in one folder.
  writeFileSync(path.join(out, "assets.json"), JSON.stringify(["app.wasm", "canvas.css", "host.js", ...FERROUI]));
}

// [UI-COMPONENTS-FRAMED] The typefaces an application bundles in assets/fonts travel inside its
// stylesheet, each named by its file, so a frame's `frameFont = "Inter"` draws fonts/Inter.ttf.
function faces(app) {
  const folder = path.join(app, "assets", "fonts");
  if (!existsSync(folder)) return "";
  return readdirSync(folder).filter((name) => /^[A-Z][A-Za-z0-9-]{0,63}\.(ttf|otf)$/.test(name)).sort().map((name) => {
    const [family, kind] = name.split(".");
    const data = readFileSync(path.join(folder, name)).toString("base64");
    return `@font-face{font-family:"${family}";src:url(data:font/${kind};base64,${data}) format("${kind === "otf" ? "opentype" : "truetype"}");font-weight:100 900;font-display:block}`;
  }).join("");
}

// The `<html>` attribute that hands the application its first launch argument (bridge.ts reads it;
// without one the application gets the page's own origin).
function launched(argument) {
  return argument === "" ? "" : ` data-osprey-argument="${argument.replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;")}"`;
}

function page(title, argument) {
  return `<!doctype html><html lang="en"${launched(argument)}><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>${title}</title><link rel="stylesheet" href="host.css"><script defer src="host.js"></script></head><body><div class="osp-shell"><div id="osprey-diagnostics" hidden></div><div id="osprey-runtime-status" role="status" hidden>Updating · previous results shown</div><div id="osprey-root"><div class="osp-loading"><span class="osp-spinner" aria-hidden="true"></span><p>Loading ${title}…</p></div></div></div></body></html>`;
}

const kit = option("--kit", "");
const app = kit === "" ? path.resolve(option("--app")) : "";
const out = path.resolve(kit === "" ? option("--out") : kit);
const title = kit === "" ? option("--title", "Osprey") : "__OSPREY_TITLE__";
mkdirSync(out, { recursive: true });
execFileSync(process.execPath, [path.join(extension, "scripts/generate-native-abi.mjs")], { stdio: "inherit" });
const canvasStyle = readFileSync(path.join(here, "../src/canvas.css"), "utf8");
const painter = option("--ferroui", "");
const wasm = kit === "" ? compiled(app, out, painter !== "") : "__OSPREY_APP_WASM__";
let files = { page: page(title, option("--argument", "")) };
if (painter === "") {
  files = { ...files, style: (kit === "" ? faces(app) : "__OSPREY_FACES__") + await styles(out) + canvasStyle };
  writeFileSync(path.join(out, "host.js"), await script(wasm));
} else {
  files = { page: files.page.replace("<script defer", '<script type="module"'), style: `body{margin:0}${PAGE_STYLE}` };
  await ferroui(path.resolve(painter), out);
}
writeFileSync(path.join(out, "index.html"), files.page);
writeFileSync(path.join(out, "host.css"), files.style);
if (kit === "") writeFileSync(path.join(out, "canvas.css"), painter === "" ? canvasStyle : PAGE_STYLE);
console.log(`[web] ${title}: ${out}`);
