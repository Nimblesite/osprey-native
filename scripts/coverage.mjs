// The coverage gate [REPO-SPLIT]: merges every report the test jobs wrote, `osprey test
// --coverage-json` reports (*.json), Cobertura reports (*.xml, from .NET) and lcov tracefiles (*.lcov, from
// cargo llvm-cov, Swift and Node; a relative source path is the workspace's), and gates each project of each group
// in scripts/coverage-thresholds.json on its own source files: those under its path, without the suites under a `tests/` (Swift: `Tests/`) folder or what .NET generates under `obj/`. A line counts
// as covered when any suite, on any system or memory backend, ran it. Every path this repository's
// `paths` file owns is a project or holds one, or is exempt with its reason, so nothing it ships goes
// ungated; a project with no reported line fails. Thresholds only ratchet up [COVERAGE-RATCHET]: given
// --baseline <file> (main's thresholds), a lowered or removed threshold fails, unless the project's own
// code is gone from the repository with it. Reads reports only.
// usage: node scripts/coverage.mjs [--baseline <thresholds.json>] <workspace> <report...>
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const MINIMUM = 95
const here = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const baseline = args[0] === '--baseline' ? args.splice(0, 2)[1] : undefined
const [workspace, ...reports] = args
if (!workspace || reports.length === 0) {
  console.error('usage: node scripts/coverage.mjs [--baseline <thresholds.json>] <workspace> <report...>')
  process.exit(2)
}
const owned = readFileSync(join(here, 'paths'), 'utf8').split(/\r?\n/).filter(Boolean)
// Every project of every group, by name: { path, language, threshold }.
const flat = (file) => Object.fromEntries(Object.values(JSON.parse(readFileSync(file, 'utf8')).projects ?? {}).flatMap((group) => Object.entries(group)))
const thresholds = join(here, 'scripts', 'coverage-thresholds.json')
const projects = flat(thresholds)
const { exempt = {} } = JSON.parse(readFileSync(thresholds, 'utf8'))
const under = (file, path) => file === path || file.startsWith(`${path}/`)
const suite = (file) => file.split('/').some((part) => part === 'tests' || part === 'Tests' || part === 'obj')
const failures = []
for (const path of owned) {
  if (!(path in exempt) && !Object.values(projects).some((project) => under(project.path, path) || under(path, project.path))) failures.push(`${path} is owned by paths but no project gates it`)
}
for (const [name, { threshold }] of Object.entries(projects)) {
  if (!(threshold >= MINIMUM && threshold <= 100)) failures.push(`${name}: threshold ${threshold} is not between ${MINIMUM} and 100`)
}

if (baseline) {
  for (const [name, { path, threshold }] of Object.entries(flat(baseline))) {
    if (!(name in projects) && !existsSync(join(here, path))) console.log(`${name}: ${path} was deleted, and its threshold with it`)
    else if (!(name in projects)) failures.push(`${name}: its ${threshold}% threshold was removed; thresholds only ratchet up`)
    else if (projects[name].threshold < threshold) failures.push(`${name}: threshold ${projects[name].threshold}% is below main's ${threshold}%; thresholds only ratchet up`)
  }
}

const lines = new Map()
const prefixes = [...owned, ...Object.values(projects).map((project) => project.path)]
// A report written on another system (Windows' Cobertura, macOS Osprey coverage) names its files under
// that system's workspace: the owned or project path inside the name places it in this one.
const local = (absolute) => {
  const name = absolute.replaceAll('\\', '/')
  const root = prefixes.map((path) => name.indexOf(`/${path}/`)).filter((at) => at >= 0).sort((a, b) => a - b)[0]
  return root === undefined ? resolve(workspace, absolute) : resolve(workspace, name.slice(root + 1))
}
const add = (absolute, line, count) => {
  const file = relative(resolve(workspace), local(absolute)).split(sep).join('/')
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
  if (report.endsWith('.xml')) {
    for (const [, file, body] of text.matchAll(/<class\b[^>]*\bfilename="([^"]+)"[^>]*>([\s\S]*?)<\/class>/g)) {
      for (const [, line, count] of body.matchAll(/<line\b[^>]*\bnumber="(\d+)"[^>]*\bhits="(\d+)"/g)) add(file, line, Number(count))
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
