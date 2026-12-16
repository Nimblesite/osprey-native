// Implements [DESIGN-CORE-WASM] [DESIGN-CORE-VERIFY]: standalone wasm32 runner & parity oracle.
// Runs shadcn.wasm under BOTH Node's WASI preview1 host and the browser host's own WASI layer,
// verifying identical JSON output for every request line on stdin (or built-in smoke suite).
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";
import { browserGuest } from "../../../../toolchain/hosts/web/src/wasi.ts";

const [wasmPath, mode] = process.argv.slice(2);
if (!wasmPath) {
  console.error("usage: node test.mjs <shadcn.wasm> [--batch]");
  process.exit(2);
}

const bytes = readFileSync(wasmPath);
const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder("utf-8");

async function createRunner(kind) {
  let memory = null;
  let lastRendered = null;
  const readCstr = (ptr) => {
    const mem = new Uint8Array(memory.buffer);
    let end = ptr;
    while (mem[end] !== 0) end++;
    return textDecoder.decode(mem.subarray(ptr, end));
  };
  const ospreyWeb = {
    render: (ptr) => {
      lastRendered = readCstr(ptr);
      return 0n;
    },
    command: () => 0n,
  };
  let instance;
  if (kind === "node-wasi") {
    const wasi = new WASI({ version: "preview1" });
    ({ instance } = await WebAssembly.instantiate(bytes, { ...wasi.getImportObject(), osprey_web: ospreyWeb }));
    memory = instance.exports.memory;
    wasi.start(instance);
  } else {
    ({ instance } = await WebAssembly.instantiate(bytes, { ...browserGuest.imports(() => memory?.buffer), osprey_web: ospreyWeb }));
    memory = instance.exports.memory;
    browserGuest.start(instance);
  }
  return (requestJson) => {
    lastRendered = null;
    const enc = textEncoder.encode(`${requestJson}\0`);
    const ptr = Number(instance.exports.osp_alloc(BigInt(enc.length)));
    new Uint8Array(memory.buffer).set(enc, ptr);
    const rc = instance.exports.osprey_web_dispatch(ptr);
    if (rc !== 0n) throw new Error(`${kind}: osprey_web_dispatch returned ${rc}`);
    if (lastRendered === null) throw new Error(`${kind}: osprey_web_render was not called`);
    return lastRendered;
  };
}

const wasiRun = await createRunner("node-wasi");
const shimRun = await createRunner("browser-shim");

function dispatchBoth(req) {
  const a = wasiRun(req);
  const b = shimRun(req);
  if (a !== b) {
    console.error(`FAIL: node-wasi vs browser-shim mismatch for ${req}\n  wasi: ${a}\n  shim: ${b}`);
    process.exit(1);
  }
  return a;
}

if (mode === "--batch") {
  const input = readFileSync(0, "utf8");
  for (const raw of input.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line) continue;
    process.stdout.write(`${dispatchBoth(line)}\n`);
  }
} else {
  const smoke = [
    '{"op":"abiVersion"}',
    '{"op":"components"}',
    '{"op":"theme","dark":false}',
    '{"op":"theme","dark":true}',
    '{"op":"style","component":"button","part":"button","props":"variant=default,size=default","states":"","dark":false,"width":1280}',
    '{"op":"style","component":"button","part":"button","props":"variant=outline,size=sm","states":"hover,focus-visible","dark":true,"width":1280}',
    '{"op":"style","component":"button","part":"button","props":"variant=default","states":"rest","dark":false,"width":1280}',
    '{"op":"style","component":"nonexistent","part":"nonexistent","props":"","states":"","dark":false,"width":1280}',
  ];
  for (const req of smoke) {
    const out = dispatchBoth(req);
    const parsed = JSON.parse(out);
    if (parsed.version !== 1) throw new Error(`unexpected version: ${out}`);
    if (req.includes("nonexistent") || req.includes('"states":"rest"')) {
      if (!parsed.error) throw new Error(`expected error for ${req}: ${out}`);
    } else if (!parsed.ok) {
      throw new Error(`expected ok for ${req}: ${out}`);
    }
  }
  console.log(`wasm32: ${smoke.length} smoke checks passed on node-wasi and browser-shim`);
}
