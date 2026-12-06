"""What every task's hidden verify.py shares: its named failure, the visible suite the model must
keep green and whole, and the test methods the model added."""
import ast
import subprocess
import sys
import unittest


def failer(task):
    """A `fail` that ends the verifier with `task`'s name before the message."""
    def fail(message):
        raise SystemExit(f"{task}: {message}")
    return fail


def test_ids(suite):
    for test in suite:
        if isinstance(test, unittest.TestSuite):
            yield from test_ids(test)
        else:
            yield test.id()


def visible_ids(project, required, fail):
    """The ids of `project`'s unittest suite, after it passes and still holds every `required` id."""
    tests = subprocess.run(
        [sys.executable, "-m", "unittest"], cwd=project, text=True,
        capture_output=True,
    )
    if tests.returncode:
        fail("visible unittest suite fails\n" + tests.stdout + tests.stderr)
    ids = set(test_ids(unittest.defaultTestLoader.discover(str(project))))
    missing = required - ids
    if missing:
        fail(f"required visible tests missing: {sorted(missing)}")
    return ids


def added_methods(paths, ids):
    """The test functions in `paths` that the ids name by their last part."""
    names = {test_id.rsplit(".", 1)[1] for test_id in ids}
    return [
        node for path in paths
        for node in ast.walk(ast.parse(path.read_text(encoding="utf-8")))
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
        and node.name in names
    ]
