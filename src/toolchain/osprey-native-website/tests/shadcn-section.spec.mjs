// The /shadcn/ section: it wears the package's own theme, its live components measure the same as the
// package's table, and everything on it can be read and driven.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { test, expect } from "@playwright/test";
import { startServer } from "../scripts/serve.mjs";

const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../../osprey/packages/shadcn");
const PAGES = ["/shadcn/", "/shadcn/components/", "/shadcn/start/"];

/** The package's neutral tokens as `name -> [light, dark]`. */
const tokens = () => new Map([...fs.readFileSync(path.join(packageRoot, "src/themes.ospml"), "utf8")
  .matchAll(/"([a-z0-9-]+); (oklch\([^;]+\)); (oklch\([^"]+\))"/g)].map(([, name, light, dark]) => [name, [light, dark]]));

/** The measured table as `component|part|props|state@scheme -> { field: text }`. */
function measured() {
  const rows = new Map();
  for (const line of fs.readFileSync(path.join(packageRoot, "tests/shadcn.tsv"), "utf8").trim().split("\n")) {
    const [component, part, props, states, fields] = line.split("\t");
    const values = Object.fromEntries(fields.split("; ").map((field) => field.split("=")));
    for (const state of states.split("|")) rows.set([component, part, props, state].join("|"), values);
  }
  return rows;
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
  const neutral = tokens();
  expect(neutral.size).toBe(31);
  for (const [name, sides] of theirs) expect(sides, `--${name} is the package's`).toEqual(neutral.get(name));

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

test("The components page shows the package's 25 components, each measuring what the package measures, with calls the package accepts", async ({ page }) => {
  const table = measured();
  const components = [...new Set([...table.keys()].map((key) => key.split("|")[0]))].sort();
  const parts = new Set([...table.keys()].map((key) => key.split("|").slice(0, 2).join("|")));
  const states = new Set([...table.keys()].flatMap((key) => key.split("|")[3].split("@")[0].split(",")));
  expect(components).toHaveLength(25);
  await page.setViewportSize({ width: 1280, height: 900 });

  for (const scheme of ["light", "dark"]) {
    await open(page, "/shadcn/components/", scheme);
    expect((await page.locator(".ui-spec").evaluateAll((all) => all.map((one) => one.id))).sort()).toEqual(components);
    expect((await page.locator(".ui-index a").evaluateAll((all) => all.map((one) => one.hash.slice(1)))).sort()).toEqual(components);
    for (const call of await page.locator(".ui-spec pre").allTextContents()) {
      const [, component, part, props, worn] = call.match(/^Shadcn::style \("([a-z-]+)", "([a-z-]+)", "([^"]*)", "([a-z,-]*)", dark, 1280\)$/) ?? [];
      expect(parts, call).toContain(`${component}|${part}`);
      expect([...table.keys()].some((key) => key.startsWith(`${component}|${part}|${props}|`)), `${call} names real props`).toBe(true);
      for (const state of worn.split(",")) expect(states, `${call} names real states`).toContain(state);
    }

    const specimens = await page.locator("[data-style]").evaluateAll((all) => all.map((element) => {
      const style = getComputedStyle(element);
      const px = (value) => Math.round(Number.parseFloat(value) * 1000);
      const sides = (name) => ["Top", "Right", "Bottom", "Left"].map((side) => px(style[name.replace("*", side)]));
      return {
        name: element.dataset.style,
        paint: window.probe.paint(style.backgroundColor),
        ink: window.probe.paint(style.color),
        edge: window.probe.paint(style.borderBottomColor),
        border: sides("border*Width"),
        padding: sides("padding*"),
        corners: px(style.borderTopLeftRadius),
        text: [px(style.fontSize), Number(style.fontWeight), px(style.lineHeight)],
        box: { width: px(style.width), height: px(style.height) },
        shadowed: style.boxShadow !== "none",
      };
    }));
    expect(new Set(specimens.map((one) => one.name.split("|")[0])).size).toBeGreaterThanOrEqual(20);

    const near = (actual, text, label) => {
      const [r, g, b, alpha] = text.split(" ").map(Number);
      [r, g, b].forEach((byte, i) => expect((Math.abs(actual[i] - byte) * actual[3]) / 255, `${label}: ${actual} is ${text}`).toBeLessThanOrEqual(3));
      expect(Math.abs(actual[3] - (alpha * 255) / 1000), `${label}: alpha of ${actual} is ${text}`).toBeLessThanOrEqual(2);
    };
    for (const one of specimens) {
      const [component, part, props, state = ""] = one.name.split("|");
      const want = table.get([component, part, props, `${state}@${scheme}`].join("|"));
      const label = `${one.name} ${scheme}`;
      expect(want, `${label} is measured`).toBeTruthy();
      want.paint ? near(one.paint, want.paint, `${label} paint`) : expect(one.paint[3], `${label} has no paint`).toBe(0);
      const [widths, colour = ""] = (want.border ?? "0 0 0 0 / ").split(" / ");
      expect(one.border, `${label} border`).toEqual(widths.split(" ").map(Number));
      if (colour) near(one.edge, colour, `${label} edge`);
      if (want.corners) expect(one.corners, `${label} corners`).toBe(Number(want.corners.split(" ")[0]));
      if (want.padding) expect(one.padding, `${label} padding`).toEqual(want.padding.split(" ").map(Number));
      if (/button|badge|label|input$|textarea$|caption|title|description|menu-item|trigger|toggle|tooltip|cell|head$/.test(part)) {
        near(one.ink, want.ink, `${label} ink`);
        expect(one.text, `${label} text`).toEqual(want.text.split(" ").slice(0, 3).map(Number));
      }
      for (const side of ["width", "height"]) {
        const [share, fixed] = (want[side] ?? "1 0").split(" ").map(Number);
        if (share === 0) expect(Math.abs(one.box[side] - fixed), `${label} ${side}: ${one.box[side]} is ${fixed}`).toBeLessThanOrEqual(60);
      }
      expect(one.shadowed, `${label} shadow`).toBe(Boolean(want.shadow));
    }
    // Movement: what the package animates animates here as long and as smoothly, and only for those who have not asked for less.
    const moves = () => page.locator("[data-style]").evaluateAll((all) => all.map((element) => {
      const { animationName, animationDuration, animationTimingFunction, animationIterationCount } = getComputedStyle(element);
      return { name: element.dataset.style, still: animationName === "none", moves: `${Number.parseFloat(animationDuration) * 1000} / ${(animationTimingFunction.match(/[\d.]+/g) ?? []).map((one) => one * 1000).join(" ")}`, forever: animationIterationCount === "infinite" };
    }));
    for (const one of await moves()) expect(one.still, `${one.name} rests for reduced motion`).toBe(true);
    await page.emulateMedia({ colorScheme: scheme, reducedMotion: "no-preference" });
    for (const one of await moves()) {
      const [component, part, props, state = ""] = one.name.split("|");
      const [, kind, want] = table.get([component, part, props, `${state}@${scheme}`].join("|")).animation?.match(/^(\w+) (\d+ \/ [\d ]+?)(?: \/|$)/) ?? [];
      expect(one.still, `${one.name} moves as the package's does`).toBe(!want);
      if (want) expect([one.moves, one.forever], `${one.name} ${kind}`).toEqual([want, kind === "pulse"]);
    }
    await page.emulateMedia({ colorScheme: scheme, reducedMotion: "reduce" });
    const shot = (await page.locator("#progress progress").screenshot()).toString("base64");
    const [bar, primary] = await page.evaluate(async (png) => {
      const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
      const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
      context.drawImage(image, 0, 0);
      const worn = window.probe.paint(getComputedStyle(document.querySelector("#progress progress")).color);
      return [[...context.getImageData(Math.round(image.width / 4), Math.round(image.height / 2), 1, 1).data], worn];
    }, shot);
    expect(bar, `${scheme} progress bar wears the primary colour`).toEqual(primary);
    // High contrast lifts every edge shadcn draws faintly to 3:1, and its own switch reaches that before it is pressed.
    const edges = () => page.evaluate(() => Object.fromEntries([["#high-contrast", "backgroundColor"], ["#input-email", "borderTopColor"], ["#textarea-message", "borderTopColor"], ["#select-fruit", "borderTopColor"],
      [".ui-stage .ui-check:not(:checked)", "borderTopColor"], [".ui-stage .ui-radio:not(:checked)", "borderTopColor"], [".ui-stage .ui-switch:not(:checked)", "backgroundColor"]].map(([where, side]) => {
      const element = document.querySelector(where);
      const under = window.probe.behind(element.parentElement);
      return [where, window.probe.ratio(window.probe.paint(...under, getComputedStyle(element)[side]), window.probe.paint(...under))];
    })));
    expect((await edges())["#high-contrast"], `${scheme} High contrast switch`).toBeGreaterThanOrEqual(3);
    await page.getByRole("switch", { name: "High contrast" }).check();
    for (const [where, ratio] of Object.entries(await edges())) expect(ratio, `${scheme} ${where} in high contrast`).toBeGreaterThanOrEqual(3);
  }
});

test("Every control answers the keyboard by its plain name, and the whole section follows the brand you choose", async ({ page }, testInfo) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, "/shadcn/components/");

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

  await page.getByRole("button", { name: "Delete project" }).press("Enter");
  const alert = page.getByRole("alertdialog", { name: "Delete this project?" });
  await expect(alert).toBeVisible();
  await expect(alert.getByRole("button", { name: "Keep it" })).toBeFocused();
  await page.screenshot({ animations: "disabled", path: testInfo.outputPath("alert-dialog-open.png") });
  await page.keyboard.press("Enter");
  await expect(alert).toBeHidden();
  await expect(page.getByRole("button", { name: "Delete project" })).toBeFocused();

  await page.getByRole("button", { name: "Edit profile" }).press("Enter");
  const profile = page.getByRole("dialog", { name: "Edit profile" });
  await profile.getByLabel("Name").fill("Grace Hopper");
  await page.keyboard.press("Escape");
  await expect(profile).toBeHidden();

  for (const [button, open] of [["File actions", "#file-menu"], ["What size am I?", "#size-popover"]]) {
    const invoker = page.getByRole("button", { name: button });
    await invoker.press("Enter");
    const popover = page.locator(open);
    await expect(popover).toBeVisible();
    const [from, to] = [await invoker.boundingBox(), await popover.boundingBox()];
    expect(Math.abs(to.x + to.width / 2 - from.x - from.width / 2), `${open} sits with its button`).toBeLessThan(40);
    await page.keyboard.press("Escape");
    await expect(popover).toBeHidden();
  }

  await page.getByRole("tab", { name: "Account" }).press("ArrowRight");
  await expect(page.getByRole("tabpanel", { name: "Password" })).toContainText("Choose a new password here.");
  await page.getByRole("switch", { name: "Airplane mode" }).press("Space");
  await expect(page.getByRole("switch", { name: "Airplane mode" })).toBeChecked();
  await page.getByRole("checkbox", { name: "Italic" }).press("Space");
  await expect(page.getByRole("checkbox", { name: "Italic" })).toBeChecked();
  await page.getByRole("radio", { name: "Standard, 3 to 5 days" }).press("ArrowDown");
  await expect(page.getByRole("radio", { name: "Express, tomorrow" })).toBeChecked();
  await page.locator("summary", { hasText: "Can I return it?" }).press("Enter");
  await expect(page.getByText("Yes, within 30 days.")).toBeVisible();
  await expect(page.getByText("Within two working days.")).toBeHidden();

  // The landing page prints what the package answers, and shows the pictures the package's tests hold.
  await open(page, "/shadcn/");
  const [call, answer] = await page.locator(".ui-steps pre").allTextContents();
  const [, component, part, props] = call.match(/"([a-z-]+)", "([a-z-]+)",\s+"([^"]+)",\s+"",\s+false, 1280\)/);
  const button = measured().get(`${component}|${part}|${props}|@light`);
  const hex = (text) => `#${text.split(" ").slice(0, 3).map((byte) => Number(byte).toString(16).padStart(2, "0")).join("").toUpperCase()}`;
  const points = (text, ...at) => at.map((index) => Number(text.split(" ")[index]) / 1000).join(" ");
  expect(answer.split("\n").map((line) => line.replace(/ +/, "="))).toEqual([
    `paint=${hex(button.paint)}`, `ink=${hex(button.ink)}`, `corners=${points(button.corners, 0)}`, `height=${points(button.height, 1)}`,
    `padding=${points(button.padding, 0, 1)}`, `text=${points(button.text, 0)} / ${points(button.text, 2)}, weight ${button.text.split(" ")[1]}`]);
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
