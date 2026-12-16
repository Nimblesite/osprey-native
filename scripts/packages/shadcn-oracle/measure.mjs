#!/usr/bin/env node
// Measures the pinned shadcn release in Chromium and writes what every component resolves to [SHADCN-PIN] [DESIGN-CORE-VERIFY].
// Usage: node measure.mjs <work folder> <output.tsv> [component]. The work folder holds the checkout and packages; nothing of them enters git.
import { execFileSync } from "node:child_process"
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs"
import { createRequire } from "node:module"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const here = dirname(fileURLToPath(import.meta.url))
const [work, output, only] = [resolve(process.argv[2]), resolve(process.argv[3]), process.argv[4]]
const pin = JSON.parse(readFileSync(join(here, "pin.json"), "utf8"))
const run = (cmd, args, cwd = work) => execFileSync(cmd, args, { cwd, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8" })

function fetched() {
  mkdirSync(work, { recursive: true })
  const ui = join(work, "ui")
  if (!existsSync(ui)) {
    run("git", ["clone", "--quiet", "--filter=blob:none", "--no-checkout", "--depth=1", "--branch", pin.tag, pin.repository, ui])
    run("git", ["sparse-checkout", "set", "--no-cone", `/${pin.registry}/`], ui)
    run("git", ["checkout", "--quiet"], ui)
  }
  if (run("git", ["rev-parse", "HEAD"], ui).trim() !== pin.commit) throw new Error(`shadcn is not at ${pin.commit}`)
  writeFileSync(join(work, "package.json"), JSON.stringify({ private: true, type: "module", dependencies: pin.packages }))
  if (!existsSync(join(work, "node_modules"))) run("npm", ["install", "--ignore-scripts", "--no-audit", "--no-fund"])
  return join(ui, pin.registry)
}

function tokens(registry) {
  const source = readFileSync(join(registry, "themes.ts"), "utf8")
  const theme = source.slice(source.indexOf('name: "neutral"'))
  const vars = mode => {
    const body = theme.slice(theme.indexOf(`${mode}: {`)).match(/\{([^}]*)\}/)[1]
    return [...body.matchAll(/"?([\w-]+)"?:\s*"([^"]+)"/g)].map(([, n, v]) => [n, v])
  }
  const [light, dark] = [vars("light"), vars("dark")]
  const block = (head, pairs) => `${head} {\n${pairs.map(([n, v]) => `  --${n}: ${v};`).join("\n")}\n}\n`
  const names = light.map(([n]) => n).filter(n => n !== "radius")
  writeFileSync(join(work, "src/tokens.css"), block(":root", light) + block(".dark", dark) + block("@theme inline", names.map(n => [`color-${n}`, `var(--${n})`])))
}

async function bundled(registry) {
  const src = join(work, "src")
  mkdirSync(join(src, "ui"), { recursive: true })
  cpSync(join(registry, "new-york-v4/ui"), join(src, "ui"), { recursive: true })
  for (const name of ["scenes.tsx", "theme.css"]) cpSync(join(here, name), join(src, name))
  const files = pin.files.map(f => (readdirSync(join(src, "ui")).includes(`${f}.tsx`) ? f : undefined)).filter(Boolean)
  if (files.length !== pin.files.length) throw new Error("a pinned component is missing upstream")
  writeFileSync(join(src, "ui/all.tsx"), files.map(f => `export * from "./${f}"`).join("\n"))
  tokens(registry)
  const { build } = createRequire(join(work, "package.json"))("esbuild")
  await build({ entryPoints: [join(src, "scenes.tsx")], bundle: true, outfile: join(work, "oracle.js"), jsx: "automatic", define: { "process.env.NODE_ENV": '"production"' }, alias: { "@/registry/new-york-v4/ui": join(src, "ui") }, nodePaths: [join(work, "node_modules")], logLevel: "error" })
  run("node", [join(work, "node_modules/@tailwindcss/cli/dist/index.mjs"), "-i", join(src, "theme.css"), "-o", join(work, "oracle.css")])
  writeFileSync(join(work, "index.html"), '<!doctype html><html><head><link rel="stylesheet" href="oracle.css"></head><body><div id="stage"></div><script src="oracle.js"></script></body></html>')
}

const text = line => Object.entries(line).map(([k, v]) => `${k}=${v}`).join("; ")
const named = props => Object.entries(props).filter(([, v]) => v !== "false").map(([k, v]) => `${k}=${v}`).join(",")
const forced = { hover: ["hover"], pressed: ["active"], "focus-visible": ["focus", "focus-visible"] }
const focusFollowsPointer = /-item$|-sub-trigger$/

async function measured() {
  const { chromium } = createRequire(join(work, "package.json"))("playwright-core")
  const browser = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {})
  const page = await browser.newPage({ viewport: { width: 1024, height: 900 } })
  const faults = []
  page.on("pageerror", e => faults.push(e.message))
  await page.goto(`file://${join(work, "index.html")}`)
  await page.addScriptTag({ path: join(here, "reader.js") })
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("DOM.enable")
  await cdp.send("CSS.enable")
  const columns = async () => {
    const found = {}
    for (const part of await page.evaluate(() => Object.entries(window.seen).filter(([, v]) => getComputedStyle(v.el).display.includes("grid")).map(([k]) => k))) {
      const { result } = await cdp.send("Runtime.evaluate", { expression: `window.seen[${JSON.stringify(part)}].el` })
      await cdp.send("DOM.getDocument", { depth: 0 })
      const { nodeId } = await cdp.send("DOM.requestNode", { objectId: result.objectId })
      const { matchedCSSRules } = await cdp.send("CSS.getMatchedStylesForNode", { nodeId })
      const set = matchedCSSRules.flatMap(r => r.rule.style.cssProperties).filter(p => p.name === "grid-template-columns" && !p.disabled).at(-1)
      if (set) found[part] = set.value.replace(/calc\(var\(--spacing\) ?\* ?4\)/, "16px").replace(/^0$/, "0px").replace(/repeat\(2, minmax\(0(px)?, 1fr\)\)/, "1fr 1fr")
    }
    return found
  }
  const force = async (selector, host) => {
    const { root } = await cdp.send("DOM.getDocument", { depth: 0 })
    const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: root.nodeId, selector })
    if (!nodeId) throw new Error(`no ${selector}`)
    await cdp.send("CSS.forcePseudoState", { nodeId, forcedPseudoClasses: host })
  }
  const rows = []
  const scenes = await page.evaluate(() => window.oracle.list())
  for (const [index, scene] of scenes.entries()) {
    if (only && scene.component !== only) continue
    for (const width of scene.narrow ? [1024, 375] : [1024]) {
      await page.setViewportSize({ width, height: 900 })
      for (const dark of [false, true]) for (const app of scene.apps) {
        await page.emulateMedia({ colorScheme: dark ? "dark" : "light" })
        await page.evaluate(([i, a, d]) => window.oracle.show(i, a, d), [index, app, dark])
        const selector = scene.component === "sonner" ? "[data-action]" : `[data-slot="${scene.primary}"]`
        const inert = app.includes("disabled") && await page.evaluate(s => getComputedStyle(document.querySelector(s)).pointerEvents === "none", selector)
        for (const host of scene.hosts) {
          if (app.includes("disabled") && (inert ? host !== "" : host.includes("focus"))) continue
          const pseudo = host.split(",").filter(Boolean).flatMap(h => (h === "hover" && focusFollowsPointer.test(scene.primary) && !scene.primary.startsWith("radio") ? ["hover", "focus"] : forced[h]))
          await force(selector, pseudo)
          // A state belongs to the part under it, so only that part and what is inside it answer. An open part also opens what it controls.
          const lines = await page.evaluate(([s, all]) => window.read(all ? undefined : document.querySelector(s)), [selector, host === "" && (app.length === 0 || app.includes("open"))])
          for (const [part, value] of Object.entries(await columns())) lines[part].columns = value
          const states = [...host.split(","), ...app].filter(Boolean).join(",")
          for (const [part, line] of Object.entries(lines)) rows.push([scene.component, part, named(scene.props), states, dark ? "dark" : "light", width, text(line)])
          await force(selector, [])
        }
      }
    }
  }
  await browser.close()
  if (faults.length) throw new Error(faults.join("\n"))
  return rows
}

await bundled(fetched())
// One line per distinct style of a part and its props: every `states@appearance width` that resolves to it, then the style.
function folded(rows) {
  const styles = new Map()
  for (const [component, part, props, states, appearance, width, style] of rows) {
    const key = [component, part, props, style].join("\t")
    styles.set(key, [...(styles.get(key) ?? []), `${states}@${appearance}${width === 375 ? " narrow" : ""}`])
  }
  return [...styles].map(([key, cases]) => { const [component, part, props, style] = key.split("\t"); return [component, part, props, [...new Set(cases)].join("|"), style].join("\t") })
}
const rows = await measured()
writeFileSync(output, folded(rows).join("\n") + "\n")
console.log(`${new Set(rows.map(r => r.slice(0, 6).join("\t"))).size} styles, ${new Set(rows.map(r => r[6])).size} distinct`)
