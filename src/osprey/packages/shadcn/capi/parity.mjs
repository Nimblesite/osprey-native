// Implements [DESIGN-CORE-VERIFY] [DESIGN-CORE-WASM] [DESIGN-CORE-CABI]:
// Runs the exact same request table (including `style`, `stateStyles` and `styleWith`) across
// Native Osprey, the compiled C library, and standalone wasm32 (under Node WASI and the web shim),
// failing on any byte difference.
import { spawn, spawnSync } from "node:child_process";

const [ospreyBin, batchDir, capiExe, wasmScript, wasmFile] = process.argv.slice(2);
if (!ospreyBin || !batchDir || !capiExe || !wasmScript || !wasmFile) {
  console.error("usage: node parity.mjs <osprey> <batch-project> <capi-exe> <wasm-test.mjs> <shadcn.wasm>");
  process.exit(2);
}

function runLines(cmd, args, input) {
  const res = spawnSync(cmd, args, { input, encoding: "utf8", maxBuffer: 128 * 1024 * 1024 });
  if (res.status !== 0) {
    console.error(`FAIL: ${cmd} ${args.join(" ")} exited ${res.status}\n${res.stderr}`);
    process.exit(1);
  }
  return res.stdout.trimEnd().split("\n");
}

function runLinesAsync(cmd, args, input) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, { stdio: ["pipe", "pipe", "pipe"] });
    const out = [];
    const err = [];
    child.stdout.on("data", (chunk) => out.push(chunk));
    child.stderr.on("data", (chunk) => err.push(chunk));
    child.on("close", (status) => {
      if (status !== 0) {
        console.error(`FAIL: ${cmd} ${args.join(" ")} exited ${status}\n${Buffer.concat(err).toString("utf8")}`);
        process.exit(1);
      }
      resolve(Buffer.concat(out).toString("utf8").trimEnd().split("\n"));
    });
    child.stdin.end(input);
  });
}

function propCombos(props) {
  let acc = [""];
  for (const p of props) {
    const next = [];
    for (const prefix of acc) {
      for (const v of p.values) {
        const kv = `${p.name}=${v}`;
        next.push(prefix ? `${prefix},${kv}` : kv);
      }
    }
    acc = next;
  }
  return acc;
}

// Discover every component, part, prop combination and state from the library itself.
const metaRaw = runLines(capiExe, ["--batch"], '{"op":"components"}\n')[0];
const meta = JSON.parse(metaRaw);
if (meta.version !== 1 || !Array.isArray(meta.ok)) {
  console.error(`FAIL: unexpected components envelope: ${metaRaw}`);
  process.exit(1);
}

// Build complete custom themes (flat string tokens and {light, dark} object tokens) for `styleWith` parity.
const neutralOklch = {
  background: ["oklch(1 0 0)", "oklch(0.145 0 0)"],
  foreground: ["oklch(0.145 0 0)", "oklch(0.985 0 0)"],
  card: ["oklch(1 0 0)", "oklch(0.205 0 0)"],
  "card-foreground": ["oklch(0.145 0 0)", "oklch(0.985 0 0)"],
  popover: ["oklch(1 0 0)", "oklch(0.205 0 0)"],
  "popover-foreground": ["oklch(0.145 0 0)", "oklch(0.985 0 0)"],
  primary: ["oklch(0.488 0.243 264.376)", "oklch(0.623 0.214 259.815)"],
  "primary-foreground": ["oklch(0.985 0 0)", "oklch(0.145 0 0)"],
  secondary: ["oklch(0.97 0 0)", "oklch(0.269 0 0)"],
  "secondary-foreground": ["oklch(0.205 0 0)", "oklch(0.985 0 0)"],
  muted: ["oklch(0.97 0 0)", "oklch(0.269 0 0)"],
  "muted-foreground": ["oklch(0.556 0 0)", "oklch(0.708 0 0)"],
  accent: ["oklch(0.97 0 0)", "oklch(0.269 0 0)"],
  "accent-foreground": ["oklch(0.205 0 0)", "oklch(0.985 0 0)"],
  destructive: ["oklch(0.577 0.245 27.325)", "oklch(0.704 0.191 22.216)"],
  border: ["oklch(0.922 0 0)", "oklch(1 0 0 / 10%)"],
  input: ["oklch(0.922 0 0)", "oklch(1 0 0 / 15%)"],
  ring: ["oklch(0.708 0 0)", "oklch(0.556 0 0)"],
  "chart-1": ["oklch(0.87 0 0)", "oklch(0.87 0 0)"],
  "chart-2": ["oklch(0.556 0 0)", "oklch(0.556 0 0)"],
  "chart-3": ["oklch(0.439 0 0)", "oklch(0.439 0 0)"],
  "chart-4": ["oklch(0.371 0 0)", "oklch(0.371 0 0)"],
  "chart-5": ["oklch(0.269 0 0)", "oklch(0.269 0 0)"],
  sidebar: ["oklch(0.985 0 0)", "oklch(0.205 0 0)"],
  "sidebar-foreground": ["oklch(0.145 0 0)", "oklch(0.985 0 0)"],
  "sidebar-primary": ["oklch(0.205 0 0)", "oklch(0.488 0.243 264.376)"],
  "sidebar-primary-foreground": ["oklch(0.985 0 0)", "oklch(0.985 0 0)"],
  "sidebar-accent": ["oklch(0.97 0 0)", "oklch(0.269 0 0)"],
  "sidebar-accent-foreground": ["oklch(0.205 0 0)", "oklch(0.985 0 0)"],
  "sidebar-border": ["oklch(0.922 0 0)", "oklch(1 0 0 / 10%)"],
  "sidebar-ring": ["oklch(0.708 0 0)", "oklch(0.556 0 0)"],
};
const flatTokens = Object.fromEntries(Object.entries(neutralOklch).map(([k, [l]]) => [k, l]));
const pairedTokens = Object.fromEntries(Object.entries(neutralOklch).map(([k, [light, dark]]) => [k, { light, dark }]));
const customLightTheme = { dark: false, radius: 14, tokens: flatTokens };
const customDarkLegibleTheme = { dark: true, radius: 8, legible: true, tokens: pairedTokens };

const requests = [
  '{"op":"abiVersion"}',
  '{"op":"components"}',
  '{"op":"theme","dark":false}',
  '{"op":"theme","dark":true}',
  '{"op":"style","component":"unknown","part":"unknown","props":"","states":"","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=invalid-var","states":"rest","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=default","states":"rest","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=default","states":"hover,bogus","dark":false,"width":1280}',
  '{"op":"stateStyles","component":"button","part":"button","props":"variant=outline,size=sm","states":"invalid","dark":false,"width":1280,"legible":true}',
  '{"op":"stateStyles","component":"button","part":"button","props":"variant=destructive,size=lg","states":"disabled","dark":true,"width":375}',
  '{"op":"stateStyles","component":"button","part":"button","props":"variant=default","states":"rest","dark":false,"width":1280}',
  JSON.stringify({ op: "styleWith", theme: customLightTheme, component: "button", part: "button", props: "variant=default,size=default", states: "hover,focus-visible", width: 1280 }),
  JSON.stringify({ op: "styleWith", theme: customDarkLegibleTheme, component: "button", part: "button", props: "variant=outline,size=sm", states: "focus-visible", width: 375 }),
  JSON.stringify({ op: "styleWith", theme: { dark: false, radius: 10, tokens: {} }, component: "button", part: "button", props: "", states: "", width: 1280 }),
  '{"op":"invalid-op"}',
];

for (const comp of meta.ok) {
  const combos = propCombos(comp.props ?? []);
  const widths = [375, 1280];
  for (const part of comp.parts ?? []) {
    for (const props of combos) {
      for (const state of ["", ...(comp.states ?? []).filter((s) => s !== "rest")]) {
        for (const dark of [false, true]) {
          for (const width of widths) {
            requests.push(JSON.stringify({
              op: "style",
              component: comp.name,
              part: part.name,
              props,
              states: state,
              dark,
              width,
            }));
          }
        }
      }
    }
    // Cover `stateStyles` and `styleWith` for every component & part in both appearances [REVIEW-TEST-PARITY].
    const firstProps = combos[0] ?? "";
    for (const dark of [false, true]) {
      requests.push(JSON.stringify({
        op: "stateStyles",
        component: comp.name,
        part: part.name,
        props: firstProps,
        states: "",
        dark,
        width: 1280,
      }));
    }
    requests.push(JSON.stringify({
      op: "styleWith",
      theme: customLightTheme,
      component: comp.name,
      part: part.name,
      props: firstProps,
      states: "focus-visible",
      width: 1280,
    }));
  }
}

const payload = `${requests.join("\n")}\n`;
const [nativeOut, capiOut, wasmOut] = await Promise.all([
  runLinesAsync(ospreyBin, [batchDir, "--run", "--quiet", "--no-warnings", "--memory=arc"], payload),
  runLinesAsync(capiExe, ["--batch"], payload),
  runLinesAsync("node", [wasmScript, wasmFile, "--batch"], payload),
]);

if (nativeOut.length !== requests.length || capiOut.length !== requests.length || wasmOut.length !== requests.length) {
  console.error(`FAIL: line count mismatch: requests=${requests.length} native=${nativeOut.length} capi=${capiOut.length} wasm=${wasmOut.length}`);
  process.exit(1);
}

let okCount = 0;
let errCount = 0;
for (let i = 0; i < requests.length; i++) {
  if (nativeOut[i] !== capiOut[i]) {
    console.error(`FAIL: native vs C mismatch on #${i} ${requests[i]}\n  native: ${nativeOut[i]}\n  capi:   ${capiOut[i]}`);
    process.exit(1);
  }
  if (nativeOut[i] !== wasmOut[i]) {
    console.error(`FAIL: native vs wasm32 mismatch on #${i} ${requests[i]}\n  native: ${nativeOut[i]}\n  wasm:   ${wasmOut[i]}`);
    process.exit(1);
  }
  const parsed = JSON.parse(nativeOut[i]);
  if (parsed.ok !== undefined) okCount++;
  else if (parsed.error !== undefined) errCount++;
  else {
    console.error(`FAIL: malformed envelope on #${i}: ${nativeOut[i]}`);
    process.exit(1);
  }
}

console.log(`parity: ${requests.length} requests (${okCount} ok, ${errCount} error) byte-identical across native, C ABI, node-wasi wasm32 and browser-shim wasm32 across ${meta.ok.length} components`);
