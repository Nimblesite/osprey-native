// What a view asks Osprey for [DESIGN-CORE-VERIFY]: one request for each element drawn, with the props and states that element has.
// A picture holds other components too, such as a button in a dialog, and each asks for its own component's style.
(() => {
  const named = props => Object.entries(props).filter(([, v]) => v !== "false").map(([k, v]) => `${k}=${v}`).join(",")
  const truth = yes => (yes ? "true" : "false")
  const controls = ["accordion-trigger", "button", "checkbox", "input", "radio-group-item", "select-item", "select-trigger", "switch", "table-row", "tabs-trigger", "textarea"].map(slot => `[data-slot="${slot}"]`).concat('[data-slot$="-menu-item"]', '[data-slot$="-menu-checkbox-item"]', '[data-slot$="-menu-radio-item"]', '[data-slot$="-menu-sub-trigger"]').join(",")
  const opens = /^(accordion-trigger|select-trigger|table-row|.*-menu-sub-trigger)$/
  const chosen = ["checked", "active", "on", "selected"]

  // The component a part belongs to: the longest name that starts it.
  const homeOf = (part, component) => [...new Set(window.oracle.list().map(s => s.component))].filter(c => part === c || part.startsWith(`${c}-`)).sort((a, b) => b.length - a.length)[0] ?? component

  const menu = el => {
    const row = el.closest('[data-slot$="-item"], [data-slot$="-label"], [data-slot$="-sub-trigger"]')
    return { variant: row?.dataset.variant ?? "default", inset: truth(row?.hasAttribute("data-inset")) }
  }
  // The props an element shows by where it stands, whatever the view asked of its subject.
  const standing = {
    button: el => ({ variant: el.dataset.variant ?? "default", size: el.dataset.size ?? "default", icon: truth(el.querySelector(":scope > svg")) }),
    input: el => ({ type: el.type === "file" ? "file" : "text" }),
    accordion: el => ({ last: truth(el.closest('[data-slot="accordion-item"]')?.matches(":last-child")) }),
    select: el => { const list = el.closest('[data-slot="select-content"]'); return list ? { position: list.dataset.side ? "popper" : "item-aligned" } : {} },
    table: el => ({ last: truth(el.closest("tr:last-child") && !el.closest("thead")), checkbox: truth(el.closest("th, td")?.querySelector("[role=checkbox]")) }),
    "dropdown-menu": menu, "context-menu": menu,
  }
  const props = (el, home, scene) => ({ ...(home === scene.component ? scene.props : {}), ...standing[home]?.(home === "button" ? el.closest("button, a") : el) })

  // The states an element's own control is in, as its attributes say. A label takes after the control before it, if that is its peer.
  function states(el, home, scene, v, at) {
    if (home === scene.component && at.contains(el)) return v.states
    const control = el.closest(controls) ?? (home === "label" && el.previousElementSibling?.matches(controls) ? el.previousElementSibling : undefined)
    if (!control) return home === scene.component && v.app.includes("open") ? "open" : ""
    const off = control.matches(":disabled, [data-disabled]")
    if (home === "label") return off && control.matches(".peer") ? "disabled" : ""
    const open = opens.test(control.dataset.slot) && (control.dataset.state === "open" || control.querySelector("[aria-expanded=true]"))
    return [chosen.includes(control.dataset.state) && "selected", open && "open", control.getAttribute("aria-invalid") === "true" && "invalid", off && "disabled"].filter(Boolean).join(",")
  }

  window.subject = scene => document.getElementById("subject") ?? document.querySelector(scene.component === "sonner" ? "[data-action]" : `[data-slot="${scene.primary}"]`)
  window.requests = (scene, v, at) => window.parts().map(({ el, part }) => {
    const component = homeOf(part, scene.component)
    return JSON.stringify({ op: "style", component, part, props: named(props(el, component, scene)), states: states(el, component, scene, v, at), dark: v.dark, width: 1024 })
  })
})()
