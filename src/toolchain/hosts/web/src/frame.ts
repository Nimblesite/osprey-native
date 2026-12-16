// The display's frames for an application that draws its own movement ([UI-SCENE]): the `browser` namespace's `frame` answers
// once, when the display next draws. The application asks again while something moves, so a page at rest costs nothing.

import type { Completion } from "../../../vscode-extension/client/src/osprey-ui/asks";

/** The next display frame's moment in milliseconds, and whether the person asked their system for less motion (WCAG 2.3.3). */
export function frame(signal: AbortSignal): Promise<Completion> {
  if (signal.aborted) return Promise.reject(signal.reason);
  return new Promise((resolve, reject) => {
    const gone = (): void => { cancelAnimationFrame(wanted); reject(signal.reason); };
    const wanted = requestAnimationFrame((now) => {
      signal.removeEventListener("abort", gone);
      resolve({ detail: JSON.stringify({ now, reduced: matchMedia("(prefers-reduced-motion: reduce)").matches }) });
    });
    signal.addEventListener("abort", gone, { once: true });
  });
}
