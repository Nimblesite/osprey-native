// Implements [DESIGN-CORE-VERIFY] [DESIGN-CORE-WASM]:
// Headless AND non-headless Chromium golden snapshot suite driven 100% by shadcn.wasm.
// Usage: node golden.mjs <shadcn.wasm> [--mode=headless|headed|both] [--update-goldens] [--out=<dir>]
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "../../../../..");
const args = process.argv.slice(2);
const wasmPath = args.find((a) => !a.startsWith("--"));
const mode = (args.find((a) => a.startsWith("--mode=")) || "--mode=headless").slice(7);
const updateGoldens = args.includes("--update-goldens");
const outDir = resolve((args.find((a) => a.startsWith("--out=")) || "").slice(6) || join(repo, "target/shadcn-goldens"));
const osTag = process.platform === "darwin" ? "macos" : process.platform === "linux" ? "linux" : "windows";
const goldenDir = join(here, "goldens", osTag);

if (!wasmPath || !["headless", "headed", "both"].includes(mode)) {
  console.error("usage: node golden.mjs <shadcn.wasm> [--mode=headless|headed|both] [--update-goldens] [--out=<dir>]");
  process.exit(2);
}

function loadPlaywright() {
  const candidates = [
    join(repo, "src/osprey/examples/talon/playwright-e2e-tests/package.json"),
    join(repo, "src/toolchain/osprey-native-website/package.json"),
  ];
  for (const pkg of candidates) {
    if (!existsSync(pkg)) continue;
    try {
      return createRequire(pkg)("playwright-core");
    } catch {}
  }
  throw new Error("playwright-core not found in osprey-native-website or talon/playwright-e2e-tests");
}

function decodePngPixels(buf) {
  const sig = "89504e470d0a1a0a";
  if (buf.subarray(0, 8).toString("hex") !== sig) throw new Error("not a PNG");
  let w = 0, h = 0, bitDepth = 0, colorType = 0;
  const idats = [];
  for (let off = 8; off < buf.length; ) {
    const len = buf.readUInt32BE(off);
    const type = buf.subarray(off + 4, off + 8).toString("ascii");
    const data = buf.subarray(off + 8, off + 8 + len);
    if (type === "IHDR") { w = data.readUInt32BE(0); h = data.readUInt32BE(4); bitDepth = data[8]; colorType = data[9]; }
    else if (type === "IDAT") idats.push(data);
    off += 12 + len;
  }
  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : 0;
  if (bitDepth !== 8 || !bpp) throw new Error(`unsupported PNG format depth=${bitDepth} type=${colorType}`);
  const raw = inflateSync(Buffer.concat(idats));
  const stride = w * bpp;
  const pixels = Buffer.alloc(h * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c;
    const pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
  };
  for (let y = 0; y < h; y++) {
    const f = raw[y * (stride + 1)];
    const rowOff = y * (stride + 1) + 1;
    const dst = y * stride;
    for (let x = 0; x < stride; x++) {
      const a = x >= bpp ? pixels[dst + x - bpp] : 0;
      const b = y > 0 ? pixels[dst - stride + x] : 0;
      const c = x >= bpp && y > 0 ? pixels[dst - stride + x - bpp] : 0;
      const v = raw[rowOff + x];
      pixels[dst + x] = (f === 0 ? v : f === 1 ? v + a : f === 2 ? v + b : f === 3 ? v + ((a + b) >> 1) : v + paeth(a, b, c)) & 0xff;
    }
  }
  return { w, h, bpp, pixels };
}

function comparePng(actualBuf, expectedBuf) {
  if (actualBuf.equals(expectedBuf)) return { ok: true, diffPixels: 0, total: 0 };
  const a = decodePngPixels(actualBuf);
  const b = decodePngPixels(expectedBuf);
  if (a.w !== b.w || a.h !== b.h || a.bpp !== b.bpp) {
    return { ok: false, reason: `dimensions differ: actual ${a.w}x${a.h} vs golden ${b.w}x${b.h}` };
  }
  let diffPixels = 0;
  let maxChannelDiff = 0;
  const total = a.w * a.h;
  for (let i = 0; i < a.pixels.length; i += a.bpp) {
    let pxDiff = 0;
    for (let c = 0; c < a.bpp; c++) {
      const d = Math.abs(a.pixels[i + c] - b.pixels[i + c]);
      if (d > pxDiff) pxDiff = d;
    }
    if (pxDiff > 0) {
      diffPixels++;
      if (pxDiff > maxChannelDiff) maxChannelDiff = pxDiff;
    }
  }
  return { ok: diffPixels === 0, diffPixels, maxChannelDiff, total };
}

const server = createServer((req, res) => {
  if (req.url === "/shadcn.wasm") {
    res.writeHead(200, { "content-type": "application/wasm" });
    res.end(readFileSync(wasmPath));
  } else {
    res.writeHead(200, { "content-type": "text/html; charset=utf-8" });
    res.end(readFileSync(join(here, "gallery.html")));
  }
});

await new Promise((r) => server.listen(0, "127.0.0.1", r));
const { port } = server.address();
const url = `http://127.0.0.1:${port}/`;

const { chromium } = loadPlaywright();

async function captureSuite(headless) {
  const kind = headless ? "headless" : "headed";
  const dir = join(outDir, kind);
  mkdirSync(dir, { recursive: true });
  const browser = await chromium.launch({
    headless,
    channel: "chromium",
    args: ["--disable-gpu", "--force-device-scale-factor=1", "--font-render-hinting=none", "--disable-lcd-text", "--force-color-profile=srgb"],
  });
  const context = await browser.newContext({ viewport: { width: 1200, height: 1100 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const faults = [];
  page.on("pageerror", (e) => faults.push(e.message));
  await page.goto(url, { waitUntil: "networkidle" });

  const sheets = [
    ["buttons-light", "renderButtons", false],
    ["buttons-dark", "renderButtons", true],
    ["forms-light", "renderForms", false],
    ["forms-dark", "renderForms", true],
    ["overlays-light", "renderOverlays", false],
    ["overlays-dark", "renderOverlays", true],
  ];
  const captured = new Map();
  for (const [name, fn, dark] of sheets) {
    await page.evaluate(([f, d]) => window.gallery[f](d), [fn, dark]);
    const buf = await page.locator("#stage").screenshot({ animations: "disabled" });
    writeFileSync(join(dir, `${name}.png`), buf);
    captured.set(name, buf);
  }

  // Real interactive user journey driven strictly by WCAG ARIA roles & accessible labels:
  // rest -> mouse hover -> keyboard Tab focus-visible -> switch click (aria-checked false -> true).
  await page.evaluate(() => window.gallery.renderInteractive(false));
  const btn = page.getByRole("button", { name: "Interactive Button" });
  const sw = page.getByRole("switch", { name: "Enable notifications" });
  const restShot = await page.locator("#stage").screenshot({ animations: "disabled" });
  if ((await sw.getAttribute("aria-checked")) !== "false") throw new Error(`${kind}: switch initial aria-checked != false`);
  const box = await btn.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const hoverState = await btn.getAttribute("data-slot-state");
  if (hoverState !== "hover") throw new Error(`${kind}: expected hover state, got ${hoverState}`);
  await page.keyboard.press("Tab");
  const focusHoverState = await btn.getAttribute("data-slot-state");
  if (focusHoverState !== "hover,focus-visible") throw new Error(`${kind}: expected hover,focus-visible, got ${focusHoverState}`);
  await sw.click();
  if ((await sw.getAttribute("aria-checked")) !== "true") throw new Error(`${kind}: expected switch aria-checked=true after click`);
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await btn.focus();
  const activeShot = await page.locator("#stage").screenshot({ animations: "disabled" });
  if (comparePng(restShot, activeShot).ok) {
    throw new Error(`${kind}: interactive hover+focus+switch click produced zero visual change`);
  }
  writeFileSync(join(dir, "interactive-light.png"), activeShot);
  captured.set("interactive-light", activeShot);

  await browser.close();
  if (faults.length) throw new Error(`${kind} page errors:\n${faults.join("\n")}`);
  return captured;
}

try {
  const results = {};
  if (mode === "headless" || mode === "both") results.headless = await captureSuite(true);
  if (mode === "headed" || mode === "both") results.headed = await captureSuite(false);

  if (mode === "both") {
    for (const [name, hBuf] of results.headless) {
      const cmp = comparePng(results.headed.get(name), hBuf);
      if (!cmp.ok) {
        console.error(`FAIL: headed vs headless mismatch on ${name}: ${cmp.reason || `${cmp.diffPixels}/${cmp.total} pixels differ (maxΔ=${cmp.maxChannelDiff})`}`);
        process.exit(1);
      }
    }
    console.log(`golden: headless == non-headless pixel-identical across all ${results.headless.size} sheets`);
  }

  const primary = results.headless || results.headed;
  if (updateGoldens) {
    mkdirSync(goldenDir, { recursive: true });
    for (const [name, buf] of primary) writeFileSync(join(goldenDir, `${name}.png`), buf);
    console.log(`golden: updated ${primary.size} golden PNGs in ${goldenDir}`);
  } else if (existsSync(goldenDir)) {
    for (const [name, buf] of primary) {
      const refPath = join(goldenDir, `${name}.png`);
      if (!existsSync(refPath)) {
        console.error(`FAIL: missing golden ${refPath} (run with --update-goldens)`);
        process.exit(1);
      }
      const cmp = comparePng(buf, readFileSync(refPath));
      if (!cmp.ok) {
        console.error(`FAIL: ${mode} mismatch vs golden ${name}.png: ${cmp.reason || `${cmp.diffPixels}/${cmp.total} pixels differ (maxΔ=${cmp.maxChannelDiff})`}`);
        process.exit(1);
      }
    }
    console.log(`golden: ${primary.size}/${primary.size} PNGs matched ${goldenDir} pixel-for-pixel (${mode})`);
  } else {
    console.log(`golden: rendered and verified ${primary.size} sheets in ${outDir} (no committed ${osTag} goldens yet)`);
  }
} finally {
  server.close();
}
