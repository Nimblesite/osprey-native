// The coverage gate [REPO-SPLIT]: merges every report the test jobs wrote, `osprey test
// --coverage-json` reports (*.json) and lcov tracefiles (*.lcov, from cargo llvm-cov, Swift, .NET,
// Kotlin and Node; a relative source path is the workspace's), and gates each project in scripts/coverage-thresholds.json on its own source
// files: those under its path, without the suites under a `tests/` or `test/` folder. A line counts
// as covered when any suite, on any system or memory backend, ran it. Every path this repository's
// `paths` file owns is a project or holds one, or is exempt with its reason, so nothing it ships goes
// ungated; a project with no reported line fails. Reads reports only; runs nothing.
// usage: node scripts/coverage.mjs <workspace> <report...>
import { readFileSync } from 'node:fs'
import { dirname, join, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const MINIMUM = 95
const here = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const [workspace, ...reports] = process.argv.slice(2)
if (!workspace || reports.length === 0) {
  console.error('usage: node scripts/coverage.mjs <workspace> <report...>')
  process.exit(2)
}
const owned = readFileSync(join(here, 'paths'), 'utf8').split(/\r?\n/).filter(Boolean)
const { projects, exempt = {} } = JSON.parse(readFileSync(join(here, 'scripts', 'coverage-thresholds.json'), 'utf8'))
const under = (file, path) => file === path || file.startsWith(`${path}/`)
const suite = (file) => file.split('/').some((part) => part === 'tests' || part === 'test')
const failures = []
for (const path of owned) {
  if (!(path in exempt) && !Object.values(projects).some((project) => under(project.path, path) || under(path, project.path))) failures.push(`${path} is owned by paths but no project gates it`)
}
for (const [name, { threshold }] of Object.entries(projects)) {
  if (!(threshold >= MINIMUM && threshold <= 100)) failures.push(`${name}: threshold ${threshold} is not between ${MINIMUM} and 100`)
}

const lines = new Map()
const add = (absolute, line, count) => {
  const file = relative(resolve(workspace), resolve(absolute)).split(sep).join('/')
  if (suite(file)) return
  const hits = lines.get(file) ?? new Map()
  hits.set(String(line), (hits.get(String(line)) ?? 0) + count)
  lines.set(file, hits)
}
for (const report of reports) {
  const text = readFileSync(report, 'utf8')
  if (report.endsWith('.json')) {
    for (const [absolute, { lines: counts }] of Object.entries(JSON.parse(text).files)) {
      for (const [line, count] of Object.entries(counts)) add(absolute, line, count)
    }
    continue
  }
  let source
  for (const record of text.split(/\r?\n/)) {
    if (record.startsWith('SF:')) source = resolve(workspace, record.slice(3))
    else if (record.startsWith('DA:') && source) {
      const [line, count] = record.slice(3).split(',')
      add(source, line, Number(count))
    }
  }
}

for (const [name, { path, threshold }] of Object.entries(projects)) {
  const counted = [...lines].filter(([file]) => under(file, path)).flatMap(([, hits]) => [...hits.values()])
  const covered = counted.filter((count) => count > 0).length
  const percent = counted.length === 0 ? 0 : Math.floor((covered / counted.length) * 1000) / 10
  console.log(`${name}: ${covered}/${counted.length} lines, ${percent}% (threshold ${threshold}%)`)
  if (counted.length === 0) failures.push(`${name}: no coverage of ${path} was reported`)
  else if (percent < threshold) failures.push(`${name}: coverage ${percent}% is below ${threshold}%`)
}
for (const failure of failures) console.error(failure)
process.exit(failures.length === 0 ? 0 : 1)
