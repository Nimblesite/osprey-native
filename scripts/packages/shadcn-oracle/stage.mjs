// The pinned shadcn release, bundled into one page that shows any scene [SHADCN-PIN]. Both the measuring and the snapshots open it.
import { execFileSync } from "node:child_process"
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs"
import { createRequire } from "node:module"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const here = dirname(fileURLToPath(import.meta.url))
export const work = resolve(process.argv[2])
const page = join(here, "../../../src/osprey/packages/shadcn/tests/oracle/page")
const pin = JSON.parse(readFileSync(join(page, "pin.json"), "utf8"))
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
  for (const name of ["scenes.tsx", "theme.css"]) cpSync(join(page, name), join(src, name))
  const files = pin.files.map(f => (readdirSync(join(src, "ui")).includes(`${f}.tsx`) ? f : undefined)).filter(Boolean)
  if (files.length !== pin.files.length) throw new Error("a pinned component is missing upstream")
  writeFileSync(join(src, "ui/all.tsx"), files.map(f => `export * from "./${f}"`).join("\n"))
  tokens(registry)
  const { build } = createRequire(join(work, "package.json"))("esbuild")
  await build({ entryPoints: [join(src, "scenes.tsx")], bundle: true, outfile: join(work, "oracle.js"), jsx: "automatic", define: { "process.env.NODE_ENV": '"production"' }, alias: { "@/registry/new-york-v4/ui": join(src, "ui") }, nodePaths: [join(work, "node_modules")], logLevel: "error" })
  run("node", [join(work, "node_modules/@tailwindcss/cli/dist/index.mjs"), "-i", join(src, "theme.css"), "-o", join(work, "oracle.css")])
  writeFileSync(join(work, "index.html"), '<!doctype html><html><head><link rel="stylesheet" href="oracle.css"></head><body><div id="stage"></div><script src="oracle.js"></script></body></html>')
}

export const named = props => Object.entries(props).filter(([, v]) => v !== "false").map(([k, v]) => `${k}=${v}`).join(",")
const forced = { hover: ["hover"], pressed: ["active"], "focus-visible": ["focus", "focus-visible"] }
const focusFollowsPointer = /-item$|-sub-trigger$/

// The host states a scene meets in an app state: an inert part answers none, a disabled one takes no focus.
const reachable = (app, inert) => host => !app.includes("disabled") || (inert ? host === "" : !host.includes("focus"))

export const primaryOf = scene => (scene.component === "sonner" ? "[data-action]" : `[data-slot="${scene.primary}"]`)

// Every scene, app state and host state once, with the page showing it while `visit` runs.
export async function eachView(page, cdp, scenes, dark, visit) {
  const force = async (selector, host) => {
    const { root } = await cdp.send("DOM.getDocument", { depth: 0 })
    const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: root.nodeId, selector })
    if (!nodeId) throw new Error(`no ${selector}`)
    await cdp.send("CSS.forcePseudoState", { nodeId, forcedPseudoClasses: host })
  }
  for (const scene of scenes) for (const app of scene.apps) {
    const selector = primaryOf(scene)
    const show = () => page.evaluate(([i, a, d]) => window.oracle.show(i, a, d), [scene.index, app, dark])
    await page.emulateMedia({ colorScheme: dark ? "dark" : "light" })
    await show()
    const inert = app.includes("disabled") && await page.evaluate(s => getComputedStyle(document.querySelector(s)).pointerEvents === "none", selector)
    for (const host of scene.hosts.filter(reachable(app, inert))) {
      await force(selector, host.split(",").filter(Boolean).flatMap(h => (h === "hover" && focusFollowsPointer.test(scene.primary) && !scene.primary.startsWith("radio") ? ["hover", "focus"] : forced[h])))
      // A state belongs to the part under it, so only that part and what is inside it answer. An open part also opens what it controls.
      await visit({ scene, app, host, selector, whole: host === "" && (app.length === 0 || app.includes("open")), states: [...host.split(","), ...app].filter(Boolean).join(","), show })
      if (await page.$(selector)) await force(selector, [])
    }
  }
}

export async function opened(options = {}) {
  await bundled(fetched())
  const { chromium } = createRequire(join(work, "package.json"))("playwright-core")
  const browser = await chromium.launch({ ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {}), ...options })
  const page = await browser.newPage({ viewport: { width: 1024, height: 900 } })
  const faults = []
  page.on("pageerror", e => faults.push(e.message))
  await page.goto(`file://${join(work, "index.html")}`)
  await page.addScriptTag({ path: join(here, "../../../src/osprey/packages/shadcn/tests/oracle/page/reader.js") })
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("DOM.enable")
  await cdp.send("CSS.enable")
  const scenes = (await page.evaluate(() => window.oracle.list())).map((scene, index) => ({ ...scene, index }))
  const close = async () => { await browser.close(); if (faults.length) throw new Error(faults.join("\n")) }
  return { browser, page, cdp, scenes, close }
}
