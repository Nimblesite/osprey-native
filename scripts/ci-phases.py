# osprey: flavor=python
"""[CI-PHASES] The CI workflow keeps three phases, or CI fails.

1. Build & analyze: jobs that need nothing. No tests.
2. Tests: every other job but `coverage` and `ci`. Each needs only phase 1 jobs, including build and lint,
   and has a timeout of at most 15 minutes: a slow suite is split, never given more time.
3. Coverage: `coverage` needs every job that uploads a coverage-* report, and only test jobs.
Then `ci` needs every job. Prints each broken rule, then "<n> jobs, <m> failed".
Run: CI_WORKFLOW=.github/workflows/ci.yml osprey scripts/ci-phases.py --run
"""

TEST_BUDGET = 15
COVERAGE_BUDGET = 5


class Job:
    name: str
    needs: list[str]
    timeout: int
    coverage: bool


class Parse:
    jobs: list[Job]
    current: Job
    started: bool
    in_jobs: bool


EMPTY = Job(name="", needs=[], timeout=0, coverage=False)


def text(path):
    return unwrap_or(readFile(path), "")


def needs_of(value):
    bare = unwrap_or(replace(unwrap_or(replace(value, "[", ""), value), "]", ""), value)
    return filterList(mapList(unwrap_or(split(bare, ","), []), trim), lambda n: n != "")


def job_header(line):
    return startsWith(line, "  ") and not startsWith(line, "   ") and endsWith(trim(line), ":") and not startsWith(trim(line), "#")


def with_field(job, line):
    t = trim(line)
    if startsWith(t, "needs:"):
        return Job(name=job.name, needs=needs_of(drop(t, len("needs:"))), timeout=job.timeout, coverage=job.coverage)
    elif startsWith(t, "timeout-minutes:"):
        minutes = unwrap_or(parseInt(trim(drop(t, len("timeout-minutes:")))), 0)
        return Job(name=job.name, needs=job.needs, timeout=minutes, coverage=job.coverage)
    elif startsWith(t, "name: coverage-"):
        return Job(name=job.name, needs=job.needs, timeout=job.timeout, coverage=True)
    else:
        return job


def closed(state):
    return listConcat(state.jobs, [state.current]) if state.started else state.jobs


def step(state, line):
    if not state.in_jobs:
        return Parse(jobs=state.jobs, current=state.current, started=state.started, in_jobs=line == "jobs:")
    elif job_header(line):
        name = take(trim(line), len(trim(line)) - 1)
        return Parse(jobs=closed(state), current=Job(name=name, needs=[], timeout=0, coverage=False), started=True, in_jobs=True)
    else:
        return Parse(jobs=state.jobs, current=with_field(state.current, line), started=state.started, in_jobs=True)


def parsed(workflow):
    return closed(foldList(lines(text(workflow)), Parse(jobs=[], current=EMPTY, started=False, in_jobs=False), step))


def names(jobs):
    return mapList(jobs, lambda j: j.name)


def missing(wanted, have):
    return filterList(wanted, lambda n: not listContains(have, n))


def test_findings(job, phase_one):
    stray = missing(job.needs, phase_one)
    roots = missing(["build", "lint"], job.needs)
    a = [f"{job.name}: a test job needs only phase 1 jobs, not {join(stray, ', ')}"] if len(stray) > 0 else []
    b = [f"{job.name}: a test job needs build and lint, missing {join(roots, ', ')}"] if len(roots) > 0 else []
    c = [f"{job.name}: timeout-minutes {job.timeout} is over the {TEST_BUDGET}-minute test budget; split the job"] if job.timeout < 1 or job.timeout > TEST_BUDGET else []
    return listConcat(listConcat(a, b), c)


def coverage_findings(coverage, jobs, tests):
    writers = names(filterList(jobs, lambda j: j.coverage))
    unread = missing(writers, coverage.needs)
    early = missing(coverage.needs, tests)
    a = [f"coverage: does not need the coverage writers {join(unread, ', ')}"] if len(unread) > 0 else []
    b = [f"coverage: needs only test jobs, not {join(early, ', ')}"] if len(early) > 0 else []
    c = [f"coverage: timeout-minutes {coverage.timeout} is over {COVERAGE_BUDGET}"] if coverage.timeout < 1 or coverage.timeout > COVERAGE_BUDGET else []
    return listConcat(listConcat(a, b), c)


def find(jobs, name):
    return foldList(jobs, EMPTY, lambda found, j: j if j.name == name else found)


def findings(jobs):
    phase_one = names(filterList(jobs, lambda j: len(j.needs) == 0))
    tests = filterList(jobs, lambda j: len(j.needs) > 0 and j.name != "coverage" and j.name != "ci")
    ci = find(jobs, "ci")
    coverage = find(jobs, "coverage")
    unrequired = missing(filterList(names(jobs), lambda n: n != "ci"), ci.needs)
    shape = [] if listContains(phase_one, "build") and listContains(phase_one, "lint") else ["phase 1 must have the jobs build and lint"]
    gate = [] if coverage.name == "coverage" else ["phase 3: there is no coverage job"]
    final = [f"ci: does not require {join(unrequired, ', ')}"] if ci.name == "ci" and len(unrequired) > 0 else ([] if ci.name == "ci" else ["there is no ci job"])
    each = foldList(tests, [], lambda acc, j: listConcat(acc, test_findings(j, phase_one)))
    covered = coverage_findings(coverage, jobs, names(tests)) if coverage.name == "coverage" else []
    return listConcat(listConcat(listConcat(listConcat(shape, gate), final), each), covered)


def main_report():
    workflow = unwrap_or(env("CI_WORKFLOW"), ".github/workflows/ci.yml")
    jobs = parsed(workflow)
    found = findings(jobs) if len(jobs) > 0 else [f"{workflow}: no jobs read"]
    return join(mapList(found, lambda f: f + "\n"), "") + f"{len(jobs)} jobs, {len(found)} failed"


def checked():
    match attempt(main_report):
        case Success(value=report):
            return report
        case Error(message=_):
            return "an arithmetic fault stopped the check, 1 failed"


print(checked())
