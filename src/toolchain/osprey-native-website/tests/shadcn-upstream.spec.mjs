// [SHADCN-GALLERY-GOLDENS] Every gallery example against shadcn's own pixels. With SHADCN_UPSTREAM_URL naming upstream's site at the
// pin (apps/v4, `next dev`), this records each example's preview frame, light and dark, as the golden our FerroUI drawing is held to.
import fs from "node:fs";
import path from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";

const execFileAsync = promisify(execFile);

const content = fileURLToPath(new URL("../../../osprey/examples/shadcn_gallery/content/pages/", import.meta.url));
export const upstreamGoldens = fileURLToPath(new URL("./goldens/upstream/", import.meta.url));
// The width upstream's docs column gives a preview at a 1280-point window, which the oracle lays every example out in.
export const frameWindow = { width: 1280, height: 900 };
const families = ["base", "radix", "aria"];

// The examples of one family's docs page, in the order upstream shows their previews.
export function examplesOf(family, slug) {
  const text = fs.readFileSync(path.join(content, family, `${slug}.mdx`), "utf8");
  return [...text.matchAll(/<ComponentPreview\b[^>]*\bname="([^"]+)"/g)].map((match) => match[1]);
}

const slugs = (family) => fs.readdirSync(path.join(content, family)).filter((file) => file.endsWith(".mdx")).map((file) => file.slice(0, -4)).sort();
// Each example is recorded once: from Base UI's pages, or from the first other family that shows one Base UI does not.
const owner = new Map();
for (const family of families) for (const slug of slugs(family)) for (const name of examplesOf(family, slug)) if (!owner.has(name)) owner.set(name, family);

// Upstream draws these pages in its own way, not in preview frames: Sidebar in a block frame, Typography on /docs/typeset.
const framed = (family, slug) => !["sidebar", "typography"].includes(slug) && examplesOf(family, slug).some((name) => owner.get(name) === family);

const upstream = process.env.SHADCN_UPSTREAM_URL;
for (const colorScheme of upstream ? ["light", "dark"] : []) {
  for (const family of families) for (const slug of slugs(family).filter((one) => framed(family, one))) {
    test(`upstream ${family} ${slug} previews in ${colorScheme} are recorded as goldens [SHADCN-GALLERY-GOLDENS]`, async ({ page }) => {
      test.setTimeout(240_000);
      const names = examplesOf(family, slug);
      await page.setViewportSize(frameWindow);
      await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
      const response = await page.goto(new URL(`/docs/components/${family}/${slug}`, upstream).href, { timeout: 180_000 });
      expect(response?.status()).toBe(200);
      const frames = page.locator("[data-slot=component-preview] [data-slot=preview] > .preview");
      await expect(frames).toHaveCount(names.length, { timeout: 60_000 });
      await page.evaluate(() => document.fonts.ready);
      for (const [index, name] of names.entries()) {
        if (owner.get(name) !== family || names.indexOf(name) !== index) continue;
        const frame = frames.nth(index);
        await frame.scrollIntoViewIfNeeded();
        await page.mouse.move(0, 0);
        await frame.screenshot({ path: path.join(upstreamGoldens, colorScheme, `${name}.png`), animations: "disabled", scale: "css" });
      }
    });
  }
}

const shownFile = fileURLToPath(new URL("../../../osprey/examples/shadcn_gallery/examples/src/examples_shown.ospml", import.meta.url));
// The examples the gallery shows: only those match upstream's oracle, so only those are held to its pixels.
const shown = () => [...new Set([...fs.readFileSync(shownFile, "utf8").matchAll(/^ {8}"([a-z0-9-]+)" =>/gm)].map((match) => match[1]))];

// PNG width and height, from its header.
function sized(file) {
  const header = fs.readFileSync(file).subarray(16, 24);
  return { width: header.readUInt32BE(0), height: header.readUInt32BE(4) };
}

// [NATIVE-GOLDENS-COMPARE] A pixel differs when a channel is more than 48 of 255 apart, and at most a fifth of the pixels
// either picture draws on may: FerroUI's glyph edges are not Chromium's, so even a right button differs by a tenth.
const allowance = ["--of-ink", "--allow", "20", "--shade", "48"];
// The examples still further from upstream's pixels than that, one a line. The list only shrinks: one that comes within
// the allowance fails until it is taken off, and one not on it fails when it drifts. OSPREY_UPDATE_GOLDENS=1 rewrites it.
const missesFile = (colorScheme) => path.join(upstreamGoldens, `${colorScheme}-misses.txt`);
const listed = (file) => (fs.existsSync(file) ? fs.readFileSync(file, "utf8").split("\n").filter(Boolean) : []);

// Whether the shot of `name` is within the allowance of upstream's.
function matches(shots, colorScheme, name) {
  const golden = path.join(upstreamGoldens, colorScheme, `${name}.png`);
  return execFileAsync(process.env.OSPREY_NATIVE ?? "osprey-native", ["goldens", path.join(shots, `${name}.png`), golden, ...allowance])
    .then(() => true, () => false);
}

let serverHandle;
const comparing = process.env.SHADCN_GALLERY_GOLDENS === "1" && process.env.SHADCN_GALLERY_BUNDLE;
test.describe.configure({ mode: "parallel" });
test.beforeAll(async () => { if (comparing) serverHandle = await startServer(0); });
test.afterAll(async () => { if (serverHandle) await new Promise((resolve) => serverHandle.server.close(resolve)); });

for (const colorScheme of comparing ? ["light", "dark"] : []) {
  test(`every shown example drawn by FerroUI matches upstream's own pixels in ${colorScheme} [SHADCN-GALLERY-GOLDENS]`, async ({ page }, testInfo) => {
    test.setTimeout(1_800_000);
    const names = shown().filter((name) => fs.existsSync(path.join(upstreamGoldens, colorScheme, `${name}.png`)));
    expect(names.length).toBeGreaterThan(300);
    await page.setViewportSize(frameWindow);
    await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
    const site = new URL(`${serverHandle.url}/`);
    const response = await page.goto(new URL(`shadcn/components/?example=${names[0]}`, site).href);
    expect(response?.status()).toBe(200);
    const canvas = page.getByRole("region", { name: "Component gallery" }).locator("canvas");
    const shots = testInfo.outputPath("shots");
    const pending = [];
    const inflight = new Set();
    for (const [index, name] of names.entries()) {
      if (index > 0) await page.evaluate((target) => { history.pushState(null, "", target); dispatchEvent(new PopStateEvent("popstate")); }, `?example=${name}`);
      // The app names the page after the example it moved to, then draws it in the next frames.
      await expect(page).toHaveTitle(new RegExp(`^${name} \\|`));
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      const surface = await canvas.boundingBox();
      const { width, height } = sized(path.join(upstreamGoldens, colorScheme, `${name}.png`));
      await page.screenshot({ path: path.join(shots, `${name}.png`), scale: "css", animations: "disabled",
        clip: { x: surface.x, y: surface.y, width, height } });
      // Compare each captured PNG while Chromium renders the next preview, bounding concurrent processes.
      if (inflight.size >= 4) await Promise.race(inflight);
      const check = matches(shots, colorScheme, name).then((ok) => ({ name, ok }));
      inflight.add(check);
      check.finally(() => inflight.delete(check));
      pending.push(check);
    }
    expect(await page.locator("#osprey-diagnostics").textContent()).toBe("");
    const misses = (await Promise.all(pending)).filter((entry) => !entry.ok).map((entry) => entry.name);
    if (process.env.OSPREY_UPDATE_GOLDENS === "1") fs.writeFileSync(missesFile(colorScheme), misses.map((name) => `${name}\n`).join(""));
    const known = listed(missesFile(colorScheme));
    expect(misses.filter((name) => !known.includes(name)), "examples that drifted from upstream's pixels").toEqual([]);
    expect(known.filter((name) => names.includes(name) && !misses.includes(name)), "examples now within upstream's pixels: take them off the list").toEqual([]);
  });
}
