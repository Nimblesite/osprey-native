// The system's light or dark setting, as the page's own query asks for it: headless Chromium has no switch for it.
(() => {
  const query = new URLSearchParams(location.search)
  const dark = query.has("view") ? JSON.parse(query.get("view")).dark : query.get("dark") === "1"
  const asked = window.matchMedia.bind(window)
  window.matchMedia = text => (text.includes("prefers-color-scheme") ? { matches: text.includes("dark") === dark, media: text, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} } : asked(text))
  if (query.get("mode") === "measure") document.documentElement.dataset.measure = ""
})()
