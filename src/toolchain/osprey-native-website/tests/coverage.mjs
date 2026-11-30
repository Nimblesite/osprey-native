// Line coverage of the site's own script, src/js/site.js, from Chromium's V8 coverage of every page
// a journey opens, written as lcov to coverage/site.lcov for the repository's coverage gate.
// V8 reports nested byte ranges with counts; the innermost range holding a line's first code
// character decides whether that line ran. Blank and comment-only lines are not counted.
import fs from "node:fs";
import path from "node:path";

const SCRIPT = /\/js\/site\.js(\?|$)/;
const hits = new Map();

function byteCounts(source, functions) {
  const counts = new Array(source.length).fill(0);
  const ranges = functions.flatMap((fn) => fn.ranges).sort((a, b) => a.startOffset - b.startOffset || b.endOffset - a.endOffset);
  for (const { startOffset, endOffset, count } of ranges) counts.fill(count, startOffset, endOffset);
  return counts;
}

function record({ source, functions }) {
  const counts = byteCounts(source, functions);
  let offset = 0;
  source.split("\n").forEach((line, index) => {
    const code = line.search(/\S/);
    if (code !== -1 && !line.trimStart().startsWith("//")) {
      hits.set(index + 1, (hits.get(index + 1) ?? 0) + counts[offset + code]);
    }
    offset += line.length + 1;
  });
}

/** Start collecting on `page`; call `checkpoint` before each navigation. */
export const watch = (page) => page.coverage.startJSCoverage({ resetOnNavigation: false });

/** Stop collecting on `page` and add its site.js entries. */
export async function collect(page) {
  for (const entry of await page.coverage.stopJSCoverage()) if (SCRIPT.test(entry.url)) record(entry);
}

/** Before `page` leaves its document: Chromium drops a closed document's coverage, so take it first. */
export async function checkpoint(page) {
  await collect(page);
  await watch(page);
}

/** Write the merged lcov for src/js/site.js under `root`. */
export function write(root) {
  if (hits.size === 0) return;
  const lines = [...hits].map(([line, count]) => `DA:${line},${count}`);
  const covered = [...hits.values()].filter((count) => count > 0).length;
  fs.mkdirSync(path.join(root, "coverage"), { recursive: true });
  fs.writeFileSync(path.join(root, "coverage", "site.lcov"), ["TN:", "SF:src/js/site.js", ...lines, `LH:${covered}`, `LF:${hits.size}`, "end_of_record", ""].join("\n"));
}
