// Host states without DevTools [DESIGN-CORE-VERIFY]: every rule that waits on :hover, :active or :focus gets a twin right after it
// that waits on an attribute instead, so marking an element shows it hovered, pressed or focused as a browser forcing the state would.
(() => {
  const twins = { ":hover": "[data-force-hover]", ":active": "[data-force-active]", ":focus-visible": "[data-force-focus-visible]", ":focus": "[data-force-focus]" }
  const pattern = /(?<!\\):(hover|active|focus-visible|focus)(?![\w-])/g
  function twin(container) {
    for (let index = container.cssRules.length - 1; index >= 0; index--) {
      const rule = container.cssRules[index]
      if (rule.cssRules) twin(rule)
      if (!rule.selectorText?.match(pattern)) continue
      const selector = rule.selectorText.replace(pattern, m => twins[m])
      container.insertRule(selector + rule.cssText.slice(rule.cssText.indexOf("{") - 1), index + 1)
    }
  }
  // The browser's own focus ring is no rule a page can twin, so it is written as the browser writes it, beneath every layer of the page.
  const platform = "@layer platform { [data-force-focus-visible] { outline: auto 1px -webkit-focus-ring-color } :any-link[data-force-focus-visible] { outline-offset: 1px } }"
  window.forceable = () => { for (const sheet of document.styleSheets) twin(sheet); document.styleSheets[0].insertRule(platform, 0) }
  window.force = (el, states) => states.forEach(s => el.setAttribute(`data-force-${s}`, ""))
})()
