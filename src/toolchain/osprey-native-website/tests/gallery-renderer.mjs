// Runs in the page before the gallery: counts what each canvas draws, by WebGL2 and by the 2D context, as
// `window.galleryRenderer(canvas)` reports ([SHADCN-GALLERY-FERROUI]).
export function countDraws() {
  const contexts = new WeakMap();
  const glDraws = new WeakMap();
  let canvas2dDraws = 0;
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (kind, ...options) {
    const context = Reflect.apply(getContext, this, [kind, ...options]);
    if (context !== null) contexts.set(this, kind);
    return context;
  };
  const canvas2d = CanvasRenderingContext2D.prototype;
  for (const method of ["fill", "fillRect", "fillText", "stroke", "strokeRect", "strokeText", "drawImage", "putImageData"]) {
    const draw = canvas2d[method];
    canvas2d[method] = function (...args) {
      canvas2dDraws += 1;
      return Reflect.apply(draw, this, args);
    };
  }
  const gl = WebGL2RenderingContext.prototype;
  for (const method of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced", "blitFramebuffer"]) {
    const draw = gl[method];
    gl[method] = function (...args) {
      const result = Reflect.apply(draw, this, args);
      glDraws.set(this.canvas, (glDraws.get(this.canvas) ?? 0) + 1);
      return result;
    };
  }
  window.galleryRenderer = (canvas) => ({
    kind: contexts.get(canvas), glDraws: glDraws.get(canvas) ?? 0, canvas2dDraws,
  });
}
