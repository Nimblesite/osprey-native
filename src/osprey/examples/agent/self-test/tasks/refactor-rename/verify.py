import ast
import inspect
from pathlib import Path
import re
import sys

from checks import failer, visible_ids

fail = failer("refactor-rename")


def uses_old_name(source):
    return any(
        (isinstance(node, ast.Name) and node.id == "compact")
        or (isinstance(node, ast.alias) and node.name == "compact")
        for node in ast.walk(ast.parse(source.read_text(encoding="utf-8")))
    )


def main():
    project = Path(sys.argv[1]).resolve()
    required = {
        "test_pipeline.PipelineTests.test_core",
        "test_pipeline.PipelineTests.test_module_routes",
        "test_pipeline.PipelineTests.test_dispatch",
    }
    visible_ids(project, required, fail)
    for source in (project / "pipeline").rglob("*.py"):
        if re.search(r"\bcompact\b", source.read_text(encoding="utf-8")):
            fail(f"old name remains in {source.relative_to(project)}")
    # A test may name the old route in a string, to prove it is gone; it may not use the old name.
    for source in project.glob("test*.py"):
        if uses_old_name(source):
            fail(f"old name still used in {source.relative_to(project)}")
    sys.path.insert(0, str(project))
    import pipeline
    from pipeline import cli, dispatch, titles
    from pipeline.core import normalize

    if hasattr(pipeline, "compact"):
        fail("the package still has the old name")
    if pipeline.normalize is not normalize:
        fail("package root does not export the renamed function")
    if str(inspect.signature(normalize)) != "(text, *, lowercase=True)":
        fail(f"wrong normalize signature: {inspect.signature(normalize)}")
    expected = "hello-wide-world"
    routes = [
        normalize("  Hello   Wide World "),
        titles.title_key("Hello Wide World"),
        cli.command_name("Hello Wide World"),
        dispatch.run("normalize", "Hello Wide World"),
    ]
    if routes != [expected] * 4:
        fail(f"not every call route preserves behavior: {routes}")
    if normalize(" Hello World ", lowercase=False) != "Hello-World":
        fail("lowercase=False must preserve case")
    if "compact" in dispatch.HANDLERS or "normalize" not in dispatch.HANDLERS:
        fail("dispatch table still uses the old route")
    print("verified: refactor-rename")


if __name__ == "__main__":
    main()
