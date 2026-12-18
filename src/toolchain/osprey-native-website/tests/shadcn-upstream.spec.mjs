// [SHADCN-GALLERY-GOLDENS] Every gallery example against shadcn's own pixels. With SHADCN_UPSTREAM_URL naming upstream's site at the
// pin (apps/v4, `next dev`), this records each example's preview frame, light and dark, as the golden our FerroUI drawing is held to.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";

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
const shown = () => [...fs.readFileSync(shownFile, "utf8").matchAll(/^ {8}"([a-z0-9-]+)" =>/gm)].map((match) => match[1]);

// PNG width and height, from its header.
function sized(file) {
  const header = fs.readFileSync(file).subarray(16, 24);
  return { width: header.readUInt32BE(0), height: header.readUInt32BE(4) };
}

// [NATIVE-GOLDENS-COMPARE] A pixel differs when a channel is more than `--shade` apart; at most `--allow` percent may.
const allowance = ["--allow", process.env.SHADCN_UPSTREAM_ALLOW ?? "2.1", "--shade", process.env.SHADCN_UPSTREAM_SHADE ?? "48"];

let serverHandle;
const comparing = process.env.SHADCN_GALLERY_GOLDENS === "1" && process.env.SHADCN_GALLERY_BUNDLE;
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
    const renderer = () => canvas.evaluate((surface) => window.galleryRenderer(surface));
    await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(0);
    const shots = testInfo.outputPath("shots");
    for (const [index, name] of names.entries()) {
      if (index > 0) {
        const before = (await renderer()).glDraws;
        await page.evaluate((target) => { history.pushState(null, "", target); dispatchEvent(new PopStateEvent("popstate")); }, `?example=${name}`);
        await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(before);
      }
      const surface = await canvas.boundingBox();
      const { width, height } = sized(path.join(upstreamGoldens, colorScheme, `${name}.png`));
      await page.screenshot({ path: path.join(shots, `${name}.png`), scale: "css", animations: "disabled",
        clip: { x: surface.x, y: surface.y, width, height } });
    }
    expect(await page.locator("#osprey-diagnostics").textContent()).toBe("");
    execFileSync(process.env.OSPREY_NATIVE ?? "osprey-native", ["goldens", shots, path.join(upstreamGoldens, colorScheme), ...allowance], { stdio: "inherit" });
  });
}
