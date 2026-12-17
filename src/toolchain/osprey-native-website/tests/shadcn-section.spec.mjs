// The /shadcn/ section: it wears the package's own theme, its landing page prints what the
// package's table holds, and everything on it can be read and driven.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";

const contractProject = fileURLToPath(new URL("./shadcn_contract/", import.meta.url));
const PAGES = ["/shadcn/", "/shadcn/components/", "/shadcn/start/"];

let checkedContract;
function websiteContract() {
  return checkedContract ??= JSON.parse(execFileSync(process.env.OSPREY_BIN ?? "osprey",
    [contractProject, "--run", "--quiet", "--warnings-as-errors"], { encoding: "utf8" }));
}

// Runs in the page: each colour painted onto a canvas, so every CSS colour syntax reads as RGBA bytes.
function installProbe() {
  const context = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  const paint = (...colours) => {
    context.clearRect(0, 0, 1, 1);
    for (const colour of colours) { context.fillStyle = colour; context.fillRect(0, 0, 1, 1); }
    return [...context.getImageData(0, 0, 1, 1).data];
  };
  const luminance = ([r, g, b]) => [r, g, b].map((byte) => byte / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
    .reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i], 0);
  const behind = (element) => {
    const layers = [];
    for (let at = element; at; at = at.parentElement) layers.unshift(getComputedStyle(at).backgroundColor);
    return ["white", ...layers];
  };
  const ratio = (a, b) => { const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };
  window.probe = { paint, behind, ratio };
}

/** Every visible text and its contrast, worst first. */
const contrasts = (page) => page.evaluate(() => {
  const found = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const element = walker.currentNode.parentElement;
    if (!walker.currentNode.textContent.trim() || !element.checkVisibility({ opacityProperty: true }) || element.closest("script, option, progress, .visually-hidden")) continue;
    const ink = getComputedStyle(element).color;
    if (element.closest(".ferroui-accessibility-host") && window.probe.paint(ink)[3] === 0) continue;
    const under = window.probe.behind(element);
    found.push({ text: walker.currentNode.textContent.trim().slice(0, 40), ratio: window.probe.ratio(window.probe.paint(...under, ink), window.probe.paint(...under)) });
  }
  return found.sort((a, b) => a.ratio - b.ratio);
});

// The body clips what hangs over its side, which hides it from the page's own width: let it spill while measuring.
const fits = (page) => page.evaluate(() => {
  document.body.style.overflowX = "visible";
  const fit = document.documentElement.scrollWidth <= window.innerWidth;
  document.body.style.overflowX = "";
  return fit;
});

let serverHandle;
test.beforeAll(async () => { serverHandle = await startServer(0); });
test.afterAll(async () => { await new Promise((resolve) => serverHandle.server.close(resolve)); });

async function open(page, where, colorScheme = "light") {
  await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
  await page.goto(`${serverHandle.url}${where}`, { waitUntil: "networkidle" });
  await page.evaluate(installProbe);
}

test("The section wears the package's theme inside the same site, reads well, fits every width and opens from the home page", async ({ page, request }, testInfo) => {
  test.setTimeout(120_000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => { if (response.status() >= 400) errors.push(`HTTP ${response.status()} for ${response.url()}`); });

  await open(page, "/");
  await expect(page.locator("html")).not.toHaveAttribute("data-section", /.*/);
  const shellOf = () => page.locator("header.site-header, nav[aria-label='Primary'], footer.site-footer, #theme-toggle").evaluateAll((all) => all.map((one) => one.id || one.className));
  const shell = await shellOf();
  // shadcn is tucked under Design Systems, which opens by mouse and keyboard and closes on Escape, a click elsewhere or Tab.
  const systems = page.getByRole("button", { name: "Design Systems", exact: true });
  const link = page.locator("#design-systems").getByRole("link", { name: "shadcn", exact: true });
  for (const width of [1440, 375]) {
    await page.setViewportSize({ width, height: 900 });
    if (width === 375) await page.locator("#nav-toggle").click();
    for (const leave of [() => page.keyboard.press("Escape"), () => page.locator(".site-brand").dispatchEvent("click"), async () => { await systems.press("Tab"); await expect(link).toBeFocused(); await page.locator("#theme-toggle").focus(); }]) {
      if (width === 375 && !(await systems.isVisible())) await page.locator("#nav-toggle").click();
      await expect(link).toBeHidden();
      await systems.focus();
      await page.keyboard.press("Enter");
      await expect(systems).toHaveAttribute("aria-expanded", "true");
      await expect(link).toBeVisible();
      const box = await link.boundingBox();
      expect(box.x >= 0 && box.x + box.width <= width, `the menu is inside a ${width}px window`).toBe(true);
      expect(box.height).toBeGreaterThanOrEqual(24);
      await leave();
      await expect(page.locator("[data-menu-toggle='design-systems']")).toHaveAttribute("aria-expanded", "false");
      await expect(link).toBeHidden();
    }
  }
  await page.setViewportSize({ width: 1440, height: 900 });
  await systems.click();
  await page.screenshot({ animations: "disabled", path: testInfo.outputPath("design-systems-open.png"), clip: { x: 0, y: 0, width: 1440, height: 260 } });
  await link.click();
  await expect(page).toHaveURL(/\/shadcn\/$/);
  expect(await shellOf(), "the same header, menu, footer and theme switch").toEqual(shell);
  await expect(page.locator('nav[aria-label="Primary"] a[aria-current="page"]')).toHaveText("shadcn");
  await expect(page.locator("h1")).toHaveText("The shadcn look, in the browser and beyond.");

  const sitemap = await (await request.get(`${serverHandle.url}/sitemap.xml`)).text();
  const declared = [...fs.readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "../src/css/shadcn.css"), "utf8")
    .matchAll(/^ {2}--([a-z-]+): light-dark\((oklch\(.+?\)), (oklch\(.+\))\);$/gm)].map(([, name, light, dark]) => [name, [light, dark]]);
  const ours = declared.filter(([name]) => name === "strong" || name === "focus");
  const theirs = declared.filter(([name]) => name !== "strong" && name !== "focus");
  expect(ours).toHaveLength(2);
  expect(theirs.length).toBeGreaterThanOrEqual(16);
  const { neutral } = websiteContract();
  expect(Object.keys(neutral)).toHaveLength(31);
  for (const [name, sides] of theirs) expect(sides, `--${name} is the package's`).toEqual(neutral[name]);

  for (const [index, where] of PAGES.entries()) {
    expect(sitemap).toContain(`<loc>https://nimblesite.github.io/osprey-native${where}</loc>`);
    for (const scheme of ["light", "dark"]) {
      for (const [width, height] of [[1440, 900], [375, 812], [900, 800]]) {
        await page.setViewportSize({ width, height });
        await open(page, where, scheme);
        await expect(page.locator("html")).toHaveAttribute("data-section", "shadcn");
        await expect(page.locator("h1")).toHaveCount(1);
        await expect(page.locator('.ui-nav a[aria-current="page"]')).toHaveText(["Overview", "Components", "Get started"][index]);
        expect(await fits(page), `${where} ${scheme} fits ${width}px`).toBe(true);
        const worst = await contrasts(page);
        expect(worst.length).toBeGreaterThan(20);
        expect(worst.filter((one) => one.ratio < 4.5), `${where} ${scheme} ${width}px: text under 4.5:1`).toEqual([]);
        if (width !== 900) await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`${["overview", "components", "start"][index]}-${scheme}-${width}.png`), fullPage: width === 375 || index !== 0 });
        if (width === 1440 && index === 0) await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`overview-full-${scheme}.png`), fullPage: true });
      }
    }
  }
  expect(errors).toEqual([]);
});

async function trackWasmStarts(page) {
  await page.addInitScript(() => {
    window.galleryInstances = 0;
    WebAssembly.Instance = new Proxy(WebAssembly.Instance, {
      construct(target, args) {
        const instance = Reflect.construct(target, args);
        if (typeof instance.exports.osprey_app_open === "function") window.galleryInstances++;
        return instance;
      },
    });
  });
}

async function canvasCorner(page, canvas) {
  const box = await canvas.boundingBox();
  if (!box) return [];
  const pixel = await page.screenshot({
    clip: { x: Math.ceil(box.x) + 1, y: Math.ceil(box.y) + 1, width: 1, height: 1 }, scale: "css",
  });
  return page.evaluate(async (png) => {
    const bytes = Uint8Array.from(atob(png), (letter) => letter.charCodeAt(0));
    const input = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const sample = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d");
    sample.drawImage(input, 0, 0);
    input.close();
    return [...sample.getImageData(0, 0, 1, 1).data];
  }, pixel.toString("base64"));
}

async function pressGalleryButton(page, gallery, button) {
  const application = gallery.getByRole("application");
  const id = await button.getAttribute("id");
  await application.focus();
  for (let step = 0; step < 12; step++) {
    const active = await application.getAttribute("aria-activedescendant");
    if (active === id) break;
    await page.keyboard.press("Tab");
    await expect.poll(() => application.getAttribute("aria-activedescendant")).not.toBe(active);
  }
  await expect(application).toHaveAttribute("aria-activedescendant", id);
  await page.keyboard.press("Enter");
}

test("The Components page embeds the Osprey gallery [SHADCN-GALLERY-ONLY]", async ({ page }, testInfo) => {
  await trackWasmStarts(page);
  await page.addInitScript(() => localStorage.setItem("osprey-native-theme", "dark"));
  await open(page, "/shadcn/components/");
  await expect(page.getByRole("navigation", { name: "Primary" })).toBeVisible();
  await expect(page.locator("main iframe")).toHaveCount(0);
  const gallery = page.getByRole("region", { name: "Component gallery" });
  if (!process.env.SHADCN_GALLERY_BUNDLE) {
    const placeholder = page.locator("main > .site-container");
    await expect(placeholder).toContainText("The gallery is not here yet.");
    await expect(placeholder.getByRole("link", { name: "shadcn's own gallery" })).toHaveAttribute("href", "https://ui.shadcn.com/docs/components");
    await expect(placeholder.getByRole("link", { name: "Follow the port" })).toHaveAttribute("href", /docs\/plans\/shadcn-gallery\.md$/);
    await expect(placeholder.locator("[class*='ui-'], [data-style], canvas, button, input, select, textarea, details, dialog, pre, img")).toHaveCount(0);
    return;
  }
  const canvas = gallery.locator("canvas").first();
  await expect(canvas).toBeVisible();
  expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
  await expect.poll(() => canvasCorner(page, canvas)).toEqual([10, 10, 10, 255]);
  const accordion = gallery.getByRole("button", { name: "Accordion", exact: true });
  await expect(accordion).toHaveCSS("pointer-events", "none");
  await expect(gallery.getByRole("button").and(gallery.locator(':not([role="scrollbar"] *)'))).toHaveCount(68);
  for (const width of [1440, 390]) {
    await page.setViewportSize({ width, height: 900 });
    await expect.poll(async () => {
      const [frame, control] = await Promise.all([canvas.boundingBox(), accordion.boundingBox()]);
      return frame && control && control.x > frame.x && control.y > frame.y &&
        control.x + control.width < frame.x + frame.width && control.y + control.height < frame.y + frame.height;
    }).toBe(true);
    await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`components-index-${width}.png`) });
  }
  await expect(accordion).toBeEnabled();
  await accordion.dispatchEvent("click");
  await expect(page).toHaveURL(/\/shadcn\/components\/base\/accordion\/$/);
  await expect(page).toHaveTitle("Accordion | Osprey Native");
  await expect(page.getByRole("heading", { name: "Accordion", level: 1 })).toHaveCount(1);
  await expect(gallery.getByRole("button", { name: "What are your shipping options?" })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveTitle("Components | Osprey Native");
  await expect(page.getByRole("heading", { name: "Components", level: 1 })).toHaveCount(1);
  await expect(accordion).toBeVisible();
  expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
});

test("Every component can open the gallery directly [SHADCN-GALLERY-PAGE]", async ({ page, request }, testInfo) => {
  const bundle = process.env.SHADCN_GALLERY_BUNDLE;
  if (!bundle) {
    const response = await request.get(`${serverHandle.url}/shadcn/components/`);
    expect(await response.text()).not.toContain("/shadcn/components/assets/");
    return;
  }
  const routes = JSON.parse(fs.readFileSync(path.join(bundle, "routes.json"), "utf8"));
  expect(routes).toHaveLength(198);
  expect(new Set(routes.map(({ url }) => url)).size).toBe(routes.length);
  for (const { url } of routes) {
    const response = await request.get(`${serverHandle.url}${url}`);
    expect(response.status(), url).toBe(200);
    expect(await response.text(), url).toMatch(/<script type="module" src="\/shadcn\/components\/assets\/[0-9a-f]{12}\/host\.js"/);
  }
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await trackWasmStarts(page);
  for (const family of ["base", "aria", "radix"]) {
    const url = `/shadcn/components/${family}/accordion/`;
    await open(page, url);
    await expect(page).toHaveTitle("Accordion | Osprey Native");
    await expect(page.getByRole("navigation", { name: "shadcn section" }).getByRole("link", { name: "Components" })).toHaveAttribute("aria-current", "location");
    await expect(page.getByRole("region", { name: "Component gallery" }).locator("canvas").first()).toBeVisible();
    expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
    const gallery = page.getByRole("region", { name: "Component gallery" });
    const shipping = gallery.getByRole("button", { name: "What are your shipping options?" });
    const returns = gallery.getByRole("button", { name: "What is your return policy?" });
    await expect(gallery.getByRole("button", { name: "How can I contact customer support?" })).toBeVisible();
    const shippingPanel = async () => {
      const [before, after] = await Promise.all([shipping.boundingBox(), returns.boundingBox()]);
      return before && after ? after.y - before.y - before.height : NaN;
    };
    await expect.poll(shippingPanel).toBeGreaterThan(20);
    await expect(returns).toBeEnabled();
    await returns.dispatchEvent("click");
    await expect.poll(shippingPanel).toBeLessThan(5);
    await expect(shipping).toBeEnabled();
    await shipping.dispatchEvent("click");
    await expect.poll(shippingPanel).toBeGreaterThan(20);
    await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`${family}-accordion.png`) });
  }
  const gallery = page.getByRole("region", { name: "Component gallery" });
  const base = gallery.getByRole("button", { name: "Base UI", exact: true });
  const aria = gallery.getByRole("button", { name: "React Aria", exact: true });
  await expect(base).toBeEnabled();
  await base.dispatchEvent("click");
  await expect(page).toHaveURL(/\/shadcn\/components\/base\/accordion\/$/);
  await expect(aria).toBeEnabled();
  await aria.dispatchEvent("click");
  await expect(page).toHaveURL(/\/shadcn\/components\/aria\/accordion\/$/);
  await page.goBack();
  await expect(page).toHaveURL(/\/shadcn\/components\/base\/accordion\/$/);
  await page.goForward();
  await expect(page).toHaveURL(/\/shadcn\/components\/aria\/accordion\/$/);
  expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
  expect(errors).toEqual([]);
});

test("FerroUI WASM paints the Accordion and handles accessible input [SHADCN-GALLERY-FERROUI]", async ({ page }, testInfo) => {
  const deployedSite = process.env.SHADCN_GALLERY_SITE_URL;
  if (!deployedSite && !process.env.SHADCN_GALLERY_BUNDLE) return;
  await page.addInitScript(() => {
    const contexts = new WeakMap();
    const glDraws = new WeakMap();
    let canvas2dDraws = 0;
    const getContext = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (kind, ...options) {
      const context = Reflect.apply(getContext, this, [kind, ...options]);
      if (context !== null) contexts.set(this, kind);
      return context;
    };
    const canvas2d = CanvasRenderingContext2D.prototype;
    for (const method of ["fill", "fillRect", "fillText", "stroke", "strokeRect", "strokeText", "drawImage", "putImageData"]) {
      const draw = canvas2d[method];
      canvas2d[method] = function (...args) {
        canvas2dDraws += 1;
        return Reflect.apply(draw, this, args);
      };
    }
    const gl = WebGL2RenderingContext.prototype;
    for (const method of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced", "blitFramebuffer"]) {
      const draw = gl[method];
      gl[method] = function (...args) {
        const result = Reflect.apply(draw, this, args);
        glDraws.set(this.canvas, (glDraws.get(this.canvas) ?? 0) + 1);
        return result;
      };
    }
    window.galleryRenderer = (canvas) => ({
      kind: contexts.get(canvas), glDraws: glDraws.get(canvas) ?? 0, canvas2dDraws,
    });
  });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const modules = new Map();
  page.on("response", (response) => {
    const pathname = new URL(response.url()).pathname;
    if (/\.wasm(?:\.br)?$/.test(pathname)) {
      const headers = response.headers();
      modules.set(pathname, {
        status: response.status(), contentType: headers["content-type"], contentEncoding: headers["content-encoding"],
      });
    }
  });
  await page.emulateMedia({ colorScheme: "light", reducedMotion: "reduce" });
  const site = new URL(deployedSite ?? `${serverHandle.url}/`);
  const response = await page.goto(new URL("shadcn/components/base/accordion/", site).href);
  expect(response?.status()).toBe(200);
  const hostScript = page.locator('script[type="module"][src$="/host.js"]');
  await expect(hostScript).toHaveCount(1);
  const gallery = page.getByRole("region", { name: "Component gallery" });
  const canvas = gallery.locator("canvas");
  await expect(canvas.first()).toBeVisible();
  await expect(canvas).toHaveCount(1);
  const host = await hostScript.getAttribute("src");
  const assets = new URL(".", new URL(host, page.url())).pathname;
  const app = modules.get(`${assets}app.wasm`);
  const ferro = modules.get(`${assets}ferroui_osprey_page.wasm.br`);
  expect(app).toMatchObject({ status: 200, contentType: "application/wasm" });
  expect(ferro).toMatchObject({ status: 200, contentType: "application/octet-stream" });
  if (!deployedSite) {
    expect(app.contentEncoding).toBeUndefined();
    expect(ferro.contentEncoding).toBeUndefined();
  }
  const renderer = () => canvas.evaluate((surface) => window.galleryRenderer(surface));
  await expect.poll(async () => (await renderer()).kind).toBe("webgl2");
  await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(0);
  await canvas.screenshot({ animations: "disabled", path: testInfo.outputPath("ferroui-accordion-initial.png") });

  const shipping = gallery.getByRole("button", { name: "What are your shipping options?", exact: true });
  const returns = gallery.getByRole("button", { name: "What is your return policy?", exact: true });
  const support = gallery.getByRole("button", { name: "How can I contact customer support?", exact: true });
  const gap = async (before, after) => {
    const [a, b] = await Promise.all([before.boundingBox(), after.boundingBox()]);
    return a && b ? b.y - a.y - a.height : NaN;
  };
  await expect(shipping).toBeEnabled();
  await expect(returns).toBeEnabled();
  await expect(support).toBeEnabled();
  await expect.poll(() => gap(shipping, returns)).toBeGreaterThan(20);
  const before = await renderer();
  const box = await returns.boundingBox();
  expect(box).not.toBeNull();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await expect.poll(() => gap(returns, support)).toBeGreaterThan(20);
  await expect.poll(() => gap(shipping, returns)).toBeLessThanOrEqual(5);
  await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(before.glDraws);

  const clicked = await renderer();
  await pressGalleryButton(page, gallery, shipping);
  await expect.poll(() => gap(shipping, returns)).toBeGreaterThan(20);
  await expect.poll(() => gap(returns, support)).toBeLessThanOrEqual(5);
  await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(clicked.glDraws);
  expect((await renderer()).canvas2dDraws).toBe(0);
  await expect(canvas).toHaveCount(1);
  expect(errors).toEqual([]);
  await canvas.screenshot({ animations: "disabled", path: testInfo.outputPath("ferroui-accordion.png") });
});

test("Tab enters and leaves the FerroUI canvas in both directions [UI-MACHINE-A11Y]", async ({ page }, testInfo) => {
  if (!process.env.SHADCN_GALLERY_BUNDLE) return;
  await open(page, "/shadcn/components/base/accordion/");
  const gallery = page.getByRole("region", { name: "Component gallery" });
  const application = gallery.getByRole("application");
  const controls = gallery.getByRole("button").and(gallery.locator(':not([role="scrollbar"] *)'));
  await expect(gallery.getByRole("button", { name: "What are your shipping options?", exact: true })).toBeVisible();
  const peers = await controls.all();
  const ids = await Promise.all(peers.map((peer) => peer.getAttribute("id")));
  const previous = page.getByRole("switch", { name: "High contrast", exact: true });
  const following = page.getByRole("region", { name: "Credit where it belongs" }).getByRole("link", { name: "shadcn/ui", exact: true });
  await previous.focus();
  for (const [index, id] of ids.entries()) {
    const bounds = index < 6 ? await peers[index].boundingBox() : null;
    const clip = bounds && { x: bounds.x - 3, y: bounds.y - 3, width: bounds.width + 6, height: bounds.height + 6 };
    const before = clip && await page.screenshot({ clip, scale: "css" });
    await page.keyboard.press("Tab");
    await expect(application).toHaveAttribute("aria-activedescendant", id);
    if (clip) {
      await expect.poll(async () => (await page.screenshot({ clip, scale: "css" })).equals(before)).toBe(false);
    }
  }
  await page.keyboard.press("Tab");
  await expect(following).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  for (const id of ids.slice().reverse()) {
    await expect(application).toHaveAttribute("aria-activedescendant", id);
    await page.keyboard.press("Shift+Tab");
  }
  await expect(previous).toBeFocused();
  await page.screenshot({ path: testInfo.outputPath("ferroui-tab-exit.png") });
});

test("The embedded Button and Badge pages paint live previews [SHADCN-GALLERY-PAGE]", async ({ page }, testInfo) => {
  if (!process.env.SHADCN_GALLERY_BUNDLE) return;
  for (const family of ["base", "aria", "radix"]) {
    const gallery = page.getByRole("region", { name: "Component gallery" });
    await open(page, `/shadcn/components/${family}/button/`);
    const button = gallery.getByRole("button", { name: "Button", exact: true });
    const submit = gallery.getByRole("button", { name: "Submit", exact: true });
    await expect(button).toBeEnabled();
    await expect(submit).toBeVisible();
    const [first, second] = await Promise.all([button.boundingBox(), submit.boundingBox()]);
    expect(second.x - first.x - first.width).toBeCloseTo(8, 0);
    await button.dispatchEvent("click");
    await expect(gallery.getByRole("button", { name: "Destructive", exact: true })).toBeVisible();
    if (family === "base") await page.screenshot({ animations: "disabled", path: testInfo.outputPath("button.png") });
    await open(page, `/shadcn/components/${family}/badge/`);
    const surface = gallery.locator("canvas").first();
    await expect(surface).toBeVisible();
    if (family === "base") await page.screenshot({ animations: "disabled", path: testInfo.outputPath("badge.png") });
  }
});

test("Every control answers the keyboard by its plain name, and the whole section follows the brand you choose", async ({ page }, testInfo) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, "/shadcn/");

  for (const control of await page.locator("main :is(a[href], button, input, select, textarea, summary):visible").all()) {
    const name = await control.evaluate((one) => (one.labels?.[0] ?? one).textContent.trim() || one.getAttribute("aria-label"));
    expect(name, "every control has a name").toBeTruthy();
    // Left under the sticky header, a control must come out from it when the keyboard reaches it.
    await control.evaluate((one) => window.scrollBy(0, one.getBoundingClientRect().top - 10));
    await control.focus();
    const ring = await control.evaluate((one) => {
      const worn = getComputedStyle(one).outlineStyle === "none" ? one.closest("label") ?? one : one;
      const style = getComputedStyle(worn);
      const under = window.probe.behind(worn.parentElement);
      const room = Number.parseFloat(style.outlineWidth) + Number.parseFloat(style.outlineOffset);
      const index = one.closest(".ui-index")?.getBoundingClientRect();
      const box = worn.getBoundingClientRect();
      return {
        hidden: !one.closest(".ui-index") && box.top < document.querySelector(".site-header").getBoundingClientRect().bottom && window.scrollY > 0,
        cut: Boolean(index) && (box.left - room < index.left || box.right + room > index.right),
        width: Number.parseFloat(style.outlineWidth), style: style.outlineStyle, ratio: window.probe.ratio(window.probe.paint(...under, style.outlineColor), window.probe.paint(...under)),
      };
    });
    expect(ring.hidden, `${name} is under the header`).toBe(false);
    expect(ring.cut, `${name}: focus ring is cut off`).toBe(false);
    const link = await control.evaluate((one) => one.closest("#button") && { name: one.textContent.trim(), heading: document.querySelector(one.hash || "none")?.querySelector("h2, h3")?.textContent.trim() });
    if (link?.heading) expect(link.name, "a link within the page is named after the part it leads to").toBe(link.heading);
    expect(ring.style, `${name} shows focus`).not.toBe("none");
    expect(ring.width, name).toBeGreaterThanOrEqual(2);
    expect(ring.ratio, `${name}: focus ring`).toBeGreaterThanOrEqual(3);
  }

  // The landing page prints what the package answers, and shows the pictures the package's tests hold.
  await open(page, "/shadcn/");
  const [call, answer] = await page.locator(".ui-steps pre").allTextContents();
  const expression = fs.readFileSync(path.join(contractProject, "button.ospml"), "utf8").split("export button () =")[1];
  expect(call.trim().replace(/\s+/g, " ")).toBe(expression.trim().replace(/\s+/g, " "));
  const { button } = websiteContract();
  const [size, line, weight] = button.text;
  expect(answer.split("\n").map((line) => line.replace(/ +/, "="))).toEqual([
    `paint=${button.paint}`, `ink=${button.ink}`, `corners=${button.corners}`, `height=${button.height}`,
    `padding=${button.padding.join(" ")}`, `text=${size} / ${line}, weight ${weight}`]);
  // The wall shows all 25: the ones that open do, from the keyboard, and close again.
  const wall = page.locator(".ui-hero");
  const worn = ["accordion", "alert", "badge", "button", "card", "check", "dialog", "input", "label", "menu", "progress", "radio", "select", "separator", "sheet", "skeleton", "switch", "table", "tabs", "toast", "toggle", "tooltip"];
  for (const name of worn) expect(await wall.locator(`.ui-${name}`).count(), `the wall shows ui-${name}`).toBeGreaterThan(0);
  await expect(wall.locator("textarea")).toHaveCount(1);
  for (const [button, opened, role] of [["Edit profile", "Edit profile", "dialog"], ["Delete", "Delete this project?", "alertdialog"], ["File actions", "File actions", "list"], ["Size guide", "Size guide", "dialog"]]) {
    await wall.getByRole("button", { name: button, exact: true }).press("Enter");
    const panel = page.getByRole(role, { name: opened, exact: true });
    await expect(panel).toBeVisible();
    await expect(panel).toHaveCSS("text-align", "start");
    await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`landing-open-${button.replace(" ", "-")}.png`) });
    await page.keyboard.press("Escape");
    await expect(panel).toBeHidden();
  }
  await wall.getByRole("tab", { name: "Account" }).press("ArrowRight");
  await expect(wall.getByRole("tabpanel", { name: "Password" })).toContainText("Choose a new password here.");

  await expect(page.locator(".ui-figures dd")).toHaveText(["25", "4,010", "3", "0"]);
  for (const shot of await page.locator("main img").all()) {
    await shot.scrollIntoViewIfNeeded();
    await expect.poll(() => shot.evaluate((one) => one.complete && one.naturalWidth === Number(one.getAttribute("width")) && one.naturalHeight === Number(one.getAttribute("height"))), { message: await shot.getAttribute("alt") }).toBe(true);
  }
  await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
  await page.screenshot({ animations: "disabled", path: testInfo.outputPath("landing-full.png"), fullPage: true });

  for (const scheme of ["light", "dark"]) {
    await open(page, "/shadcn/", scheme);
    const skipLink = () => page.locator(".ui-hero .ui-button").first().evaluate((one) => getComputedStyle(one).backgroundColor);
    const seen = new Set([await skipLink()]);
    for (const brand of ["Blue", "Green", "Violet", "Rose"]) {
      await page.getByRole("radio", { name: brand }).check();
      seen.add(await skipLink());
      expect((await contrasts(page)).filter((one) => one.ratio < 4.5), `${brand} ${scheme}: text under 4.5:1`).toEqual([]);
    }
    expect(seen.size, "five brands, five colours").toBe(5);
    await expect(page.locator('nav[aria-label="Primary"] a[aria-current="page"]')).toHaveCSS("color", await skipLink());
    await page.getByRole("radio", { name: "Violet" }).check();
    await page.getByRole("radio", { name: "Round" }).check();
    await expect(page.locator("#theme-toggle")).toHaveCSS("border-radius", "12.8px");
    await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`violet-round-${scheme}.png`) });
    await page.getByRole("radio", { name: "Square" }).check();
    await expect(page.locator("#theme-toggle")).toHaveCSS("border-radius", "0px");
  }
});
