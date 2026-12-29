"""Compare written scalar literal eq_op diagnostics with the pinned driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/scalar_equal_operands.rs")
lint = "clippy::eq_op"
expected = Counter((line, 13, "error")
                   for line, text in enumerate(source.read_text().splitlines(), 1)
                   if text.endswith("// positive"))
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source, test=True) if site.lint == lint)
if expected.total() != 6 or driver != expected:
    raise ValueError(("pinned scalar equal operand controls changed", driver, expected))
_, report, _ = scan(source, test=True, deny_warnings=False)
actual = Counter((item["line"], item["column"], item["severity"])
                 for item in report["diagnostics"] if item["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("scalar equal operand controls matched", actual.total())
