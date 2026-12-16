// Implements [DESIGN-CORE-WASM] [DESIGN-CORE-VERIFY]: standalone wasm32 runner & parity oracle.
// Runs shadcn.wasm under BOTH Node's WASI preview1 host and a minimal browser-compatible WASI shim,
// verifying identical JSON output for every request line on stdin (or built-in smoke suite).
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";

const [wasmPath, mode] = process.argv.slice(2);
if (!wasmPath) {
  console.error("usage: node test.mjs <shadcn.wasm> [--batch]");
  process.exit(2);
}

const bytes = readFileSync(wasmPath);

function makeMinimalBrowserWasi() {
  let memory = null;
  const zeroPair = (a, b) => {
    const dv = new DataView(memory.buffer);
    dv.setUint32(a, 0, true);
    dv.setUint32(b, 0, true);
    return 0;
  };
  return {
    bind(mem) { memory = mem; },
    imports: {
      fd_write: (_fd, iovs, iovsLen, nwritten) => {
        const dv = new DataView(memory.buffer);
        let written = 0;
        for (let i = 0; i < iovsLen; i++) written += dv.getUint32(iovs + i * 8 + 4, true);
        dv.setUint32(nwritten, written, true);
        return 0;
      },
      fd_read: (_fd, _iovs, _count, nread) => { new DataView(memory.buffer).setUint32(nread, 0, true); return 0; },
      proc_exit: () => {},
      fd_close: () => 0,
      fd_seek: () => 0,
      fd_fdstat_get: () => 0,
      fd_fdstat_set_flags: () => 0,
      environ_sizes_get: zeroPair,
      environ_get: () => 0,
      args_sizes_get: zeroPair,
      args_get: () => 0,
      clock_time_get: (_id, _prec, out) => { new DataView(memory.buffer).setBigUint64(out, 0n, true); return 0; },
      random_get: (ptr, len) => { new Uint8Array(memory.buffer, ptr, len).fill(0); return 0; },
      poll_oneoff: () => 52,
      path_open: () => 52,
      fd_prestat_get: () => 8,
      fd_prestat_dir_name: () => 8,
    },
  };
}

async function createRunner(kind) {
  let memory = null;
  let lastRendered = null;
  const readCstr = (ptr) => {
    const mem = new Uint8Array(memory.buffer);
    let end = ptr;
    while (mem[end] !== 0) end++;
    return new TextDecoder("utf-8").decode(mem.subarray(ptr, end));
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
    const shim = makeMinimalBrowserWasi();
    ({ instance } = await WebAssembly.instantiate(bytes, { wasi_snapshot_preview1: shim.imports, osprey_web: ospreyWeb }));
    memory = instance.exports.memory;
    shim.bind(memory);
    instance.exports._start();
  }
  return (requestJson) => {
    lastRendered = null;
    const enc = new TextEncoder().encode(`${requestJson}\0`);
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
