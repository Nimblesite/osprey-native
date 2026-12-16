// The /shadcn/ page until the gallery arrives [SHADCN-GALLERY-ONLY]: it says so, it fakes nothing, and it reads well.
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";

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
    if (!walker.currentNode.textContent.trim() || !element.checkVisibility() || element.closest("script, option, progress, .visually-hidden")) continue;
    const under = window.probe.behind(element);
    found.push({ text: walker.currentNode.textContent.trim().slice(0, 40), ratio: window.probe.ratio(window.probe.paint(...under, getComputedStyle(element).color), window.probe.paint(...under)) });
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

test("The shadcn page opens from the Design Systems menu, says the gallery is not here yet, and shows no imitation of it", async ({ page, request }, testInfo) => {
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
  await expect(page.locator("h1")).toHaveText("shadcn for Osprey");

  const sitemap = await (await request.get(`${serverHandle.url}/sitemap.xml`)).text();
  expect(sitemap).toContain("<loc>https://nimblesite.github.io/osprey-native/shadcn/</loc>");
  for (const gone of ["/shadcn/components/", "/shadcn/start/", "/css/shadcn.css"]) {
    expect(sitemap).not.toContain(gone);
    expect((await request.get(`${serverHandle.url}${gone}`)).status(), `${gone} is gone`).toBe(404);
  }

  const main = page.locator("main");
  await expect(main).toContainText("The gallery is not here yet.");
  await expect(main.getByRole("link", { name: "shadcn's component gallery" })).toHaveAttribute("href", "https://ui.shadcn.com/docs/components");
  await expect(main.getByRole("link", { name: "Follow the port" })).toHaveAttribute("href", /docs\/plans\/shadcn-gallery\.md$/);
  await expect(main.locator("button, input, select, textarea, details, dialog, progress, [popover], [role=tab], [role=switch]"), "no hand-made controls").toHaveCount(0);
  await expect(page.locator("[class^='ui-'], [class*=' ui-'], [data-section]"), "no copied styles").toHaveCount(0);
  await expect(main.locator("pre"), "no untyped samples").toHaveCount(0);
  for (const shot of await main.locator("img").all()) {
    await shot.scrollIntoViewIfNeeded();
    await expect.poll(() => shot.evaluate((one) => one.complete && one.naturalWidth === Number(one.getAttribute("width"))), { message: await shot.getAttribute("alt") }).toBe(true);
  }

  for (const scheme of ["light", "dark"]) {
    for (const [width, height] of [[1440, 900], [375, 812], [900, 800]]) {
      await page.setViewportSize({ width, height });
      await open(page, "/shadcn/", scheme);
      await expect(page.locator("h1")).toHaveCount(1);
      expect(await fits(page), `${scheme} fits ${width}px`).toBe(true);
      const worst = await contrasts(page);
      expect(worst.length).toBeGreaterThan(20);
      expect(worst.filter((one) => one.ratio < 4.5), `${scheme} ${width}px: text under 4.5:1`).toEqual([]);
      await page.screenshot({ animations: "disabled", path: testInfo.outputPath(`shadcn-${scheme}-${width}.png`), fullPage: true });
    }
  }
  expect(errors).toEqual([]);
});
