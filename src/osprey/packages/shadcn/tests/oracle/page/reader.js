// Reads what Chromium resolved for every element of the scene as one BoxStyle line [DESIGN-CORE-VERIFY].
// Lengths, shares, opacities and alphas are integers in thousandths, so every language compares the same text.
(() => {
  const milli = n => Math.round(n * 1000)
  const px = text => (text === "normal" || text === "auto" || text === "none" || !text ? 0 : parseFloat(text))
  const rgbOfLinear = v => { const c = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.max(v, 0) ** (1 / 2.4) - 0.055; return Math.round(255 * Math.min(1, Math.max(0, c))) }
  function ofOklab(L, a, b) {
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3
    return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s].map(rgbOfLinear)
  }
  function colour(text) {
    const nums = text.slice(text.indexOf("(") + 1).replace("srgb ", "").split(/[\s,/)]+/).filter(Boolean).map(t => (t === "none" ? 0 : t.endsWith("%") ? parseFloat(t) / 100 : parseFloat(t)))
    const alpha = nums.length > 3 ? nums[3] : 1
    const turn = nums[2] * Math.PI / 180
    const rgb = text.startsWith("oklch") ? ofOklab(nums[0], nums[1] * Math.cos(turn), nums[1] * Math.sin(turn)) : text.startsWith("oklab") ? ofOklab(nums[0], nums[1], nums[2]) : text.startsWith("rgb") ? nums.slice(0, 3) : text.startsWith("color(srgb") ? nums.map(n => Math.round(n * 255)).slice(0, 3) : undefined
    if (!rgb) throw new Error(`unknown colour ${text}`)
    return alpha === 0 ? "" : `${rgb.join(" ")} ${milli(alpha)}`
  }
  function length(text) {
    if (/^(auto|none|normal|fit-content|max-content|min-content)$/.test(text)) return ""
    let share = 0, points = 0
    for (const [, sign, n, unit] of text.matchAll(/([+-]?)\s*(-?[\d.e+-]*\d)(px|%|rem)/g)) {
      const v = (sign === "-" ? -1 : 1) * parseFloat(n)
      if (unit === "%") share += v / 100; else points += unit === "rem" ? v * 16 : v
    }
    return `${milli(share)} ${milli(points)}`
  }
  const edges = values => (values.every(v => v === 0) ? "" : values.map(milli).join(" "))
  const aligns = { center: "Center", end: "End", right: "End", "space-between": "Between", start: "Start", left: "Start", stretch: "Stretch", baseline: "Start" }
  const align = (names, fallback) => { const hit = names.map(n => aligns[n.split(" ").pop().replace(/^(flex-|flow-|-webkit-)/, "")]).find(Boolean); return hit && hit !== fallback ? hit : "" }
  const flows = { row: "Row", column: "Column", "row-reverse": "RowReverse", "column-reverse": "ColumnReverse" }
  const flow = css => (css.display.includes("flex") ? flows[css.flexDirection] : css.display.includes("grid") ? "Grid" : "")
  function shadows(text) {
    if (text === "none") return { ring: "", shadow: "" }
    const layers = text.split(/,\s*(?=(?:rgba?|oklch|oklab|color)\()/).map(l => {
      const close = l.indexOf(")") + 1
      return { colour: colour(l.slice(0, close)), n: l.slice(close).replace("inset", "").trim().split(/\s+/).map(px), inset: l.includes("inset") }
    }).filter(l => l.colour)
    const isRing = l => !l.inset && l.n[0] === 0 && l.n[1] === 0 && l.n[2] === 0
    const rings = layers.filter(isRing).filter(l => l.n[3] > 0)
    const [inner, outer] = rings.length === 2 ? rings : [undefined, rings[0]]
    const gap = inner ? inner.n[3] : 0
    return {
      ring: outer ? `${milli(outer.n[3] - gap)} ${milli(gap)} / ${outer.colour} / ${inner ? inner.colour : ""}` : "",
      shadow: layers.filter(l => !isRing(l)).map(l => `${l.n.map(milli).join(" ")} ${l.inset ? "inset " : ""}/ ${l.colour}`).join(", "),
    }
  }
  const classed = (el, name) => (el.getAttribute("class") ?? "").split(/\s+/).includes(name) || el.hasAttribute(`data-${name}`)
  const curves = { linear: "0 0 1000 1000", ease: "250 100 250 1000", "ease-out": "0 0 580 1000", "ease-in": "420 0 1000 1000", "ease-in-out": "420 0 580 1000" }
  const curve = text => curves[text] ?? text.replace(/cubic-bezier\(|\)/g, "").split(",").map(n => milli(parseFloat(n))).join(" ")
  const ms = text => Math.round(parseFloat(text) * (text.endsWith("ms") ? 1 : 1000))
  const first = text => text.split(/,(?![^(]*\))/)[0].trim()
  // What a length in a custom property comes to once used.
  const used = text => {
    const probe = document.body.appendChild(document.createElement("div"))
    probe.style.marginLeft = text
    const found = px(getComputedStyle(probe).marginLeft)
    probe.remove()
    return found
  }
  function motion(css) {
    const moves = css.transitionProperty !== "none" && first(css.transitionDuration) !== "0s"
    const named = first(css.animationName).replace(/^accordion-(up|down)$/, "accordion")
    const enter = named === "enter" ? ["opacity", "scale", "translate-x", "translate-y"].map(n => css.getPropertyValue(`--tw-enter-${n}`).trim() || (n.startsWith("t") ? "0" : "1")) : []
    const asNumber = t => (t.endsWith("%") ? parseFloat(t) / 100 : parseFloat(t))
    const slide = Math.max(0, ...enter.slice(2).map(used).map(Math.abs))
    return {
      transition: moves ? `${ms(first(css.transitionDuration))} / ${curve(first(css.transitionTimingFunction))} / ${css.transitionProperty.split(", ").filter(n => !n.startsWith("--")).join(", ")}` : "",
      animation: named === "none" ? "" : `${named} ${ms(first(css.animationDuration))} / ${curve(first(css.animationTimingFunction))}${enter.length ? ` / ${milli(asNumber(enter[0]))} ${milli(asNumber(enter[1]))} ${milli(slide)}` : ""}`,
    }
  }
  // Chromium reports used lengths for a pseudo-element; its line stretches between two pins, so those lengths are the parent's.
  function pinLine(fields, across) {
    const pins = fields.pins.split(" / ")
    if (across) { fields.width = ""; pins[0] = "auto" } else { fields.height = ""; pins[3] = "auto" }
    fields.pins = pins.join(" / ")
  }
  // A pseudo-element reports its used width; upstream's `file:inline-flex` button keeps to its words.
  const hugging = ({ width: _, ...fields }) => ({ ...fields, inline: "1" })
  function line(el, pseudo) {
    const css = getComputedStyle(el, pseudo)
    const raw = pseudo ? { get: name => css.getPropertyValue(name) } : { get: name => { const v = el.computedStyleMap().get(name); return v ? v.toString() : "" } }
    if (el.style.animationName === "none") el.style.animationName = ""  // Radix holds the first mount still
    const move = motion(css)
    stillSheet.disabled = false
    const sides = ["Top", "Right", "Bottom", "Left"]
    const widths = sides.map(s => px(css[`border${s}Width`]))
    const radius = v => { const n = px(v); return n > 9999 ? 9999 : v.endsWith("%") ? -1 : n }
    const { ring, shadow } = shadows(css.boxShadow)
    const bound = (name, skip) => { const found = skip ? "" : length(raw.get(name)); return name.startsWith("min") && found === "0 0" ? "" : found }
    const byHost = /(max-h-\(--radix|min-w-\[var\(--radix|h-\[var\(--radix)/.exec(el.getAttribute("class") ?? "") && !pseudo
    const size = {
      width: bound("width"), height: bound("height", byHost && /h-\[var/.test(el.className)),
      minWidth: bound("min-width", byHost && /min-w-\[var/.test(el.className)), minHeight: bound("min-height"),
      maxWidth: bound("max-width"), maxHeight: bound("max-height", byHost && /max-h-/.test(el.className)),
    }
    const pinned = (css.position === "absolute" || css.position === "fixed") && !el.hasAttribute("data-sonner-toast")
    const grid = css.display.includes("grid")
    const moved = css.translate === "none" ? "" : (([x, y]) => `${length(x)} / ${length(y ?? "0px")}`)(css.translate.split(/\s(?![^(]*\))/))
    const shift = moved === "0 0 / 0 0" ? "" : moved
    const fields = {
      paint: colour(css.backgroundColor), ink: colour(el instanceof SVGElement && css.fill !== "none" && css.fill !== "rgb(0, 0, 0)" ? css.fill : css.color),
      border: widths.some(Boolean) ? `${widths.map(milli).join(" ")} / ${colour(css[`border${sides[widths.findIndex(Boolean)]}Color`])}` : "",
      corners: edges(["TopLeft", "TopRight", "BottomRight", "BottomLeft"].map(c => radius(css[`border${c}Radius`]))),
      outline: css.outlineStyle === "none" || px(css.outlineWidth) === 0 ? "" : `${milli(px(css.outlineWidth))} ${milli(px(css.outlineOffset))} / ${colour(css.outlineColor)}${css.outlineStyle === "auto" ? " / platform" : ""}`,
      ring, shadow,
      text: `${milli(px(css.fontSize))} ${css.fontWeight} ${milli(px(css.lineHeight))} ${milli(px(css.letterSpacing))}`,
      underline: css.textDecorationLine.includes("underline") ? `${milli(px(css.textUnderlineOffset))}` : "",
      textAlign: align([css.textAlign], "Start"), nowrap: css.whiteSpaceCollapse && css.textWrapMode === "nowrap" ? "1" : "",
      padding: edges(sides.map(s => px(css[`padding${s}`]))),
      margin: edges(sides.map(s => px(raw.get(`margin-${s.toLowerCase()}`)))),
      gap: edges([px(css.rowGap), px(css.columnGap)]),
      ...size,
      flow: flow(css), align: flow(css) ? align([css.alignItems, ...(grid ? [css.alignContent] : [])], "Stretch") : "",
      // A grid places its children by `justify-items`; `justify-content` moves its tracks, which matters only where they are centred.
      justify: flow(css) ? align(grid ? [css.justifyItems, ...(css.justifyContent === "center" ? ["center"] : [])] : [css.justifyContent], grid ? "Stretch" : "Start") : "",
      hug: raw.get("width") === "fit-content" ? "1" : "", hugHeight: raw.get("height") === "fit-content" ? "1" : "", inline: classed(el, "inline-flex") && !pseudo ? "1" : "", grow: css.flexGrow === "1" ? "1" : "", trailing: raw.get("margin-left") === "auto" || /end$/.test(css.justifySelf) ? "1" : "",
      column: css.gridColumnStart === "auto" ? "" : css.gridColumnStart, row: /^\d+$/.test(css.gridRowStart) ? css.gridRowStart : "", rowSpan: css.gridRowEnd.startsWith("span") ? css.gridRowEnd.slice(5) : css.gridRowStart.startsWith("span") ? css.gridRowStart.slice(5) : "",
      pins: pinned ? ["top", "right", "bottom", "left"].map(s => length(raw.get(s)) || "auto").join(" / ") : "",
      shift, turn: css.rotate === "none" ? "" : `${milli(parseFloat(css.rotate))}`,
      clip: css.overflowX !== "visible" && !["INPUT", "TEXTAREA", "svg"].includes(el.tagName) ? "1" : "", opacity: css.opacity === "1" ? "" : `${milli(parseFloat(css.opacity))}`,
      transition: move.transition, animation: move.animation,
    }
    if (pseudo === "::after") pinLine(fields, el.closest("[data-orientation]").dataset.orientation === "horizontal")
    stillSheet.disabled = true
    return Object.fromEntries(Object.entries(fields).filter(([, v]) => v !== ""))
  }
  const stillStyle = document.createElement("style")
  stillStyle.textContent = "*,*::before,*::after,*::placeholder{transition:none!important;animation:none!important}"
  document.head.append(stillStyle)
  const stillSheet = stillStyle.sheet
  stillSheet.disabled = true
  const toasts = { "data-sonner-toast": "toast", "data-icon": "toast-icon", "data-content": "toast-content", "data-title": "toast-title", "data-description": "toast-description", "data-action": "toast-action", "data-cancel": "toast-cancel" }
  const named = el => el.dataset.slot || Object.entries(toasts).find(([a]) => el.hasAttribute(a) && el.closest("[data-sonner-toaster]"))?.[1]
  // Upstream gives these parts no style: they wrap or become the app's own element.
  const plain = /^((dropdown-menu|context-menu|tooltip)-trigger|popover-anchor|.*-menu-radio-group|.*-radio-group(?<!^radio-group)|select-group|accordion)$/
  function partOf(el) {
    // A button that opens a layer wears the layer's name for its trigger.
    if (el.dataset.variant && /^(dropdown-menu|popover|tooltip)-trigger$/.test(named(el) ?? "")) return "button"
    if (plain.test(named(el) ?? "")) return undefined
    if (el.closest("tfoot") && /^table-(row|cell)$/.test(named(el))) return named(el).replace("table-", "table-footer-")
    if (named(el)) return named(el)
    const owner = el.parentElement?.closest("[data-slot]")
    if (!owner) return undefined
    const slot = owner.dataset.slot
    if (el.tagName === "svg") return slot === "tooltip-content" ? "tooltip-arrow" : `${slot}-icon`
    if (el.hasAttribute("data-radix-select-viewport")) return "select-viewport"
    if (el.tagName === "SPAN" && slot === "select-item") return "select-item-text"
    if (el.tagName === "P" && slot === "alert-description") return "alert-description-paragraph"
    if (slot === "accordion-content") return "accordion-content-body"
    if (el.tagName === "SPAN" && /checkbox-item|radio-item/.test(slot) && el.className.includes("absolute")) return `${slot}-indicator`
    return undefined
  }
  // Every part on the page with its element, first of each name only when measuring.
  // A header's row is a table row that is never the last one.
  window.partOf = el => (el.tagName === "TR" && el.closest("thead") ? "table-row" : named(el) === "checkbox" && el.closest("[data-slot=table]") ? "table-checkbox" : partOf(el))
  window.still = on => { stillSheet.disabled = !on }
  window.read = within => {
    const out = {}
    for (const el of document.querySelectorAll("#stage *, body > :not(#stage):not(script) *, body > [data-slot]")) {
      const part = partOf(el)
      if (!part || part in out || within && !within.contains(el)) continue
      if (part === "checkbox" && el.closest("[data-slot=table]")) {
        if (el.closest("tbody td")) out["table-checkbox"] = { el, line: (({ ink, text, nowrap, shift }) => ({ ink, text, nowrap, shift }))(line(el)) }
        continue
      }
      out[part] = { el, line: line(el) }
      if (el.type === "file") {
        out["input-file-button"] = { el, line: hugging(line(el, "::file-selector-button")) }
        continue
      }
      if (part === "input" || part === "textarea") out[`${part}-placeholder`] = { el, line: { ink: line(el, "::placeholder").ink, text: out[part].line.text } }
      if (part === "input") out["input-selection"] = { el, line: (({ ink, paint }) => ({ paint, ink, text: out[part].line.text }))(line(el, "::selection")) }
      if (part === "tabs-trigger") out["tabs-trigger-line"] = { el, line: line(el, "::after") }
    }
    window.seen = out
    return Object.fromEntries(Object.entries(out).map(([k, v]) => [k, v.line]))
  }
})()
