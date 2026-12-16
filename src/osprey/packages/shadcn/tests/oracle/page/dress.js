// Draws a scene from Osprey's styles alone [DESIGN-CORE-VERIFY]: upstream's classes and stylesheet go, and each part wears the
// BoxStyle the wasm build answered. What stays is the host's: elements, icons, and where a popup library put its frame.
(() => {
  const faces = { sans: "ui-sans-serif, system-ui, sans-serif", mono: "ui-monospace, monospace" }
  // `rgb()` keeps alpha to a byte; `color()` keeps all of it, as the colours shadcn mixes do.
  const colour = c => `color(srgb ${c.red / 255} ${c.green / 255} ${c.blue / 255} / ${c.alpha})`
  // A share inside calc() counts as auto when a browser sizes the parent to its content, so a plain length stays plain.
  const length = l => (l.share === 0 ? `${l.points}px` : l.points === 0 ? `${l.share * 100}%` : `calc(${l.share * 100}% + ${l.points}px)`)
  const extent = (e, natural = "auto") => (e.kind === "sized" ? length(e) : natural)
  const track = e => (e.kind !== "sized" ? "auto" : e.share > 0 ? `minmax(0, ${e.share}fr)` : `${e.points}px`)
  const edges = e => `${e.top}px ${e.right}px ${e.bottom}px ${e.left}px`
  const place = { start: "start", center: "center", end: "end", stretch: "stretch", between: "space-between" }
  const flows = { row: "row", column: "column", "row-reverse": "row-reverse", "column-reverse": "column-reverse" }
  const paint = p => (p.kind === "solid" ? colour(p.colour) : "transparent")
  const ring = r => (r.width > 0 ? [`0 0 0 ${r.offset}px ${colour(r.offsetColour)}`, `0 0 0 ${r.offset + r.width}px ${colour(r.colour)}`] : [])
  const shadow = s => `${s.inset ? "inset " : ""}${s.x}px ${s.y}px ${s.blur}px ${s.spread}px ${colour(s.colour)}`

  function laid({ flow, align, justify, inline, columns, rows }) {
    if (flow === "block") return {}
    const grid = flow === "grid"
    return {
      display: `${inline ? "inline-" : ""}${grid ? "grid" : "flex"}`,
      ...(grid ? { "grid-template-columns": columns.map(track).join(" ") || "none", "grid-template-rows": rows.map(track).join(" ") || "none", "justify-items": place[justify] } : { "flex-direction": flows[flow] }),
      "align-items": align === "stretch" ? "normal" : place[align], ...(grid ? {} : { "justify-content": place[justify] }),
    }
  }
  // A layer over the window hangs from the window; everything else from its parent.
  const placed = (p, layer) => (p.kind === "pinned" ? { position: layer ? "fixed" : "absolute", top: extent(p.top), right: extent(p.right), bottom: extent(p.bottom), left: extent(p.left) } : { position: "relative" })
  const inParent = l => ({ "flex-grow": l.grow ? "1" : "0", ...(l.grow ? { "flex-basis": "0%" } : {}), "grid-column": l.column ? `${l.column}` : "auto", ...(l.row || l.rowSpan > 1 ? { "grid-row": `${l.row || "auto"} / span ${l.rowSpan}` } : {}), ...(l.trailing ? { "margin-left": "auto", "justify-self": "end" } : {}) })
  const worded = t => ({
    "font-family": faces[t.family] ?? t.family, "font-size": `${t.size}px`, "font-weight": t.weight, "line-height": `${t.lineHeight}px`, "letter-spacing": `${t.tracking}px`,
    "text-align": t.align, "white-space": t.wrap ? "normal" : "nowrap", "text-decoration-line": t.underline ? "underline" : "none", "text-underline-offset": t.underlineOffset ? `${t.underlineOffset}px` : "auto",
  })

  // A placed row paints apart from its table's shared borders, so a table's inner boxes stay unplaced.
  const inTable = el => el.matches("thead, tbody, tfoot, tr, th, td, caption")
  function css(s, layer) {
    const size = s.size
    const found = {
      "background-color": paint(s.paint), color: colour(s.ink), "border-style": "solid", "border-width": edges(s.border.widths), "border-color": colour(s.border.colour),
      "border-radius": `${s.corners.topLeft}px ${s.corners.topRight}px ${s.corners.bottomRight}px ${s.corners.bottomLeft}px`,
      outline: s.outline.width > 0 ? `${s.outline.width}px ${s.outline.platform ? "auto" : "solid"} ${colour(s.outline.colour)}` : "none", "outline-offset": `${s.outline.offset}px`,
      "box-shadow": [...ring(s.ring), ...s.shadows.map(shadow)].join(", ") || "none", ...worded(s.text),
      padding: edges(s.padding), margin: edges(s.margin), "row-gap": `${s.gap.row}px`, "column-gap": `${s.gap.column}px`,
      "min-width": extent(size.minWidth), "min-height": extent(size.minHeight), "max-width": extent(size.maxWidth, "none"), "max-height": extent(size.maxHeight, "none"),
      ...laid(s.layout), ...placed(s.placement, layer), ...inParent(s.layout),
      // Even a move of nothing would hold fixed layers inside this box, so only a real one is written.
      ...([s.shift.x, s.shift.y].some(l => l.share || l.points) ? { translate: `${length(s.shift.x)} ${length(s.shift.y)}` } : {}), ...(s.turn ? { rotate: `${s.turn}deg` } : {}), opacity: s.opacity, ...(s.clip ? { overflow: "hidden" } : {}),
    }
    if (size.width.kind === "sized") found.width = length(size.width)
    else if (s.layout.hug) found.width = "fit-content"
    if (size.height.kind === "sized") found.height = length(size.height)
    else if (s.layout.hugHeight) found.height = "fit-content"
    return found
  }

  const block = fields => Object.entries(fields).map(([k, v]) => `${k}: ${v} !important`).join("; ")
  // Parts a browser draws inside another element, and where.
  const inner = { "input-placeholder": "::placeholder", "textarea-placeholder": "::placeholder", "input-selection": "::selection", "input-file-button": "::file-selector-button", "tabs-trigger-line": "::after" }
  const owners = { input: ["input-placeholder", "input-selection", "input-file-button"], textarea: ["textarea-placeholder"], "tabs-trigger": ["tabs-trigger-line"], "table-checkbox": ["checkbox"] }
  // A checkbox in a table is the app's own checkbox, which the table only moves.
  const homes = { "table-checkbox": { checkbox: "checkbox" } }
  let worn = []

  const everything = () => [...document.querySelectorAll("#stage *, body > :not(#stage):not(script) *, body > [data-slot]")]
  // Which parts the scene has, and whether each is under the part that has the state.
  window.parts = selector => {
    const at = document.querySelector(selector)
    worn = everything().map(el => ({ el, part: window.partOf(el), solid: el instanceof SVGElement && !["none", "rgb(0, 0, 0)"].includes(getComputedStyle(el).fill) })).filter(w => w.part)
    return worn.flatMap(({ el, part }) => [part, ...(owners[part] ?? [])].map(name => ({ name, home: homes[part]?.[name], first: el.matches("thead tr"), own: at.contains(el) })))
  }
  function framed(el, kept) {
    const now = getComputedStyle(el)
    const places = now.position === "static" || el.style.position ? [] : ["position", "top", "right", "bottom", "left", "transform", "z-index", ...(now.width === "1px" || el.hasAttribute("data-sonner-toaster") ? ["width"] : []), ...(now.width === "1px" ? ["height", "overflow", "clip-path", "white-space"] : [])]
    for (const [name, value] of [...kept, ...places].map(n => [n, now.getPropertyValue(n)])) el.style.setProperty(name, value, "important")
  }
  window.dress = styles => {
    const own = document.head.appendChild(Object.assign(document.createElement("style"), { id: "osprey" }))
    const parts = new Map(worn.map(w => [w.el, w.part]))
    for (const el of everything()) {
      // An element upstream gives no name is the host's own frame, and so is a toast's place in its stack: it stays where the host put it.
      if (el.tagName === "svg" && !parts.has(el)) framed(el, ["width", "height", "margin", "flex-shrink"])
      if (!(el instanceof SVGElement) && (!parts.has(el) || parts.get(el) === "toast")) framed(el, parts.has(el) ? [] : ["display"])
    }
    for (const el of everything()) {
      el.removeAttribute("class")
      for (const a of [...el.attributes].filter(a => a.name.startsWith("data-") && !["data-slot", "data-state"].includes(a.name))) el.removeAttribute(a.name)
      if (parts.has(el)) el.dataset.slot = parts.get(el)
    }
    const rules = worn.flatMap(({ el, part, solid }, index) => {
      el.setAttribute("data-osprey", index)
      if (styles[0].layout.inline) el.setAttribute("data-inline-flex", "")
      return [part, ...(owners[part] ?? [])].flatMap(name => {
        const style = styles.shift()
        if (!style) return []
        const at = `[data-osprey="${index}"]${inner[name] ?? ""}`
        if (name.endsWith("-placeholder")) return [`${at} { color: ${colour(style.ink)}; opacity: 1 }`]
        if (name === "table-checkbox") return [`${at}${at} { translate: ${length(style.shift.x)} ${length(style.shift.y)} !important }`]
        if (name === "input-selection") return [`${at} { color: ${colour(style.ink)}; background-color: ${paint(style.paint)} }`]
        return [`${at} { ${block({ ...css(style, el.parentElement === document.body), ...(name.endsWith("-icon") ? { "flex-shrink": "0" } : {}), ...(name === "table" ? { "caption-side": "bottom" } : {}), ...(inTable(el) ? { position: "static" } : {}), ...(solid ? { fill: colour(style.ink) } : {}), ...(name === "tabs-trigger-line" ? { content: '""' } : {}) })} }`]
      })
    })
    document.documentElement.dataset.osprey = "on"
    own.textContent = rules.join("\n")
  }
  window.undress = () => { document.getElementById("osprey")?.remove(); delete document.documentElement.dataset.osprey }
  // The rectangle every part draws in, with the trigger a menu opens from, and room for rings and shadows. A backdrop covers the
  // window, so it does not count.
  window.extents = () => {
    const shown = [...worn.filter(w => !w.part.endsWith("-overlay")).map(w => w.el), ...document.querySelectorAll("[data-slot$=\"-trigger\"]")]
    const boxes = shown.map(el => el.getBoundingClientRect()).filter(b => b.width && b.height)
    const [x, y] = [Math.floor(Math.min(...boxes.map(b => b.left))) - 12, Math.floor(Math.min(...boxes.map(b => b.top))) - 12]
    const [left, top] = [Math.max(0, x), Math.max(0, y)]
    return { x: left, y: top, width: Math.min(1024, Math.ceil(Math.max(...boxes.map(b => b.right))) + 12) - left, height: Math.min(900, Math.ceil(Math.max(...boxes.map(b => b.bottom))) + 12) - top }
  }
})()
