// One component in one appearance, every view of it in its own frame [DESIGN-CORE-VERIFY]. The Osprey driver opens this page
// with Chromium: `parts` lists what each view needs, `theirs` and `ours` draw it from shadcn and from Osprey, `audit` names
// every field where the two part ways, and `measure` reads what shadcn resolves for the committed measurements.
(() => {
  const query = new URLSearchParams(location.search)
  const [component, dark, mode, dataFile] = [query.get("component"), query.get("dark") === "1", query.get("mode"), query.get("data") ?? "data.js"]
  const forced = { hover: ["hover"], pressed: ["active"], "focus-visible": ["focus", "focus-visible"] }
  const focusFollowsPointer = /-item$|-sub-trigger$/
  const named = props => Object.entries(props).filter(([, v]) => v !== "false").map(([k, v]) => `${k}=${v}`).join(",")
  // The first prop heads a view's group, so its own words are only what else sets it apart from the plain one.
  const words = ([name, value]) => (value === "true" ? name : value)
  const title = v => [...Object.entries(v.props).slice(1).filter(([, value]) => !["false", "default"].includes(value)).map(words), v.states.replaceAll(",", ", ")].filter(Boolean).join(" · ") || "at rest"
  const heading = v => [window.oracle.list()[v.scene].primary, ...Object.entries(v.props).slice(0, 1).filter(([, value]) => value !== "false").map(words)].join(" · ")
  const width = 1600

  // A popup library places its layers over a few frames: the view is ready once nothing has moved for three looks.
  async function stilled() {
    const look = () => [...document.querySelectorAll("[data-slot], [data-sonner-toast], [data-radix-popper-content-wrapper]")].map(el => Object.values(el.getBoundingClientRect().toJSON()).join(" ")).join("|")
    for (let [last, same] = [look(), 0]; same < 3;) {
      await new Promise(done => setTimeout(done, 10))
      const now = look()
      same = now === last ? same + 1 : 0
      last = now
    }
  }

  // Inside a frame: show one view, mark its host state, and say what it needs and where it draws.
  async function view() {
    const v = JSON.parse(query.get("view"))
    const scene = window.oracle.list()[v.scene]
    window.forceable()
    // Still from the start: a layer placed while its anchor zooms in lands wherever that moment put it.
    window.still(mode !== "measure")
    await window.oracle.show(v.scene, v.app, v.dark)
    const at = window.subject(scene)
    await stilled()
    if (document.querySelector("[data-radix-popper-content-wrapper], [data-sonner-toast]")) {
      // A submenu may be placed before its menu is, so every layer is placed once more from where things stand.
      dispatchEvent(new Event("resize"))
      await stilled()
    }
    const inert = v.app.includes("disabled") && getComputedStyle(at).pointerEvents === "none"
    if (v.app.includes("disabled") && (inert ? v.host !== "" : v.host.includes("focus"))) return parent.postMessage({ id: v.id, skip: true }, "*")
    window.force(at, v.host.split(",").filter(Boolean).flatMap(h => (h === "hover" && focusFollowsPointer.test(scene.primary) && !scene.primary.startsWith("radio") ? ["hover", "focus"] : forced[h])))
    const whole = v.host === "" && (v.app.length === 0 || v.app.includes("open"))
    if (mode === "measure") return parent.postMessage({ id: v.id, rows: measured(scene, v, whole ? undefined : at) }, "*")
    const requests = window.requests(scene, v, at)
    const clip = window.extents()
    const boxed = lines => Object.fromEntries(Object.entries(lines).map(([part, line]) => { const r = window.seen[part].el.getBoundingClientRect(); return [part, { ...line, box: [r.x, r.y, r.width, r.height].map(n => Math.round(n * 100) / 100).join(" ") }] }))
    const read = () => { const lines = window.read(); window.still(true); return boxed(lines) }
    const theirs = mode === "audit" ? read() : {}
    if (mode !== "parts" && mode !== "theirs") window.dress(requests.map(r => window.data.styles[r]))
    // Where Osprey's drawing and shadcn's part ways, field by field, as the browser reads them.
    const ours = mode === "audit" ? read() : {}
    const audit = Object.entries(theirs).flatMap(([part, line]) => [...new Set([...Object.keys(line), ...Object.keys(ours[part] ?? {})])].filter(k => k !== "transition" && k !== "animation" && line[k] !== ours[part]?.[k]).map(k => `${part} ${k}: shadcn ${line[k] ?? "-"}, osprey ${ours[part]?.[k] ?? "-"}`))
    parent.postMessage({ id: v.id, clip, requests, audit }, "*")
  }

  const frame = (v, clip) => {
    const cell = document.createElement("figure")
    cell.style.cssText = `margin:0;width:max-content;min-width:${clip.width}px`
    const box = cell.appendChild(document.createElement("div"))
    box.style.cssText = `position:relative;overflow:hidden;width:${clip.width}px;height:${clip.height}px`
    const inner = box.appendChild(document.createElement("iframe"))
    inner.style.cssText = `position:absolute;border:0;left:${-clip.x}px;top:${-clip.y}px;width:${v.width}px;height:900px`
    inner.src = `${location.pathname}?${new URLSearchParams({ component, dark: dark ? "1" : "0", mode, data: dataFile, view: JSON.stringify(v) })}`
    cell.appendChild(Object.assign(document.createElement("figcaption"), { textContent: title(v) }))
    return cell
  }

  // Every view a scene of this component meets: each width, appearance, app state and host state, in that order.
  const views = (darks, narrow) => window.oracle.list().flatMap((s, scene) => (s.component !== component ? [] : (narrow && s.narrow ? [1024, 375] : [1024]).flatMap(width => darks.flatMap(dark => s.apps.flatMap(app => s.hosts.map(host => ({ scene, app, host, dark, width, props: s.props, states: [...host.split(","), ...app].filter(Boolean).join(",") })))))))
  const heard = new Map()
  addEventListener("message", e => { const done = heard.get(e.data.id); if (done) { heard.delete(e.data.id); done(e.data) } })
  const ask = (v, id) => new Promise(done => { heard.set(id, done); document.body.appendChild(frame({ ...v, id }, { x: 0, y: 0, width: 1, height: 1 })) })

  async function askAll(items) {
    const out = new Array(items.length)
    const batch = 8
    for (let at = 0; at < items.length; at += batch) {
      const slice = items.slice(at, at + batch)
      const replies = await Promise.all(slice.map((v, offset) => ask(v, at + offset)))
      document.body.replaceChildren()
      replies.forEach((r, offset) => { out[at + offset] = r })
    }
    return out
  }

  function loadData() {
    return new Promise((done, fail) => {
      const el = document.createElement("script")
      el.src = dataFile
      el.onload = done
      el.onerror = () => fail(new Error(`failed to load ${dataFile}`))
      document.head.appendChild(el)
    })
  }

  function laidOut(cells) {
    document.body.replaceChildren()
    document.body.style.cssText = `margin:0;padding:24px;width:${width - 48}px;background:${dark ? "#0a0a0a" : "#fff"};color:${dark ? "#fafafa" : "#0a0a0a"};font:11px/14px ui-sans-serif,system-ui,sans-serif`
    document.body.appendChild(Object.assign(document.createElement("h1"), { textContent: `${component} · ${dark ? "dark" : "light"}` })).style.cssText = "font-size:20px;line-height:28px;margin:0 0 16px"
    const found = cells.map(([v, clip]) => ({ head: heading(v), cell: frame(v, clip) }))
    const heads = [...new Set(found.map(f => f.head))]
    for (const head of heads) {
      if (heads.length > 1) document.body.appendChild(Object.assign(document.createElement("h2"), { textContent: head })).style.cssText = "font-size:14px;line-height:20px;margin:32px 0 12px"
      const grid = document.body.appendChild(document.createElement("div"))
      grid.style.cssText = "display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start"
      found.filter(f => f.head === head).forEach(f => grid.appendChild(f.cell))
    }
    return found.map(({ cell }) => { const r = cell.firstChild.getBoundingClientRect(); return [r.x, r.y, r.width, r.height].map(Math.round) })
  }

  // The list the driver reads: each view with where it draws, its requests, and how tall the page is.
  async function listed() {
    const items = views([dark], false)
    const replies = await askAll(items)
    const found = items.flatMap((v, i) => (replies[i].skip ? [] : [{ ...v, title: title(v), clip: replies[i].clip, requests: replies[i].requests }]))
    const boxes = laidOut(found.map(v => [v, v.clip]))
    document.body.querySelectorAll("iframe").forEach(f => f.remove())
    const out = [`H\t${Math.ceil(document.body.lastElementChild.getBoundingClientRect().bottom) + 24}`, `L\t${JSON.stringify(found.map((v, i) => ({ ...v, box: boxes[i] })))}`, ...new Set(found.flatMap(v => v.requests.map(r => `R\t${r}`)))]
    document.body.replaceChildren(Object.assign(document.createElement("pre"), { id: "out", textContent: out.join("\n") }))
  }

  // Each view of the listing drawn from Osprey and read back, with every field that differs from shadcn.
  async function audited() {
    const items = window.data.views
    const replies = await askAll(items)
    const out = items.flatMap((v, i) => replies[i].audit.map(line => `A\t${v.title}\t${line}`))
    document.body.replaceChildren(Object.assign(document.createElement("pre"), { id: "out", textContent: out.join("\n") }))
  }

  // The track list a part's rules write, as written: Chromium answers only the tracks it laid out.
  function tracks(el, axis) {
    let found
    const walk = (rules, outer) => {
      for (const rule of rules) {
        if (rule.media && !matchMedia(rule.media.mediaText).matches) continue
        const selector = rule.selectorText ? rule.selectorText.replaceAll("&", `:is(${outer})`) : outer
        const value = rule.style?.getPropertyValue(`grid-template-${axis}`)
        if (value && el.matches(selector)) found = value
        if (rule.cssRules) walk(rule.cssRules, selector)
      }
    }
    for (const sheet of document.styleSheets) walk(sheet.cssRules, "*")
    return found?.replace(/calc\(var\(--spacing\) ?\* ?4\)/, "16px").replace(/^0$/, "0px").replace(/repeat\(2, minmax\(0(px)?, 1fr\)\)/, "1fr 1fr")
  }

  // Each part's line, with the case it was read in.
  function measured(scene, v, within) {
    const lines = window.read(within)
    for (const [part, { el }] of Object.entries(window.seen)) if (getComputedStyle(el).display.includes("grid") && part in lines) for (const axis of ["columns", "rows"]) if (tracks(el, axis)) lines[part][axis] = tracks(el, axis)
    const text = line => Object.entries(line).map(([k, val]) => `${k}=${val}`).join("; ")
    return Object.entries(lines).map(([part, line]) => [part, named(scene.props), `${v.states}@${v.dark ? "dark" : "light"}${v.width === 375 ? " narrow" : ""}`, text(line)])
  }

  // One line per distinct style of a part and its props: every case that resolves to it, then the style.
  async function measuring() {
    const styles = new Map()
    const items = views([false, true], true)
    const replies = await askAll(items)
    for (const answer of replies) {
      for (const [part, props, at, style] of answer.rows ?? []) {
        const key = [component, part, props, style].join("\t")
        styles.set(key, [...new Set([...(styles.get(key) ?? []), at])])
      }
    }
    const lines = [...styles].map(([key, cases]) => { const [c, part, props, style] = key.split("\t"); return `M\t${[c, part, props, cases.join("|"), style].join("\t")}` })
    document.body.replaceChildren(Object.assign(document.createElement("pre"), { id: "out", textContent: lines.join("\n") }))
  }

  window.addEventListener("DOMContentLoaded", async () => {
    const needsData = query.has("view") ? (mode === "ours" || mode === "audit") : (mode !== "parts" && mode !== "measure")
    if (needsData) await loadData()
    if (query.has("view")) return view()
    if (mode === "parts") return listed()
    if (mode === "audit") return audited()
    if (mode === "measure") return measuring()
    laidOut(window.data.views.map(v => [v, v.clip]))
  })
})()
