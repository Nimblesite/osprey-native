// Implements [DESIGN-CORE-VERIFY] [DESIGN-CORE-WASM] [DESIGN-CORE-CABI]:
// Runs the exact same request table across Native Osprey, the compiled C library, and standalone
// wasm32 (under both Node WASI and the browser WASI shim), failing on any byte difference.
import { spawnSync } from "node:child_process";

const [ospreyBin, batchDir, capiExe, wasmScript, wasmFile] = process.argv.slice(2);
if (!ospreyBin || !batchDir || !capiExe || !wasmScript || !wasmFile) {
  console.error("usage: node parity.mjs <osprey> <batch-project> <capi-exe> <wasm-test.mjs> <shadcn.wasm>");
  process.exit(2);
}

function runLines(cmd, args, input) {
  const res = spawnSync(cmd, args, { input, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  if (res.status !== 0) {
    console.error(`FAIL: ${cmd} ${args.join(" ")} exited ${res.status}\n${res.stderr}`);
    process.exit(1);
  }
  return res.stdout.trimEnd().split("\n");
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

const requests = [
  '{"op":"abiVersion"}',
  '{"op":"components"}',
  '{"op":"theme","dark":false}',
  '{"op":"theme","dark":true}',
  '{"op":"style","component":"unknown","part":"unknown","props":"","states":"","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=invalid-var","states":"rest","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=default","states":"rest","dark":false,"width":1280}',
  '{"op":"style","component":"button","part":"button","props":"variant=default","states":"hover,bogus","dark":false,"width":1280}',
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
  }
}

const payload = `${requests.join("\n")}\n`;
const nativeOut = runLines(ospreyBin, [batchDir, "--run", "--quiet", "--no-warnings", "--memory=arc"], payload);
const capiOut = runLines(capiExe, ["--batch"], payload);
const wasmOut = runLines("node", [wasmScript, wasmFile, "--batch"], payload);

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
