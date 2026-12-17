// [SHADCN-ICONS] Measure the pinned Lucide nodes with Chromium's SVG geometry API.
const svgNS = "http://www.w3.org/2000/svg";
const number = /^[\s,]*([-+]?(?:\d*\.\d+|\d+\.?\d*)(?:e[-+]?\d+)?)/i;
const coordinate = value => Number(value.toFixed(3));
const pointsAt = (shape, length) => {
  const { x, y } = shape.getPointAtLength(length);
  return [coordinate(x), coordinate(y)];
};

function movePoint(segment) {
  const x = number.exec(segment.slice(1));
  const y = x && number.exec(segment.slice(1 + x[0].length));
  if (!x || !y) throw Error(`Invalid move: ${segment}`);
  return { x: Number(x[1]), y: Number(y[1]), tail: segment.slice(1 + x[0].length + y[0].length) };
}

function absoluteStart(segment, end) {
  if (!segment.startsWith("m")) return segment;
  const { x, y, tail } = movePoint(segment);
  return `M${end[0] + x} ${end[1] + y}${number.test(tail) ? "l" : ""}${tail}`;
}

function sample(shape) {
  const length = shape.getTotalLength();
  const steps = Math.max(1, Math.ceil(length / 0.75));
  if (!Number.isFinite(length) || length < 0) throw Error(`Invalid icon length: ${shape.outerHTML}`);
  if (length === 0) return [];
  const points = Array.from({ length: steps + 1 }, (_, i) => pointsAt(shape, length * i / steps)).flat();
  return [`none~current~2~${points.join(" ")}`];
}

function paths(shape, d) {
  let end = [0, 0];
  return [...d.matchAll(/[Mm][^Mm]*/g)].flatMap(([segment]) => {
    const outline = absoluteStart(segment, end);
    shape.setAttribute("d", outline);
    const mark = sample(shape);
    const last = mark.length ? shape.getPointAtLength(shape.getTotalLength()) : movePoint(outline);
    end = [last.x, last.y];
    return mark;
  });
}

function marks(svg, [tag, attributes]) {
  const shape = document.createElementNS(svgNS, tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (name !== "key") shape.setAttribute(name, value);
  }
  svg.append(shape);
  const result = tag === "path" ? paths(shape, attributes.d) : sample(shape);
  shape.remove();
  return result;
}

function measure(icons) {
  const svg = document.createElementNS(svgNS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  document.body.append(svg);
  return icons.map(([name, nodes]) => {
    const artwork = nodes.flatMap(node => marks(svg, node));
    if (artwork.length === 0) throw Error(`${name} contains no artwork`);
    return `${name}\t${["0 0 24 24", ...artwork].join("^")}`;
  }).join("\n");
}

try {
  document.getElementById("out").textContent = measure(window.lucideNodes);
} catch (error) {
  document.getElementById("out").textContent = `ERROR: ${error.message}`;
}
