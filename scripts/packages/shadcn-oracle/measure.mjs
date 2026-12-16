#!/usr/bin/env node
// Measures the pinned shadcn release in Chromium and writes what every component resolves to [SHADCN-PIN] [DESIGN-CORE-VERIFY].
// Usage: node measure.mjs <work folder> <output.tsv> [component]. The work folder holds the checkout and packages; nothing of them enters git.
import { writeFileSync } from "node:fs"
import { resolve } from "node:path"
import { eachView, named, opened } from "./stage.mjs"

const [output, only] = [resolve(process.argv[3]), process.argv[4]]
const text = line => Object.entries(line).map(([k, v]) => `${k}=${v}`).join("; ")

async function measured() {
  const { page, cdp, scenes, close } = await opened()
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
  const rows = []
  for (const scene of scenes.filter(s => !only || s.component === only)) for (const width of scene.narrow ? [1024, 375] : [1024]) for (const dark of [false, true]) {
    await page.setViewportSize({ width, height: 900 })
    await eachView(page, cdp, [scene], dark, async ({ selector, whole, states }) => {
      const lines = await page.evaluate(([s, all]) => window.read(all ? undefined : document.querySelector(s)), [selector, whole])
      for (const [part, value] of Object.entries(await columns())) lines[part].columns = value
      for (const [part, line] of Object.entries(lines)) rows.push([scene.component, part, named(scene.props), states, dark ? "dark" : "light", width, text(line)])
    })
  }
  await close()
  return rows
}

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
