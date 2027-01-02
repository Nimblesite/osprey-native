import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";
import * as coverage from "./coverage.mjs";


const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = path.resolve(root, "../../..");

let serverHandle;

test.beforeAll(async () => {
  serverHandle = await startServer(0);
});

test.afterAll(async () => {
  if (serverHandle?.server) {
    await new Promise((resolve) => serverHandle.server.close(resolve));
  }
  coverage.write(root);
});

// The body of a file the site serves, which must answer 200.
async function served(request, path) {
  const answer = await request.get(`${serverHandle.url}${path}`);
  expect(answer.status(), path).toBe(200);
  return answer.text();
}

// The page wears `mode` and its button says so.
async function wears(page, mode, label) {
  await expect(page.locator("html")).toHaveAttribute("data-theme", mode);
  await expect(page.locator("#theme-label")).toHaveText(`Theme: ${label}`);
}

test("Perception shows Instrument mode and its live cutoff sweep", async ({ page, request }) => {
  await page.goto(serverHandle.url);
  const closeup = page.locator(".device-desktop video");
  await expect(closeup).toHaveAccessibleName("Melt Lead instrument panel in Perception Studio");
  await expect(closeup).toHaveJSProperty("muted", false);
  await closeup.evaluate(video => video.play());
  await expect.poll(() => closeup.evaluate(video => video.currentTime)).toBeGreaterThan(0.2);
  expect(await closeup.evaluate(video => { video.pause(); return video.duration; })).toBeCloseTo(24, 1);
  await page.getByRole("tab", { name: "Custom Canvas" }).click();
  const panel = page.getByRole("img", { name: /Circuit instrument panel/ });
  await panel.scrollIntoViewIfNeeded();
  await expect(panel).toHaveJSProperty("naturalWidth", 1200);
  const studio = page.getByLabel("Perception Studio instrument controls", { exact: true });
  await expect(studio).toHaveJSProperty("muted", false);
  const captions = await served(request, await studio.locator("track").getAttribute("src"));
  expect(captions.split("\n\n")[1]).toContain("This is Perception Studio");
  expect(captions).toContain("Airlock Nine");
  expect(captions).toContain("Melt Lead");
  expect(captions).toContain("instrument panel");
  expect(captions).toContain("Cutoff down");
  const [voice, timeline, before, narration, closed, open] = await studio.evaluate(async video => {
    const bytes = await (await fetch(video.currentSrc)).arrayBuffer();
    const context = new OfflineAudioContext(2, 1, 48000);
    const audio = await context.decodeAudioData(bytes);
    const samples = audio.getChannelData(0);
    return [1, 11, 21, 25, 27, 30].map(second =>
      samples.subarray(second * audio.sampleRate, (second + 1) * audio.sampleRate)
        .reduce((peak, value) => Math.max(peak, Math.abs(value)), 0));
  });
  expect(voice).toBeGreaterThan(0.01);
  expect(timeline).toBeGreaterThan(0.01);
  expect(narration).toBeGreaterThan(0.1);
  expect(closed).toBeGreaterThan(0.005);
  expect(Math.min(before, open)).toBeGreaterThan(1.5 * closed);
});

// Opens the home page, watched for coverage, and answers every script error and failed request from then on.
async function opensHome(page) {
  await coverage.watch(page);
  const errors = [];
  page.on("pageerror", (err) => errors.push(err.message));
  page.on("response", (res) => {
    if (res.status() >= 400) errors.push(`HTTP ${res.status()} for ${res.url()}`);
  });
  await page.goto(serverHandle.url, { waitUntil: "networkidle" });
  return errors;
}

// The journey broke nothing, and its coverage is kept.
async function endsClean(page, errors) {
  expect(errors).toEqual([]);
  await coverage.collect(page);
}

test("Osprey Native website renders cleanly with flagship media, logo/favicon, and passes interactive journeys", async ({ page, request }) => {
  const errors = await opensHome(page);
  expect(await page.evaluate(() => window.scrollY), "page opens at top of hero").toBe(0);
  const stageBox = await page.locator(".device-stage").boundingBox();
  expect(stageBox.y + stageBox.height, "entire hero device stage fits above the 900px fold").toBeLessThanOrEqual(900);

  // 1. Metadata, landmarks, headings, logo, favicon, and content-hashed assets
  await expect(page.locator('meta[name="color-scheme"]')).toHaveAttribute("content", "light dark");
  await expect(page.locator("h1")).toHaveCount(1);
  await expect(page.locator("h1")).toHaveText("Build native apps for any device.");
  await expect(page.locator('meta[name="description"]')).toHaveAttribute("content", /^Build native apps for any device: /);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute("href", "https://nimblesite.github.io/osprey-native/");
  await expect(page.locator('meta[property="og:site_name"]')).toHaveAttribute("content", "Osprey Native");
  await expect(page.locator('meta[property="og:type"]')).toHaveAttribute("content", "website");
  await expect(page.locator('meta[property="og:url"]')).toHaveAttribute("content", "https://nimblesite.github.io/osprey-native/");
  await expect(page.locator('meta[name="twitter:card"]')).toHaveAttribute("content", "summary");
  await expect(page.locator("header, nav[aria-label='Primary'], main, footer")).toHaveCount(4);
  await expect(page.locator(".footer-note")).toContainText("NIMBLESITE PTY LTD");
  await expect(page.locator('.footer-note a[href="https://nimblesite.co"]')).toHaveText("NIMBLESITE PTY LTD");
  await expect(page.locator('.footer-links a[href="https://github.com/Nimblesite/osprey-native/tree/main/src/osprey/packages/uitest"]')).toHaveText("@osprey/uitest Package");

  const robotsText = await served(request, "/robots.txt");
  expect(robotsText).toContain("Allow: /");
  expect(robotsText).toContain("Sitemap: https://nimblesite.github.io/osprey-native/sitemap.xml");

  const sitemapText = await served(request, "/sitemap.xml");
  for (const expectedLoc of [
    "https://nimblesite.github.io/osprey-native/",
    "https://nimblesite.github.io/osprey-native/docs/",
    "https://nimblesite.github.io/osprey-native/docs/host-kits/",
    "https://nimblesite.github.io/osprey-native/docs/host-ferroui/",
    "https://nimblesite.github.io/osprey-native/blog/",
  ]) {
    expect(sitemapText, expectedLoc).toContain(`<loc>${expectedLoc}</loc>`);
  }

  const faviconHref = await page.locator('link[rel="icon"]').getAttribute("href");
  expect(faviconHref).toMatch(/^\/assets\/brand\/favicon\.svg\?v=[0-9a-f]{12}$/);
  await served(request, faviconHref);

  const cssHrefs = await page.locator('link[rel="stylesheet"]').evaluateAll((els) => els.map((e) => e.getAttribute("href")));
  expect(cssHrefs.length).toBe(7);
  for (const href of cssHrefs) {
    expect(href).toMatch(/^\/css\/[a-z]+\.css\?v=[0-9a-f]{12}$/);
  }
  const navLabels = await page.locator('nav[aria-label="Primary"] a').allTextContents();
  expect(navLabels).toEqual(["Features", "Showcase", "Compare", "shadcn", "Blog", "Docs", "GitHub"]);
  const jsSrc = await page.locator("script[src]").getAttribute("src");
  expect(jsSrc).toMatch(/^\/js\/site\.js\?v=[0-9a-f]{12}$/);

  // 2. Flagship screenshots load cleanly; no toy Tally/Flock screenshots on homepage
  const allImgSrcs = await page.locator("img").evaluateAll((els) => els.map((e) => e.getAttribute("src") || ""));
  expect(allImgSrcs.some((s) => /tally|flock/i.test(s))).toBe(false);

  const visibleImgs = page.locator("img:visible");
  const visibleCount = await visibleImgs.count();
  expect(visibleCount).toBeGreaterThanOrEqual(8);
  for (let i = 0; i < visibleCount; i++) {
    const img = visibleImgs.nth(i);
    await img.scrollIntoViewIfNeeded();
    const naturalWidth = await img.evaluate((el) =>
      el.complete && el.naturalWidth > 0
        ? el.naturalWidth
        : new Promise((resolve) => {
            el.addEventListener("load", () => resolve(el.naturalWidth), { once: true });
            el.addEventListener("error", () => resolve(0), { once: true });
          })
    );
    expect(naturalWidth, `visible image ${i} loaded`).toBeGreaterThan(0);
  }

  // 3. Playable videos have posters and English WebVTT caption tracks
  const videos = page.locator("video");
  await expect(videos).toHaveCount(4);
  for (let i = 0; i < 4; i++) {
    const poster = await videos.nth(i).getAttribute("poster");
    expect(poster).toMatch(/^\/assets\/videos\/.+\.jpg$/);
    await served(request, poster);
    await expect(videos.nth(i).locator('track[kind="captions"]')).toHaveCount(1);
  }

  // 4. Dual-engine rendering mode switcher (Native Platform Controls <-> Custom Canvas) & no FerroUI jargon on front page
  await expect(page.locator("main")).not.toContainText("FerroUI");
  const modeNative = page.getByRole("tab", { name: "Native Platform Controls" });
  const modeCanvas = page.getByRole("tab", { name: "Custom Canvas" });
  await expect(modeNative).toHaveAttribute("aria-selected", "true");
  await modeCanvas.click();
  await expect(modeCanvas).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("tabpanel", { name: "Custom Canvas" })).toContainText("Sherbet Signal");
  await modeNative.click();

  // 5. Syntax flavor tabs: fixed box height across all tabs + syntax highlighting + keyboard arrows
  const codeWin = page.locator("#flavors .code-window");
  const initialBox = await codeWin.boundingBox();
  await expect(codeWin.locator(".tok-kw").first()).toBeVisible();

  const tabDefault = page.getByRole("tab", { name: "Default (.osp)" });
  const tabMl = page.getByRole("tab", { name: "ML (.ospml)" });
  const tabPython = page.getByRole("tab", { name: "Python" });
  const tabTs = page.getByRole("tab", { name: "TypeScript" });
  const tabRoadmap = page.getByRole("tab", { name: "Dart & Kotlin" });
  // `tab` is selected, its panel `name` shows each of `texts`, and the code window kept its height.
  const showsTab = async (tab, name, ...texts) => {
    await expect(tab).toHaveAttribute("aria-selected", "true");
    for (const text of texts) await expect(page.getByRole("tabpanel", { name })).toContainText(text);
    expect((await codeWin.boundingBox()).height).toBeCloseTo(initialBox.height, 0);
  };

  await showsTab(tabDefault, "Default (.osp)", "Signal<Accounts>.read()");

  await tabDefault.focus();
  await page.keyboard.press("ArrowRight");
  await showsTab(tabMl, "ML (.ospml)", "Keyed::region");

  await tabPython.click();
  await showsTab(tabPython, "Python", "# osprey: flavor=python");

  await tabTs.click();
  await showsTab(tabTs, "TypeScript", "// osprey: flavor=typescript");

  await page.keyboard.press("End");
  await showsTab(tabRoadmap, "Dart & Kotlin", "Dart Flavor", "Kotlin Flavor");

  // 6. Features nav link points to real #features section & Accessibility band renders @osprey/uitest snippet
  await expect(page.locator('nav[aria-label="Primary"] a', { hasText: "Features" })).toHaveAttribute("href", "/#features");
  await expect(page.locator("#features h2")).toContainText("Everything you need");
  await expect(page.locator("#accessibility")).toContainText('tapAt ("Volume", 0.5)');

  // 7. Theme Toggle switches cleanly between Light and Dark surfaces and persists across navigation
  const themeBtn = page.locator("#theme-toggle");
  const themeLabel = page.locator("#theme-label");
  await themeBtn.click(); // Light
  await wears(page, "light", "Light");
  const lightBg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);

  // Navigate to /docs/ and verify Light theme + button label persist
  await coverage.checkpoint(page);
  await page.locator('nav[aria-label="Primary"] a[href="/docs/"]').click();
  await expect(page).toHaveURL(/\/docs\/$/);
  await wears(page, "light", "Light");
  await expect(themeBtn).toHaveAccessibleName("Theme: Light");

  await themeBtn.click(); // Dark
  await wears(page, "dark", "Dark");
  await expect(page.locator("body")).not.toHaveCSS("background-color", lightBg);

  // Navigate back home and verify Dark theme + button label persist
  await coverage.checkpoint(page);
  await page.locator(".site-brand").click();
  await expect(page).toHaveURL(`${serverHandle.url}/`);
  await wears(page, "dark", "Dark");

  await themeBtn.click(); // Auto
  await expect(page.locator("html")).not.toHaveAttribute("data-theme");
  await expect(themeLabel).toHaveText("Theme: Auto");

  // 8. Comparison table column order (Osprey Native, Flutter, React Native, CMP) & zero overflow
  const colHeaders = await page.locator(".compare-table thead th").allTextContents();
  expect(colHeaders).toEqual(["Capability", "Osprey Native", "Flutter", "React Native", "Compose Multiplatform (CMP)"]);

  for (const width of [1440, 375]) {
    await page.setViewportSize({ width, height: 900 });
    const fits = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
    expect(fits, `no horizontal overflow at ${width}px`).toBe(true);
  }

  const theadDisplay = await page.locator(".compare-table thead").evaluate((el) => getComputedStyle(el).display);
  expect(theadDisplay).toBe("none");

  await endsClean(page, errors);
});

test("The docs open from the phone menu and the sidebar, play the bridge film and lead from install to a host", async ({ page, request }) => {
  await page.setViewportSize({ width: 375, height: 812 });
  const errors = await opensHome(page);
  // The collapsed `toggle` opens `panel`, whose `link` leads to `url` headed `heading`.
  const opensMenu = async (toggle, panel, link, url, heading) => {
    await expect(page.locator(toggle)).toBeVisible();
    await expect(page.locator(panel)).toBeHidden();
    await page.locator(toggle).click();
    await expect(page.locator(toggle)).toHaveAttribute("aria-expanded", "true");
    await expect(page.locator(panel)).toBeVisible();
    await coverage.checkpoint(page);
    await page.locator(link).click();
    await expect(page).toHaveURL(url);
    await expect(page.locator("article h1")).toHaveText(heading);
  };
  await opensMenu("#nav-toggle", "#primary-nav", '#primary-nav a[href="/docs/"]', /\/docs\/$/, "Osprey Native Documentation");

  // Mobile docs submenu starts collapsed and opens on click
  await opensMenu("#docs-menu-toggle", "#docs-nav-panel", '.docs-nav-list a[href="/docs/bridge/"]', /\/docs\/bridge\/$/, "The Shared-Memory Bridge");
  const bridgeFilm = page.locator("article figure.video-card video");
  await expect(bridgeFilm).toHaveAttribute("poster", "/assets/videos/osprey-native-bridge-poster.jpg");
  await expect(bridgeFilm.locator('track[kind="captions"]')).toHaveAttribute("src", "/assets/videos/osprey-native-bridge.en.vtt");
  await expect(bridgeFilm.locator('track[kind="chapters"]')).toHaveAttribute("src", "/assets/videos/osprey-native-bridge.chapters.vtt");
  for (const asset of ["osprey-native-bridge.mp4", "osprey-native-bridge-poster.jpg", "osprey-native-bridge.en.vtt", "osprey-native-bridge.chapters.vtt"]) {
    const response = await request.get(`${serverHandle.url}/assets/videos/${asset}`);
    expect(response.ok(), asset).toBe(true);
    expect((await response.body()).length, asset).toBeGreaterThan(200);
  }
  await bridgeFilm.evaluate(video => { video.muted = true; return video.play(); });
  await expect.poll(() => bridgeFilm.evaluate(video => video.currentTime)).toBeGreaterThan(0.2);
  expect(await bridgeFilm.evaluate(video => video.duration)).toBeGreaterThan(240);
  const docsMobileFits = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
  expect(docsMobileFits, "no horizontal overflow on mobile /docs/bridge/").toBe(true);

  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(page.locator("#docs-menu-toggle")).toBeHidden();
  await expect(page.locator("#docs-nav-panel")).toBeVisible();
  await expect(page.locator('nav[aria-label="Primary"] a[aria-current="page"]')).toHaveText("Docs");

  // Get a Host: reached from the sidebar, names every host and command, documents native.toml, and chains install -> host kits -> views
  await page.locator('.docs-nav-list a[href="/docs/host-kits/"]').click();
  await expect(page).toHaveURL(/\/docs\/host-kits\/$/);
  await expect(page.locator("article h1")).toHaveText("Get a Host");
  await expect(page.locator('.docs-nav-list a[aria-current="page"]')).toHaveText("Get a Host");
  const kits = page.locator("article");
  await expect(kits).not.toContainText("first release pending");
  await expect(kits).toContainText("native.toml");
  await expect(kits.locator("pre").first()).toContainText("osprey-native new my-app");
  await expect(kits.locator("pre").first()).toContainText("osprey-native run");
  await expect(kits.locator("pre").first()).toContainText("brew install nimblesite/tap/osprey-native");
  for (const host of ["ferroui", "ferroui-capi", "winui", "swift", "android", "web"]) {
    await expect(kits.locator("table").first().locator("td code", { hasText: new RegExp(`^${host}$`) }), host).toHaveCount(1);
  }
  await expect(kits.locator("table").first().locator("tbody tr")).toHaveCount(6);
  await expect(kits.locator("table").first().locator("tbody tr").first()).toContainText("macOS, Linux, Windows");
  await expect(kits.locator("table").nth(1).locator("tbody tr")).toHaveCount(7);
  await expect(kits.locator("table").nth(2).locator("tbody tr")).toHaveCount(4);
  await expect(kits.locator("table").nth(2).locator("tbody tr").first()).toContainText("Windows (WinUI, FerroUI)");
  await expect(kits).toContainText("glibc 2.39");
  await expect(page.locator('meta[name="description"]')).toHaveAttribute("content", /^How a host reaches your machine:/);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute("href", "https://nimblesite.github.io/osprey-native/docs/host-kits/");
  await expect(page.locator('meta[property="og:title"]')).toHaveAttribute("content", "Get a Host | Osprey Native");
  for (const command of ["osprey-native new <name> [--host <h>]", "osprey-native run [--host <h>] [-- args]", "osprey-native build [--host <h>]", "osprey-native hosts list", "osprey-native hosts add <h>", "osprey-native hosts remove <h>", "osprey-native doctor"]) {
    await expect(kits.locator("table").nth(1).locator("td code", { hasText: command }).first(), command).toBeVisible();
  }
  await expect(kits).toContainText("~/.osprey/hosts/<host>/<version>/");
  await expect(kits).toContainText('hosts = ["ferroui", "winui", "web"]');
  await expect(kits).toContainText("OSPREY_NATIVE_KITS");
  await expect(kits).not.toContainText("osprey native ");
  await expect(kits.locator("figure.media-placeholder")).toHaveCount(2);
  const kitsFit = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
  expect(kitsFit, "no horizontal overflow on /docs/host-kits/").toBe(true);
  await page.locator('.docs-nav-list a[href="/docs/install/"]').click();
  await expect(page.locator("article h1")).toHaveText("Install Osprey Native");
  await expect(page.locator("article")).toContainText("brew install nimblesite/tap/osprey-native");
  await expect(page.locator("article")).toContainText("glibc 2.39");
  await expect(page.locator("article")).not.toContainText("once their first release is published");
  await expect(page.locator('article .prose-callout a[href="/docs/host-kits/"]')).toHaveCount(1);
  await page.locator('article a[href="/docs/host-kits/"]', { hasText: "Get a host" }).last().click();
  await expect(page).toHaveURL(/\/docs\/host-kits\/$/);
  await page.locator('.docs-nav-list a[href="/docs/views/"]').click();
  await expect(page.locator("article h1")).toHaveText("Views: Every Control");
  await expect(page.locator('article a[href="/docs/host-kits/"]').first()).toBeVisible();

  await endsClean(page, errors);
});

test("The blog leads from the home page to its posts, and every docs page matches the host coverage matrix", async ({ page }) => {
  const errors = await opensHome(page);
  await expect(page.locator("#blog .blog-grid .blog-card")).toHaveCount(4);

  await coverage.checkpoint(page);
  await page.locator('nav[aria-label="Primary"] a[href="/blog/"]').click();
  await expect(page).toHaveURL(/\/blog\/$/);
  await expect(page.locator('nav[aria-label="Primary"] a[aria-current="page"]')).toHaveText("Blog");
  await expect(page.locator(".blog-grid .blog-card")).toHaveCount(4);
  await expect(page.locator('.blog-card-media-pair img')).toHaveCount(2);

  // New apps showcase post (first card)
  await coverage.checkpoint(page);
  await page.locator(".blog-card-title a").first().click();
  await expect(page).toHaveURL(/\/blog\/2026-12-05-every-app-running-on-osprey-native\/$/);
  await expect(page.locator("article h1")).toHaveText("Real Apps on Every Device: A Tour of Everything Running on Osprey Native");
  await expect(page.locator(".prose-article-body")).toContainText("Perception");
  await expect(page.locator(".prose-article-body")).toContainText("Osprey Agent");
  await expect(page.locator(".prose-article-body")).toContainText("Issue Inbox");
  await expect(page.locator(".prose-article-body")).toContainText("Talon Bank");
  await expect(page.locator(".prose-article-body")).toContainText("Sherbet Signal");
  await expect(page.locator('meta[property="og:type"]')).toHaveAttribute("content", "article");
  await expect(page.locator('meta[property="og:image"]')).toHaveAttribute("content", "https://nimblesite.github.io/osprey-native/assets/images/macos-synth.png");
  await expect(page.locator('meta[name="twitter:card"]')).toHaveAttribute("content", "summary_large_image");
  const postImgWidth = await page.locator(".post-hero-figure img").first().evaluate((el) => el.naturalWidth);
  expect(postImgWidth).toBeGreaterThan(0);

  // Existing Canvas or Native Controls post: BOTH Windows (WinUI) and macOS (SwiftUI) side by side in the hero
  await coverage.checkpoint(page);
  await page.goto(`${serverHandle.url}/blog/2026-11-27-canvas-or-native-not-either-or/`, { waitUntil: "networkidle" });
  const heroImgs = page.locator(".post-hero-figure img");
  await expect(heroImgs).toHaveCount(2);
  await expect(heroImgs.nth(0)).toHaveAttribute("src", "/assets/images/windows-storage.png");
  await expect(heroImgs.nth(1)).toHaveAttribute("src", "/assets/images/storage-macos.png");
  const winBox = await heroImgs.nth(0).boundingBox();
  const macBox = await heroImgs.nth(1).boundingBox();
  expect(macBox.x, "macOS screenshot sits to the right of Windows screenshot").toBeGreaterThan(winBox.x + winBox.width / 2);
  expect(Math.abs(macBox.y - winBox.y), "Windows and macOS screenshots align side by side").toBeLessThan(10);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "no overflow on side-by-side post at 1440px").toBe(true);

  await page.setViewportSize({ width: 375, height: 812 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "no overflow on side-by-side post at 375px").toBe(true);
  await page.setViewportSize({ width: 1440, height: 900 });

  // Newly filled docs pages load cleanly and host docs match the host coverage matrix
  for (const [docPath, heading] of [
    ["/docs/first-app/", "Build Your First App"],
    ["/docs/testing-and-accessibility/", "Accessibility & Automated Testing"],
    ["/docs/host-ferroui/", "FerroUI: the GPU desktop host"],
  ]) {
    await coverage.checkpoint(page);
    await page.goto(`${serverHandle.url}${docPath}`, { waitUntil: "networkidle" });
    await expect(page.locator("article h1")).toHaveText(heading);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `no overflow on ${docPath}`).toBe(true);
  }
  await expect(page.locator("article")).toContainText("35 of the 39 Osprey Native node kinds");
  await expect(page.locator("article")).toContainText("refused visibly with a diagnostic");

  await endsClean(page, errors);
});

test("AI agents get llms.txt, which lists every docs page, and a page whose links all resolve", async ({ page, request }) => {
  await coverage.watch(page);
  const errors = [];
  page.on("pageerror", (err) => errors.push(err.message));
  const index = await served(request, "/llms.txt");
  expect(index.startsWith("# Osprey Native\n\n> ")).toBe(true);
  expect(index, "no unrendered template and no escaped words").not.toMatch(/\{[{%]|&(amp|quot|#39);/);
  const site = "https://nimblesite.github.io/osprey-native";
  const listed = [...index.matchAll(/^- \[[^\]]+\]\((\S+)\): \S.+$/gm)].map((line) => line[1]).filter((url) => url.startsWith(`${site}/docs/`));
  const pages = fs.readdirSync(path.join(root, "src/docs")).filter((file) => file.endsWith(".md"));
  expect(new Set(listed).size, "each docs page once").toBe(pages.length);
  expect(listed).toHaveLength(pages.length);
  for (const url of listed) await served(request, url.slice(site.length));

  await page.goto(`${serverHandle.url}/docs/`, { waitUntil: "networkidle" });
  await page.locator('.docs-nav-list a[href="/docs/for-ai/"]').click();
  await expect(page.locator("article h1")).toHaveText("For AI Agents");
  await expect(page.locator('.docs-nav-list a[aria-current="page"]')).toHaveText("For AI Agents");
  for (const name of ["FERROUI_CAPI_PREFIX", "OSPREY_NATIVE_ABI", "osprey_app_event", "ferro_class_register", "make _ferroui-host-test"]) {
    await expect(page.locator("article")).toContainText(name);
  }
  const links = await page.locator("article a").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
  expect(links.length).toBeGreaterThan(15);
  for (const link of new Set(links.filter((href) => href.startsWith("/")))) await served(request, link);
  await page.setViewportSize({ width: 375, height: 812 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "no overflow on a phone").toBe(true);
  await endsClean(page, errors);
});

test("Find-in-page reveals its tab, the theme follows other tabs and survives blocked storage, and menus close", async ({ browser }) => {
  const context = await browser.newContext({ viewport: { width: 375, height: 812 } });
  const page = await context.newPage();
  await coverage.watch(page);
  const errors = [];
  page.on("pageerror", (err) => errors.push(err.message));
  await page.goto(serverHandle.url, { waitUntil: "networkidle" });

  // Find-in-page fires beforematch on a hidden="until-found" panel; its tab becomes the selected one.
  const canvas = page.locator("#mode-canvas");
  const native = page.locator("#mode-native");
  const canvasPanel = page.locator('[role="tabpanel"][aria-labelledby="mode-canvas"]');
  await expect(canvasPanel).toHaveAttribute("hidden", "until-found");
  await canvasPanel.evaluate((panel) => panel.dispatchEvent(new Event("beforematch")));
  await expect(canvas).toHaveAttribute("aria-selected", "true");
  await expect(canvas).toHaveAttribute("tabindex", "0");
  await expect(native).toHaveAttribute("aria-selected", "false");
  await expect(native).toHaveAttribute("tabindex", "-1");
  await expect(canvasPanel).not.toHaveAttribute("hidden", /.*/);
  await expect(page.locator('[role="tabpanel"][aria-labelledby="mode-native"]')).toHaveAttribute("hidden", "until-found");

  // A theme chosen in another tab of the same site arrives as a storage event; other keys are ignored.
  const other = await context.newPage();
  await other.goto(serverHandle.url, { waitUntil: "networkidle" });
  const html = page.locator("html");
  const label = page.locator("#theme-label");
  for (const [presses, theme, text] of [[1, "light", "Theme: Light"], [1, "dark", "Theme: Dark"]]) {
    for (let press = 0; press < presses; press += 1) await other.locator("#theme-toggle").click();
    await expect(html).toHaveAttribute("data-theme", theme);
    await expect(label).toHaveText(text);
    await expect(page.locator("#theme-toggle")).toHaveAccessibleName(text);
  }
  await other.evaluate(() => localStorage.setItem("unrelated-key", "light"));
  await expect(html).toHaveAttribute("data-theme", "dark");
  await other.locator("#theme-toggle").click();
  await expect(html).not.toHaveAttribute("data-theme", /.*/);
  await expect(label).toHaveText("Theme: Auto");
  await expect(page.locator("#theme-toggle")).toHaveAccessibleName("Theme: Auto");
  // The page's own toggle carries on from the theme the other tab set.
  await page.locator("#theme-toggle").click();
  await expect(html).toHaveAttribute("data-theme", "light");
  expect(await other.evaluate(() => localStorage.getItem("osprey-native-theme"))).toBe("light");
  await page.locator("#theme-toggle").click();
  await page.locator("#theme-toggle").click();
  expect(await other.evaluate(() => localStorage.getItem("osprey-native-theme"))).toBeNull();
  await other.close();

  // The primary menu closes when a link inside it is chosen, and on Escape, handing focus back.
  const toggle = page.locator("#nav-toggle");
  const menu = page.locator("#primary-nav");
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await expect(menu).toHaveAttribute("data-open", "true");
  await menu.evaluate((nav) => nav.querySelector("a").addEventListener("click", (event) => event.preventDefault(), { once: true }));
  await menu.locator("a").first().click();
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(menu).not.toHaveAttribute("data-open", /.*/);
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Escape");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(menu).not.toHaveAttribute("data-open", /.*/);
  await expect(toggle).toBeFocused();
  // Escape with the menu closed changes nothing; a click elsewhere in the open menu keeps it open.
  await page.keyboard.press("Escape");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await toggle.click();
  await menu.evaluate((nav) => nav.dispatchEvent(new MouseEvent("click", { bubbles: true })));
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await coverage.checkpoint(page);

  // Storage that refuses every call (a locked-down browser) leaves the theme working for the visit,
  // and a menu button naming no menu is left alone.
  await page.addInitScript(() => {
    for (const name of ["getItem", "setItem", "removeItem"]) Storage.prototype[name] = () => { throw new Error("storage is blocked"); };
    new MutationObserver((_, observer) => {
      if (!document.body) return;
      const orphan = document.createElement("button");
      orphan.id = "orphan-toggle";
      orphan.dataset.menuToggle = "no-such-menu";
      document.body.prepend(orphan);
      observer.disconnect();
    }).observe(document, { childList: true, subtree: true });
  });
  await page.reload({ waitUntil: "networkidle" });
  await expect(label).toHaveText("Theme: Auto");
  for (const [theme, text] of [["light", "Theme: Light"], ["dark", "Theme: Dark"]]) {
    await page.locator("#theme-toggle").click();
    await expect(html).toHaveAttribute("data-theme", theme);
    await expect(label).toHaveText(text);
  }
  await page.locator("#theme-toggle").click();
  await expect(label).toHaveText("Theme: Auto");
  await page.locator("#orphan-toggle").click();
  await expect(page.locator("#orphan-toggle")).not.toHaveAttribute("aria-expanded", /.*/);
  expect(errors).toEqual([]);
  await coverage.collect(page);
  await context.close();
});

test("Messaging docs live together in docs/messaging/ and follow messaging guardrails", async () => {
  const ospreyDoc = fs.readFileSync(path.join(repoRoot, "docs/messaging/osprey.md"), "utf8");
  const nativeDoc = fs.readFileSync(path.join(repoRoot, "docs/messaging/osprey-native.md"), "utf8");

  expect(fs.existsSync(path.join(repoRoot, "docs/messaging.md"))).toBe(false);
  expect(ospreyDoc).toContain("## Osprey Native");

  expect(nativeDoc).toContain("> **Build native apps for any device.**");

  for (const phrase of [
    "FerroUI",
    "SwiftUI",
    "WinUI",
    "Signal<T>",
    "Dart flavor",
    "Kotlin flavor",
    "@osprey/uitest",
    "Accessibilitymaxxing",
    "Compose Multiplatform",
    "Flutter",
    "React Native",
    "actively evolving",
  ]) {
    expect(nativeDoc).toContain(phrase);
  }
});
