// Compares two pictures cell by cell [DESIGN-CORE-VERIFY]: a pixel differs when a channel moves by more than 4 of 255,
// which is what rounding colours to bytes adds up to where a ring, a border and a fill meet on one edge.
(async () => {
  const pixels = async name => {
    const picture = await new Promise((done, fail) => Object.assign(new Image(), { onload() { done(this) }, onerror: fail, src: name }))
    const canvas = Object.assign(document.createElement("canvas"), { width: picture.width, height: picture.height }).getContext("2d", { willReadFrequently: true })
    canvas.drawImage(picture, 0, 0)
    return canvas.getImageData(0, 0, picture.width, picture.height)
  }
  const query = new URLSearchParams(location.search)
  const [a, b] = [await pixels(query.get("a")), await pixels(query.get("b"))]
  const lines = []
  // A view's box is in CSS pixels; the picture is in device pixels.
  const scale = Number(query.get("scale"))
  if (a.width !== b.width || a.height !== b.height) lines.push(`S\t${a.width}x${a.height} against ${b.width}x${b.height}`)
  else for (const [label, [x0, y0, w, h]] of query.has("whole") ? [["", [0, 0, a.width, a.height]]] : window.data.views.map(v => [v.title, v.box.map(n => n * scale)])) {
    let [count, worst, left, top, right, bottom] = [0, 0, Infinity, Infinity, 0, 0]
    for (let y = y0; y < y0 + h; y++) for (let x = x0; x < x0 + w; x++) {
      const i = (y * a.width + x) * 4
      const gap = Math.max(...[0, 1, 2, 3].map(c => Math.abs(a.data[i + c] - b.data[i + c])))
      worst = Math.max(worst, gap)
      if (gap <= 4) continue
      count++
      ;[left, top, right, bottom] = [Math.min(left, x - x0), Math.min(top, y - y0), Math.max(right, x - x0), Math.max(bottom, y - y0)]
    }
    if (count) lines.push(`D\t${label}\t${count}\t${worst}\t${left},${top} to ${right},${bottom}`)
  }
  document.body.replaceChildren(Object.assign(document.createElement("pre"), { id: "out", textContent: lines.join("\n") || "same" }))
})()
