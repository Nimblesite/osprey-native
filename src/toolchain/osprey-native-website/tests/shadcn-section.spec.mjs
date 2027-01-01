// The /shadcn/ section: it wears the site's own styles, draws shadcn only with FerroUI on the gallery's
// canvas, prints what the package answers, and everything on it can be read and driven.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";
import { countDraws } from "./gallery-renderer.mjs";

const contractProject = fileURLToPath(new URL("./shadcn_contract/", import.meta.url));
// A Linux runner has no GPU, so WebGL2 is drawn by the processor. Only these canvas pages ask for it: it slows every other page.
test.use({ launchOptions: { args: process.platform === "linux"
  ? ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist", "--disable-dev-shm-usage"] : [] } });
const PAGES = ["/shadcn/", "/shadcn/components/", "/shadcn/start/"];
// The port's progress, as the gallery's registry test writes it [SHADCN-PORT-PROGRESS].
const PROGRESS = JSON.parse(fs.readFileSync(new URL("../src/_data/shadcnProgress.json", import.meta.url), "utf8"));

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

test("The section holds no HTML or CSS copy of shadcn, reads well, fits every width and opens from the home page", async ({ page, request }, testInfo) => {
  test.setTimeout(120_000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => { if (response.status() >= 400) errors.push(`HTTP ${response.status()} for ${response.url()}`); });

  await open(page, "/");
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
  for (const [index, where] of PAGES.entries()) {
    expect(sitemap).toContain(`<loc>https://nimblesite.github.io/osprey-native${where}</loc>`);
    for (const scheme of ["light", "dark"]) {
      for (const [width, height] of [[1440, 900], [375, 812], [900, 800]]) {
        await page.setViewportSize({ width, height });
        await open(page, where, scheme);
        // [SHADCN-FERROUI-CREDIT] FerroUI, which draws every component, is credited and linked in the first screen.
        const ferroui = page.getByRole("complementary", { name: "Drawn by FerroUI" }).getByRole("link", { name: "FerroUI on GitHub", exact: true });
        await expect(ferroui).toBeVisible();
        await expect(ferroui).toHaveAttribute("href", "https://github.com/wieslawsoltes/FerroUI");
        const credit = await ferroui.boundingBox();
        expect(credit.y + credit.height <= height && credit.x >= 0 && credit.x + credit.width <= width, `the FerroUI link sits in the first ${width}x${height} screen of ${where}`).toBe(true);
        expect(credit.height).toBeGreaterThanOrEqual(24);
        // [SHADCN-PORT-PROGRESS] Every page says how far the port is: the registry's generated counts, as labelled meters.
        const progress = page.getByRole("complementary", { name: "Work in progress: the port to @osprey/shadcn" });
        for (const [label, [value, max]] of Object.entries({
          "Components with a module in the package": [PROGRESS.components.ported, PROGRESS.components.upstream],
          "Components with every sample live": [PROGRESS.components.complete, PROGRESS.components.upstream],
          "Samples live on the gallery": [PROGRESS.samples.live, PROGRESS.samples.upstream],
          "Samples matching upstream's picture": [PROGRESS.samples.matching, PROGRESS.samples.upstream],
        })) {
          const meter = progress.getByRole("meter", { name: `${label}: ${value} of ${max}` });
          await expect(meter).toBeVisible();
          await expect(meter).toHaveAttribute("value", String(value));
          await expect(meter).toHaveAttribute("max", String(max));
          expect((await meter.boundingBox()).width, `the ${label} meter is wide enough to read at ${width}px`).toBeGreaterThanOrEqual(120);
        }
        // [SHADCN-GALLERY-ONLY] No imitation of a component, in any form, on any page of the section.
        await expect(page.locator("main :is([class*='ui-'], [data-style], [data-variant], iframe, img, button, input, select, textarea, details, dialog, progress, table)").and(page.locator(":not(.shadcn-gallery *)"))).toHaveCount(0);
        expect(await page.locator("link[rel='stylesheet']").evaluateAll((all) => all.map((one) => new URL(one.href).pathname).filter((name) => /^\/css\/shadcn/.test(name)))).toEqual([]);
        await expect(page.locator("h1")).toHaveCount(1);
        await expect(page.locator('.section-nav a[aria-current="page"]')).toHaveText(["Overview", "Components", "Get started"][index]);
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
    WebAssembly.instantiate = new Proxy(WebAssembly.instantiate, {
      async apply(target, self, args) {
        const started = await Reflect.apply(target, self, args);
        const instance = started instanceof WebAssembly.Instance ? started : started.instance;
        if (typeof instance.exports.osprey_app_open === "function") window.galleryInstances++;
        return started;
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

/** The label of the menu item or option the keyboard is on, or "" when it is on something else. */
function activeItem(gallery) {
  return gallery.getByRole("application").evaluate((host) => {
    const active = host.querySelector(`#${CSS.escape(host.getAttribute("aria-activedescendant") ?? "none")}`);
    return active?.getAttribute("role") === "menuitem" ? active.getAttribute("aria-label") ?? "" : "";
  });
}

async function focusGalleryButton(page, gallery, button) {
  const application = gallery.getByRole("application");
  const id = await button.getAttribute("id");
  await application.focus();
  // A pressed control keeps focus, as in a browser: the target may lie before it, so Shift+Tab goes back to it.
  const order = await application.evaluate((host) => [...host.querySelectorAll("[id]")].map((one) => one.id));
  for (let step = 0; step < 12; step++) {
    const active = await application.getAttribute("aria-activedescendant");
    if (active === id) break;
    await page.keyboard.press(order.indexOf(active) > order.indexOf(id) ? "Shift+Tab" : "Tab");
    await expect.poll(() => application.getAttribute("aria-activedescendant")).not.toBe(active);
  }
  await expect(application).toHaveAttribute("aria-activedescendant", id);
}

async function pressGalleryButton(page, gallery, button) {
  await focusGalleryButton(page, gallery, button);
  await page.keyboard.press("Enter");
}

const galleryOf = (page) => page.getByRole("region", { name: "Component gallery" });
// [SHADCN-PORT-PROGRESS] A Components index link: the component's name, then its stage and how many of its previews are live.
const staged = (title, stage = "Finished|Working|Partly working|Not started") =>
  new RegExp(`^${title}, (${stage}): \\d+ of \\d+ samples live, \\d+ match(es)? upstream$`);
const exactButton = (gallery, name) => gallery.getByRole("button", { name, exact: true });
const clickCenter = (page, box) => page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
const gallerySite = () => {
  const deployedSite = process.env.SHADCN_GALLERY_SITE_URL;
  return deployedSite || process.env.SHADCN_GALLERY_BUNDLE ? new URL(deployedSite ?? `${serverHandle.url}/`) : null;
};
const verticalGap = async (first, second) => {
  const [a, b] = await Promise.all([first.boundingBox(), second.boundingBox()]);
  return a && b ? b.y - a.y - a.height : NaN;
};
const assertNoDiagnostics = (page) => expect(page.locator("#osprey-diagnostics")).toHaveText("");
// The canvas repaints a scrolled or changed window frames after the event, so a shot is kept only once two in a row agree.
async function settledShot(page, clip) {
  const shoot = () => page.screenshot({ clip, scale: "css" });
  let last = await shoot();
  for (let next = await shoot(); !next.equals(last); next = await shoot()) last = next;
  return last;
}
async function clipShot(page, shots, name, clip) {
  const last = await settledShot(page, clip);
  fs.mkdirSync(shots, { recursive: true });
  fs.writeFileSync(path.join(shots, `${name}.png`), last);
}
// A scrolled or animating popup moves its control across frames, so click only once its box and pixels settle.
async function clickSettled(page, locator) {
  let box = await locator.boundingBox();
  expect(box).not.toBeNull();
  for (;;) {
    await settledShot(page, box);
    const next = await locator.boundingBox();
    expect(next).not.toBeNull();
    if (Math.abs(next.x - box.x) < 0.5 && Math.abs(next.y - box.y) < 0.5 && Math.abs(next.width - box.width) < 0.5 && Math.abs(next.height - box.height) < 0.5) {
      await clickCenter(page, next);
      return;
    }
    box = next;
  }
}

test("The Components page embeds the Osprey gallery [SHADCN-GALLERY-ONLY]", async ({ page }, testInfo) => {
  await trackWasmStarts(page);
  await page.addInitScript(() => localStorage.setItem("osprey-native-theme", "dark"));
  await open(page, "/shadcn/components/");
  await expect(page.getByRole("navigation", { name: "Primary" })).toBeVisible();
  await expect(page.locator("main iframe")).toHaveCount(0);
  const gallery = galleryOf(page);
  if (!process.env.SHADCN_GALLERY_BUNDLE) {
    const placeholder = page.locator("main > .site-container");
    await expect(placeholder).toContainText("The gallery is not here yet.");
    await expect(placeholder.getByRole("link", { name: "shadcn's own gallery" })).toHaveAttribute("href", "https://ui.shadcn.com/docs/components");
    await expect(placeholder.getByRole("link", { name: "Follow the port" })).toHaveAttribute("href", /docs\/plans\/shadcn-gallery\.md$/);
    await expect(placeholder.locator("[class*='ui-'], [data-style], canvas, button, input, select, textarea, details, dialog, pre, img")).toHaveCount(0);
    return;
  }
  // Until the wasm draws, a spinner holds the gallery's room and a screen reader hears that it is loading.
  await page.route("**/host.js", (route) => route.abort());
  await page.reload();
  const loading = gallery.getByRole("status").filter({ hasText: "Loading the gallery" });
  await expect(loading).toBeAttached();
  const spinner = loading.locator(".gallery-spinner");
  await expect(spinner).toBeVisible();
  expect((await loading.boundingBox())?.height).toBeGreaterThan(400);
  await expect(spinner).toHaveCSS("animation-name", "none");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(spinner).toHaveCSS("animation-name", "spin");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.unroute("**/host.js");
  await page.reload();
  const canvas = gallery.locator("canvas").first();
  await expect(canvas).toBeVisible();
  await expect(loading).toHaveCount(0);
  expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
  await expect.poll(() => canvasCorner(page, canvas)).toEqual([10, 10, 10, 255]);
  const accordion = gallery.getByRole("button", { name: staged("Accordion") });
  await expect(gallery.getByRole("button").and(gallery.locator(':not([role="scrollbar"] *)'))).toHaveCount(69);
  expect(await gallery.getByRole("button", { name: staged(".+") }).count()).toBeGreaterThan(60);
  for (const stage of ["Finished", "Working", "Partly working", "Not started"]) {
    expect(await gallery.getByRole("button", { name: staged(".+", stage) }).count(), stage).toBeGreaterThan(0);
  }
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
  // FerroUI's accessible button takes the pointer over the canvas, so a screen reader's click and a real mouse's each
  // open the page, and only once: one step back is the index again.
  for (const press of [() => accordion.dispatchEvent("click"), () => accordion.click()]) {
    await press();
    await expect(page).toHaveURL(/\/shadcn\/components\/base\/accordion\/$/);
    await expect(page).toHaveTitle("Accordion | Osprey Native");
    await expect(page.getByRole("heading", { name: "Accordion", level: 1 })).toHaveCount(1);
    await expect(gallery.getByRole("button", { name: "What are your shipping options?" })).toBeVisible();
    await page.goBack();
    await expect(page).toHaveTitle("Components | Osprey Native");
    await expect(page.getByRole("heading", { name: "Components", level: 1 })).toHaveCount(1);
    await expect(accordion).toBeVisible();
  }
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
    const gallery = galleryOf(page);
    await expect(gallery.locator("canvas").first()).toBeVisible();
    expect(await page.evaluate(() => window.galleryInstances)).toBe(1);
    const shipping = gallery.getByRole("button", { name: "What are your shipping options?" });
    const returns = gallery.getByRole("button", { name: "What is your return policy?" });
    await expect(gallery.getByRole("button", { name: "How can I contact customer support?" })).toBeVisible();
    const shippingPanel = () => verticalGap(shipping, returns);
    await expect.poll(shippingPanel).toBeGreaterThan(20);
    await expect(returns).toBeEnabled();
    await returns.dispatchEvent("click");
    await expect.poll(shippingPanel).toBeLessThan(5);
    await expect(shipping).toBeEnabled();
    await shipping.dispatchEvent("click");
    await expect.poll(shippingPanel).toBeGreaterThan(20);
    await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`${family}-accordion.png`) });
  }
  const gallery = galleryOf(page);
  const base = exactButton(gallery, "Base UI");
  const aria = exactButton(gallery, "React Aria");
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

for (const family of ["base", "aria", "radix"]) {
  test(`FerroUI WASM opens the largest ${family} articles [SHADCN-GALLERY-FERROUI]`, async ({ page }) => {
    const site = gallerySite();
    if (!site) return;
    const gallery = galleryOf(page);
    const firstTab = exactButton(gallery, "Base UI");
    const diagnostics = page.locator("#osprey-diagnostics");
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    for (const slug of ["chart", "code-block", "data-table", "message-scroller", "sidebar"]) {
      await test.step(`${family}/${slug}`, async () => {
        const url = new URL(`shadcn/components/${family}/${slug}/`, site);
        const response = await page.goto(url.href, { waitUntil: "domcontentloaded" });
        expect(response?.status(), url.pathname).toBe(200);
        await expect(firstTab.or(diagnostics.filter({ visible: true })).first()).toBeVisible();
        expect.soft(await diagnostics.textContent(), url.pathname).toBe("");
        if (await diagnostics.isVisible()) return;
        await expect(firstTab).toBeEnabled();
        await expect(gallery.locator("canvas")).toHaveCount(1);
      });
    }
    expect(errors).toEqual([]);
  });
}

test("FerroUI WASM paints the Accordion and handles accessible input [SHADCN-GALLERY-FERROUI]", async ({ page }, testInfo) => {
  const site = gallerySite();
  if (!site) return;
  const deployedSite = process.env.SHADCN_GALLERY_SITE_URL;
  await page.addInitScript(countDraws);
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
  const response = await page.goto(new URL("shadcn/components/base/accordion/", site).href);
  expect(response?.status()).toBe(200);
  const hostScript = page.locator('script[type="module"][src$="/host.js"]');
  await expect(hostScript).toHaveCount(1);
  const gallery = galleryOf(page);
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

  const shipping = exactButton(gallery, "What are your shipping options?");
  const returns = exactButton(gallery, "What is your return policy?");
  const support = exactButton(gallery, "How can I contact customer support?");
  await expect(shipping).toBeEnabled();
  await expect(returns).toBeEnabled();
  await expect(support).toBeEnabled();
  await expect.poll(() => verticalGap(shipping, returns)).toBeGreaterThan(20);
  const before = await renderer();
  const box = await returns.boundingBox();
  expect(box).not.toBeNull();
  // [SHADCN-ACCORDION-ROOM] The 384-point trigger has eight more points on each side for its focus ring.
  expect(Math.round(box.width)).toBe(400);
  await page.mouse.click(box.x + 3, box.y + box.height / 2);
  await expectAccordionState(shipping, returns, support, false, true, renderer, before);

  const moved = await returns.boundingBox();
  expect(moved).not.toBeNull();
  await page.mouse.click(moved.x + moved.width - 3, moved.y + moved.height / 2);
  await expect.poll(() => verticalGap(returns, support)).toBeLessThanOrEqual(5);

  const clicked = await renderer();
  await pressGalleryButton(page, gallery, shipping);
  await expectAccordionState(shipping, returns, support, true, false, renderer, clicked);
  expect((await renderer()).canvas2dDraws).toBe(0);
  await expect(canvas).toHaveCount(1);
  expect(errors).toEqual([]);
  await canvas.screenshot({ animations: "disabled", path: testInfo.outputPath("ferroui-accordion.png") });
});

async function expectAccordionState(shipping, returns, support, firstOpen, secondOpen, renderer, prev) {
  const first = () => verticalGap(shipping, returns);
  const second = () => verticalGap(returns, support);
  await (firstOpen ? expect.poll(first).toBeGreaterThan(20) : expect.poll(first).toBeLessThanOrEqual(5));
  await (secondOpen ? expect.poll(second).toBeGreaterThan(20) : expect.poll(second).toBeLessThanOrEqual(5));
  await expect.poll(async () => (await renderer()).glDraws).toBeGreaterThan(prev.glDraws);
}

function clipFrom(bounds, dx, dy, width, height) {
  return { x: Math.floor(bounds.x) + dx, y: Math.floor(bounds.y) + dy, width, height };
}

async function expectClipChanged(page, clip, before) {
  await expect.poll(async () => (await page.screenshot({ clip, scale: "css" })).equals(before)).toBe(false);
}

async function openGoldenPage(page, route, colorScheme) {
  const site = gallerySite();
  expect(site).not.toBeNull();
  await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
  const response = await page.goto(new URL(route, site).href);
  expect(response?.status()).toBe(200);
  return galleryOf(page);
}

function matchGalleryGoldens(shots, fixture) {
  const goldens = fileURLToPath(new URL(`./goldens/${fixture}/`, import.meta.url));
  const args = ["goldens", shots, goldens, "--allow", "0", "--shade", "0"];
  if (process.env.OSPREY_UPDATE_GOLDENS === "1") args.push("--update");
  execFileSync(process.env.OSPREY_NATIVE ?? "osprey-native", args, { stdio: "inherit" });
}

async function restoreGoldenScroll(page, button, scroll, y) {
  await page.mouse.move(300, 200);
  await page.evaluate((top) => window.scrollTo({ top, behavior: "instant" }), scroll);
  await expect.poll(async () => (await button.boundingBox())?.y).toBeCloseTo(y, 0);
}

const goldenThemes = process.env.SHADCN_GALLERY_GOLDENS === "1" ? ["light", "dark"] : [];
for (const colorScheme of goldenThemes) {
  test(`FerroUI WASM Copy Page goldens in ${colorScheme} [SHADCN-GALLERY-COPY-PAGE]`, async ({ page, context }, testInfo) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    const gallery = await openGoldenPage(page, "shadcn/components/base/popover/", colorScheme);
    const copy = exactButton(gallery, "Copy Page");
    await expect(copy).toBeVisible();
    const shots = testInfo.outputPath("shots");
    const capture = async (state, button) => {
      const bounds = await button.boundingBox();
      expect(bounds).not.toBeNull();
      await clipShot(page, shots, state, clipFrom(bounds, -14, -8, 216, 46));
      return bounds;
    };
    const bounds = await capture("ready", copy);
    const scroll = await page.evaluate(() => window.scrollY);
    await clickCenter(page, bounds);
    const copied = exactButton(gallery, "Page copied");
    await expect(copied).toBeVisible();
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toContain("title: Popover");
    await restoreGoldenScroll(page, copied, scroll, bounds.y);
    await capture("copied", copied);
    matchGalleryGoldens(shots, `copy-page/macos-26/${colorScheme}`);
  });

  for (const family of ["base", "aria", "radix"]) {
    test(`FerroUI WASM Accordion goldens in ${family} ${colorScheme} [SHADCN-ACCORDION-ROOM]`, async ({ page }, testInfo) => {
      const gallery = await openGoldenPage(page, `shadcn/components/${family}/accordion/`, colorScheme);
      const canvas = gallery.locator("canvas");
      const shipping = exactButton(gallery, "What are your shipping options?");
      const returns = exactButton(gallery, "What is your return policy?");
      await expect(shipping).toBeEnabled();
      const gap = () => verticalGap(shipping, returns);
      await expect.poll(gap).toBeGreaterThan(20);
      const bounds = await canvas.boundingBox();
      const shots = testInfo.outputPath("shots");
      const capture = async (state) => {
        // Browser focus can scroll the document. Keep the crop anchored to the same part of the canvas.
        const surface = await canvas.boundingBox();
        await clipShot(page, shots, state, { x: surface.x + 390, y: Math.ceil(surface.y) + 218, width: 660, height: 320 });
      };
      await capture("expanded");

      const trigger = await shipping.boundingBox();
      await clickCenter(page, trigger);
      await page.mouse.move(bounds.x + 300, bounds.y + 140);
      await expect.poll(gap).toBeLessThanOrEqual(5);
      await capture("closed");

      await focusGalleryButton(page, gallery, shipping);
      const application = gallery.getByRole("application");
      await page.keyboard.press("Tab");
      await expect(application).toHaveAttribute("aria-activedescendant", await returns.getAttribute("id"));
      await page.keyboard.press("Shift+Tab");
      await expect(application).toHaveAttribute("aria-activedescendant", await shipping.getAttribute("id"));
      await capture("keyboard-focus");
      await assertNoDiagnostics(page);

      matchGalleryGoldens(shots, `accordion/macos-26/${colorScheme}/${family}`);
    });
  }

  test(`FerroUI WASM Select goldens in ${colorScheme} [SHADCN-GALLERY-FERROUI]`, async ({ page }, testInfo) => {
    const gallery = await openGoldenPage(page, "shadcn/components/base/select/", colorScheme);
    const select = gallery.getByRole("button", { name: /^Select a fruit/ }).first();
    await select.scrollIntoViewIfNeeded();
    const trigger = await select.boundingBox();
    expect(trigger).not.toBeNull();
    const scroll = await page.evaluate(() => window.scrollY);
    const clip = clipFrom(trigger, -34, -140, 260, 315);
    const shots = testInfo.outputPath("shots");
    const capture = async (state, anchor) => {
      await restoreGoldenScroll(page, anchor, scroll, trigger.y);
      await page.mouse.move(clip.x - 10, trigger.y);
      await clipShot(page, shots, state, clip);
    };
    const choice = gallery.getByLabel("Blueberry", { exact: true }).first();
    const last = gallery.getByLabel("Pineapple", { exact: true }).first();

    await expect(last).toHaveCount(0);
    await capture("closed", select);
    await clickCenter(page, trigger);
    await expect(choice).toBeVisible();
    await expect(last).toBeVisible();
    await capture("open", select);
    const option = await choice.boundingBox();
    expect(option).not.toBeNull();
    await clickCenter(page, option);
    await expect(last).toHaveCount(0);
    const selected = gallery.getByRole("button", { name: /^Blueberry/ }).first();
    await expect(selected).toBeVisible();
    await capture("selected", selected);
    await assertNoDiagnostics(page);
    matchGalleryGoldens(shots, `select/macos-26/${colorScheme}`);
  });

  test(`FerroUI WASM Popover goldens in ${colorScheme} [SHADCN-GALLERY-PORT]`, async ({ page }, testInfo) => {
    const gallery = await openGoldenPage(page, "shadcn/components/base/popover/", colorScheme);
    const trigger = exactButton(gallery, "Open popover");
    const width = gallery.getByLabel("Width", { exact: true });
    const canvas = gallery.locator("canvas").first();
    await expect(trigger).toBeVisible();
    await expect(width).toHaveCount(0);
    const initialSurface = await canvas.boundingBox();
    expect(initialSurface).not.toBeNull();
    await page.evaluate((top) => window.scrollTo({ top, behavior: "instant" }), Math.max(0, Math.floor(initialSurface.y) + 40));
    const button = await trigger.boundingBox();
    expect(button).not.toBeNull();
    const shots = testInfo.outputPath("shots");
    const scroll = await page.evaluate(() => window.scrollY);
    const capture = async (state) => {
      await restoreGoldenScroll(page, trigger, scroll, button.y);
      const surface = await canvas.boundingBox();
      expect(surface).not.toBeNull();
      await clipShot(page, shots, state, { x: 428, y: Math.ceil(surface.y) + 180, width: 584, height: 430 });
    };
    await capture("closed");
    await pressGalleryButton(page, gallery, trigger);
    await expect(width).toBeVisible();
    await expect(gallery.getByLabel("Height", { exact: true })).toBeVisible();
    await capture("open");
    await page.mouse.click(button.x - 195, button.y + 12);
    await expect(width).toHaveCount(0);
    await capture("dismissed");
    await assertNoDiagnostics(page);
    matchGalleryGoldens(shots, `popover/macos-26/${colorScheme}`);
  });

  test(`FerroUI WASM Direction goldens in ${colorScheme} [SHADCN-GALLERY-SAME]`, async ({ page }, testInfo) => {
    const gallery = await openGoldenPage(page, "shadcn/components/base/direction/", colorScheme);
    const email = gallery.getByLabel("البريد الإلكتروني", { exact: true }).first();
    await expect(email).toBeVisible();
    await expect(exactButton(gallery, "تسجيل الدخول").first()).toBeVisible();
    const initialField = await email.boundingBox();
    expect(initialField).not.toBeNull();
    await page.evaluate((top) => window.scrollTo({ top, behavior: "instant" }), Math.max(0, Math.floor(initialField.y) - 293));
    const field = await email.boundingBox();
    expect(field).not.toBeNull();
    const shots = testInfo.outputPath("shots");
    await clipShot(page, shots, "arabic-form", clipFrom(field, -24, -133, 400, 278));
    await assertNoDiagnostics(page);
    matchGalleryGoldens(shots, `direction/macos-26/${colorScheme}`);
  });

  test(`FerroUI WASM source disclosure goldens in ${colorScheme} [SHADCN-GALLERY-CODE]`, async ({ page }, testInfo) => {
    const gallery = await openGoldenPage(page, "shadcn/components/base/accordion/", colorScheme);
    const view = exactButton(gallery, "View Code, accordion-demo");
    const copy = exactButton(gallery, "Copy code, accordion-demo");
    const canvas = gallery.locator("canvas");
    const initialSurface = await canvas.boundingBox();
    expect(initialSurface).not.toBeNull();
    await page.evaluate((top) => window.scrollTo({ top, behavior: "instant" }), Math.max(0, Math.ceil(initialSurface.y) + 400));
    const button = await view.boundingBox();
    expect(button).not.toBeNull();
    const shots = testInfo.outputPath("shots");
    const capture = async (state, height) => {
      const surface = await canvas.boundingBox();
      await clipShot(page, shots, state, { x: surface.x + 390, y: Math.ceil(surface.y) + 525, width: 660, height });
    };
    await capture("collapsed", 106);
    await clickCenter(page, button);
    await expect(copy).toBeVisible();
    await page.mouse.move(300, 200);
    await capture("expanded", 325);
    matchGalleryGoldens(shots, `source/macos-26/${colorScheme}`);
  });
}

test("The component index and Popover copy their own pinned pages from the FerroUI canvas [SHADCN-GALLERY-COPY-PAGE]", async ({ page, context }) => {
  if (!gallerySite()) return;
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  for (const [route, title, markers] of [
    ["", "Components", ["## New Components", "## All Components", "https://ui.shadcn.com/docs/components/popover"]],
    ["base/popover/", "Popover", ["ComponentPreview", "popover-demo", "## Installation", "## Usage"]],
  ]) {
    const gallery = await openGoldenPage(page, `shadcn/components/${route}`, "light");
    await expect(page.getByRole("heading", { name: title, level: 1, exact: true })).toBeVisible();
    const application = gallery.getByRole("application");
    const copy = exactButton(gallery, "Copy Page");
    await expect(copy).toBeVisible();
    await page.getByRole("complementary", { name: "Drawn by FerroUI" }).getByRole("link", { name: "FerroUI on GitHub", exact: true }).focus();
    await page.keyboard.press("Tab");
    await expect(application).toBeFocused();
    await expect.poll(async () => {
      const [active, peer] = await Promise.all([application.getAttribute("aria-activedescendant"), copy.getAttribute("id")]);
      return active !== null && active === peer;
    }).toBe(true);
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(new RegExp(`/shadcn/components/${route}$`));
    await expect(exactButton(gallery, "Page copied")).toBeVisible();
    const read = () => page.evaluate(() => navigator.clipboard.readText());
    await expect.poll(read).toMatch(new RegExp(`^---\\ntitle: ${title}\\n`));
    const markdown = await read();
    for (const marker of markers) expect(markdown).toContain(marker);
    await expect(gallery.locator("canvas").first()).toBeVisible();
  }
});

test("Osprey WASM reveals and copies the source of the running Accordion and Select [SHADCN-GALLERY-CODE]", async ({ page, context }, testInfo) => {
  if (!process.env.SHADCN_GALLERY_BUNDLE) return;
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  for (const [slug, marker] of [["accordion", "module AccordionDemo"], ["select", "module SelectDemo"]]) {
    await open(page, `/shadcn/components/base/${slug}/`);
    const gallery = galleryOf(page);
    const view = exactButton(gallery, `View Code, ${slug}-demo`);
    const copy = exactButton(gallery, `Copy code, ${slug}-demo`);
    await expect(copy).toHaveCount(0);
    await expect(view).toBeVisible();
    await pressGalleryButton(page, gallery, view);
    await expect(view).toHaveCount(0);
    await copy.scrollIntoViewIfNeeded();
    const bounds = await copy.boundingBox();
    expect(bounds).not.toBeNull();
    await clickCenter(page, bounds);
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toContain(marker);
    const source = await page.evaluate(() => navigator.clipboard.readText());
    // The panel shows the example's own Osprey file, which names the upstream example it ports.
    expect(source).toContain(`examples/base/${slug}-demo.tsx`);
    expect(source).not.toContain('Success("');
    await testInfo.attach(`${slug}.ospml`, { body: source, contentType: "text/plain" });
  }
  await open(page, "/shadcn/components/base/data-table/");
  const gallery = galleryOf(page);
  await expect(exactButton(gallery, "Base UI")).toBeEnabled();
  await expect(exactButton(gallery, "View Code, data-table-demo")).toHaveCount(0);
});

test("FerroUI WASM paints popup controls, dismisses them, and keeps a selected value [SHADCN-GALLERY-FERROUI]", async ({ page }) => {
  const site = gallerySite();
  if (!site) return;
  const gallery = galleryOf(page);

  // The last two: what a key that opens the popup moves to, and where the down arrow goes from there (#98).
  for (const [component, triggerName, actionName, hiddenName, afterName, landsOn, thenOn] of [
    ["dropdown-menu", /^Open$/, /^Profile/, /^Profile/, /^Open$/, /^Profile/, /^Billing/],
    ["dialog", /^Open Dialog$/, /^Cancel$/, /^Save changes$/, /^Open Dialog$/],
    ["select", /^Select a fruit/, /^Blueberry$/, /^Pineapple$/, /^Blueberry/, /^Blueberry/, /^Grapes/],
  ]) {
    const response = await page.goto(new URL(`shadcn/components/base/${component}/`, site).href);
    expect(response?.status()).toBe(200);
    const trigger = gallery.getByRole("button", { name: triggerName }).first();
    const action = gallery.getByLabel(actionName).first();
    await trigger.scrollIntoViewIfNeeded();
    await expect(action).toHaveCount(0);
    const bounds = await trigger.boundingBox();
    expect(bounds).not.toBeNull();
    const clip = { x: bounds.x, y: bounds.y + bounds.height + 4, width: 160, height: 56 };
    const before = await page.screenshot({ clip, scale: "css" });

    await clickCenter(page, bounds);
    await expect(action).toBeVisible();
    await expectClipChanged(page, clip, before);
    await clickSettled(page, action);
    await expect(gallery.getByLabel(hiddenName)).toHaveCount(0);
    const updated = gallery.getByRole("button", { name: afterName }).first();
    await expect(updated).toBeVisible();
    await pressGalleryButton(page, gallery, updated);
    await expect(gallery.getByLabel(hiddenName)).toBeVisible();
    if (landsOn) {
      await expect.poll(() => activeItem(gallery)).toMatch(landsOn);
      await page.keyboard.press("ArrowDown");
      await expect.poll(() => activeItem(gallery)).toMatch(thenOn);
      await page.keyboard.press("ArrowUp");
      await expect.poll(() => activeItem(gallery)).toMatch(landsOn);
    }
    await page.keyboard.press("Escape");
    await expect(gallery.getByLabel(hiddenName)).toHaveCount(0);
    await expect(gallery.getByRole("application")).toHaveAttribute("aria-activedescendant", await updated.getAttribute("id"));
    await assertNoDiagnostics(page);
  }
});

test("FerroUI WASM handles right-click context menus, ?example= collapsible keyboard toggle, and Unicode text editing (#97, #109)", async ({ page }) => {
  const site = gallerySite();
  if (!site) return;
  const gallery = galleryOf(page);

  // #109: ?example=collapsible-settings opens and closes by pointer, Enter and Space without losing focus.
  await page.goto(new URL("shadcn/components/?example=collapsible-settings", site).href);
  const toggle = exactButton(gallery, "Toggle corner radius settings");
  const rx2 = exactButton(gallery, "Radius X 2");
  const ry2 = exactButton(gallery, "Radius Y 2");
  await expect(toggle).toBeVisible();
  await expect(rx2).toHaveCount(0);
  await clickCenter(page, await toggle.boundingBox());
  await expect(rx2).toBeVisible();
  await expect(ry2).toBeVisible();
  await clickCenter(page, await toggle.boundingBox());
  await expect(rx2).toHaveCount(0);
  const application = gallery.getByRole("application");
  await application.focus();
  const toggleId = await toggle.getAttribute("id");
  for (let i = 0; i < 8; i += 1) {
    if (await application.getAttribute("aria-activedescendant") === toggleId) break;
    await page.keyboard.press("Tab");
  }
  await expect(application).toHaveAttribute("aria-activedescendant", toggleId);
  await page.keyboard.press("Enter");
  await expect(rx2).toBeVisible();
  await expect(ry2).toBeVisible();
  await expect(application).toHaveAttribute("aria-activedescendant", await toggle.getAttribute("id"));
  await page.keyboard.press("Space");
  await expect(rx2).toHaveCount(0);
  await expect(ry2).toHaveCount(0);

  // Context Menu: left click leaves closed; right click opens menu; Escape dismisses.
  await page.goto(new URL("shadcn/components/?example=context-menu-demo", site).href);
  const ctxTrigger = exactButton(gallery, "Right click here");
  const backItem = gallery.getByLabel("Back⌘[", { exact: true });
  await expect(ctxTrigger).toBeVisible();
  const ctxBox = await ctxTrigger.boundingBox();
  await clickCenter(page, ctxBox);
  await expect(backItem).toHaveCount(0);
  await page.mouse.click(ctxBox.x + ctxBox.width / 2, ctxBox.y + ctxBox.height / 2, { button: "right" });
  await expect(backItem).toBeVisible();
  await expect(gallery.getByLabel("Show Bookmarks", { exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(backItem).toHaveCount(0);

  // #97: typing "Ada, É!" and deleting with Backspace works in Input, Textarea and Combobox.
  const typeWithAccent = async (text) => {
    for (const ch of text) {
      if (ch.charCodeAt(0) < 128) {
        await page.keyboard.type(ch);
      } else {
        await page.evaluate((key) => {
          const target = document.activeElement ?? document.body;
          target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
          target.dispatchEvent(new KeyboardEvent("keyup", { key, bubbles: true, cancelable: true }));
        }, ch);
      }
    }
  };
  for (const [slug, fieldLabel] of [["input", "API Key"], ["textarea", "Type your message here."]]) {
    await page.goto(new URL(`shadcn/components/base/${slug}/`, site).href);
    const field = gallery.getByRole("button", { name: fieldLabel, exact: true }).first();
    await expect(field).toBeVisible();
    await field.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await clickCenter(page, await field.boundingBox());
    await typeWithAccent("Ada, É!");
    await expect(gallery.getByRole("button", { name: `${fieldLabel}, Ada, É!`, exact: true }).first()).toBeVisible();
    await page.keyboard.press("Backspace");
    await expect(gallery.getByRole("button", { name: `${fieldLabel}, Ada, É`, exact: true }).first()).toBeVisible();
  }
  await page.goto(new URL("shadcn/components/base/combobox/", site).href);
  const combo = exactButton(gallery, "Select a framework");
  await expect(combo).toBeVisible();
  await combo.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
  await clickCenter(page, await combo.boundingBox());
  await page.keyboard.type("nex");
  await expect(gallery.getByLabel("Next.js", { exact: true }).first()).toBeVisible();
  await expect(gallery.getByLabel("Remix", { exact: true })).toHaveCount(0);
  await assertNoDiagnostics(page);
});

test("Tab enters and leaves the FerroUI canvas in both directions [UI-MACHINE-A11Y]", async ({ page }, testInfo) => {
  if (!process.env.SHADCN_GALLERY_BUNDLE) return;
  await open(page, "/shadcn/components/base/accordion/");
  const gallery = galleryOf(page);
  const application = gallery.getByRole("application");
  const controls = gallery.getByRole("button").and(gallery.locator(':not([role="scrollbar"] *)'));
  await expect(exactButton(gallery, "What are your shipping options?")).toBeVisible();
  const peers = await controls.all();
  const ids = await Promise.all(peers.map((peer) => peer.getAttribute("id")));
  const previous = page.getByRole("complementary", { name: "Drawn by FerroUI" }).getByRole("link", { name: "FerroUI on GitHub", exact: true });
  const following = page.getByRole("region", { name: "Credit where it belongs" }).getByRole("link", { name: "shadcn/ui", exact: true });
  await previous.focus();
  for (const [index, id] of ids.entries()) {
    const bounds = index < 6 ? await peers[index].boundingBox() : null;
    const clip = bounds && { x: bounds.x - 3, y: bounds.y - 3, width: bounds.width + 6, height: bounds.height + 6 };
    const before = clip && await page.screenshot({ clip, scale: "css" });
    await page.keyboard.press("Tab");
    await expect(application).toHaveAttribute("aria-activedescendant", id);
    if (clip) {
      await expectClipChanged(page, clip, before);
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
    const gallery = galleryOf(page);
    await open(page, `/shadcn/components/${family}/button/`);
    const button = exactButton(gallery, "Button");
    const submit = exactButton(gallery, "Submit");
    await expect(button).toBeEnabled();
    await expect(submit).toBeVisible();
    const [first, second] = await Promise.all([button.boundingBox(), submit.boundingBox()]);
    expect(second.y).toBeCloseTo(first.y, 0);
    expect(second.x - first.x - first.width).toBeCloseTo(8, 0);
    await button.dispatchEvent("click");
    await expect(exactButton(gallery, "Destructive")).toBeVisible();
    if (family === "base") await page.screenshot({ animations: "disabled", path: testInfo.outputPath("button.png") });
    await open(page, `/shadcn/components/${family}/badge/`);
    const surface = gallery.locator("canvas").first();
    await expect(surface).toBeVisible();
    if (family === "base") await page.screenshot({ animations: "disabled", path: testInfo.outputPath("badge.png") });
  }
});

test("Every link answers the keyboard by its plain name, and the page prints what the package answers", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  for (const where of ["/shadcn/", "/shadcn/start/"]) {
    for (const scheme of ["light", "dark"]) {
      await open(page, where, scheme);
      for (const link of await page.locator("main a[href]:visible, .section-nav a").all()) {
        const name = (await link.textContent()).trim();
        expect(name, "every link has a name").toBeTruthy();
        await page.keyboard.press("Tab");
        await link.focus();
        const ring = await link.evaluate((one) => {
          const style = getComputedStyle(one);
          const under = window.probe.behind(one.parentElement);
          return { width: Number.parseFloat(style.outlineWidth), style: style.outlineStyle, ratio: window.probe.ratio(window.probe.paint(...under, style.outlineColor), window.probe.paint(...under)) };
        });
        expect(ring.style, `${name} shows focus`).not.toBe("none");
        expect(ring.width, name).toBeGreaterThanOrEqual(2);
        expect(ring.ratio, `${name}: focus ring`).toBeGreaterThanOrEqual(3);
      }
    }
  }
  await open(page, "/shadcn/");
  const [call, answer] = await page.locator("main pre").allTextContents();
  const expression = fs.readFileSync(path.join(contractProject, "button.ospml"), "utf8").split("export button () =")[1];
  expect(call.trim().replace(/\s+/g, " ")).toBe(expression.trim().replace(/\s+/g, " "));
  const { button } = websiteContract();
  const [size, line, weight] = button.text;
  expect(answer.trim().split("\n").map((one) => one.replace(/ +/, "="))).toEqual([
    `paint=${button.paint}`, `ink=${button.ink}`, `corners=${button.corners}`, `height=${button.height}`,
    `padding=${button.padding.join(" ")}`, `text=${size} / ${line}, weight ${weight}`]);
});
