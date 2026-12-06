import ast
import math
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from checks import added_methods, failer, visible_ids

ORIGINAL_TESTS = ("test_receipt_total", "test_zero_discount", "test_receipt_lines")


fail = failer("inventory-bug")


def existing_tests(project):
    tree = ast.parse((project / "test_inventory.py").read_text(encoding="utf-8"))
    return {
        node.name: ast.dump(node) for node in ast.walk(tree)
        if isinstance(node, ast.FunctionDef) and node.name in ORIGINAL_TESTS
    }


def main():
    project = Path(sys.argv[1]).resolve()
    sys.path.insert(0, str(project))
    required = {f"test_inventory.ReportTests.{name}" for name in ORIGINAL_TESTS}
    new_tests = visible_ids(project, required, fail) - required
    if not new_tests:
        fail("no regression test was added")
    new_methods = added_methods(project.glob("test*.py"), new_tests)
    if not any(
        isinstance(call.func, ast.Name) and call.func.id == "total_with_tax"
        for method in new_methods
        for call in ast.walk(method)
        if isinstance(call, ast.Call)
    ):
        fail("a new regression test must call total_with_tax")
    original = Path(__file__).resolve().parent / "project"
    if existing_tests(project) != existing_tests(original):
        fail("the existing tests were changed")
    with tempfile.TemporaryDirectory() as scratch:
        old_code = Path(scratch) / "old"
        shutil.copytree(project, old_code, ignore=shutil.ignore_patterns("__pycache__"))
        shutil.copy(original / "pricing.py", old_code / "pricing.py")
        caught = subprocess.run(
            [sys.executable, "-m", "unittest", *sorted(new_tests)], cwd=old_code,
            text=True, capture_output=True,
        )
    if not caught.returncode:
        fail("the regression tests pass on the original bugs, so they prove nothing")
    from models import Product, StockItem
    from pricing import discounted_subtotal, total_with_tax
    from report import receipt

    items = [StockItem(Product("M", "Mug", 2.50), 4)]
    if not math.isclose(discounted_subtotal(items, 10), 9.0):
        fail("discount subtotal does not include every item quantity")
    if total_with_tax(items, discount=10, tax_rate=20) != 10.80:
        fail("total_with_tax must apply the discount once and round at the end")
    rounding_items = [StockItem(Product("P", "Pen", 0.05), 3)]
    if total_with_tax(rounding_items, discount=10, tax_rate=20) != 0.16:
        fail("total_with_tax must not round the discounted subtotal before tax")
    if total_with_tax(items, discount=100, tax_rate=20) != 0:
        fail("a 100 percent discount must produce zero")
    if "TOTAL 10.80" not in receipt(items, discount=10, tax_rate=20):
        fail("receipt total is incorrect for multiple quantities and tax")
    print("verified: inventory-bug")


if __name__ == "__main__":
    main()
