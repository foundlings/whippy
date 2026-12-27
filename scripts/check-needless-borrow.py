"""Compare exact primary locations for direct call argument borrows."""
from collections import Counter
from pathlib import Path

from live import reference, reference_levels, scan

source = Path("corpus/typed/needless_borrow.rs")
lint = "clippy::needless_borrow"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (19, 12), (20, 12), (21, 12), (22, 17), (25, 13), (27, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("needless borrows", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

coercions = Path("corpus/typed/borrow_coercions.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(coercions) if site.lint == lint)
if driver != Counter([(7, 27, "warning"), (8, 28, "warning"),
                      (14, 17, "warning"), (23, 17, "error"),
                      (38, 24, "warning"), (42, 17, "warning"),
                      (54, 14, "error"), (57, 13, "error"), (62, 27, "error")]):
    raise ValueError(driver)
_, report, _ = scan(coercions, deny_warnings=False)
found = Counter((row["line"], row["column"], row["severity"])
                for row in report["diagnostics"] if row["code"] == lint)
if found != driver:
    raise ValueError({"missed": driver - found, "extra": found - driver})
print("reference coercions and severity", found.total(), "matched")

tuples = Path("corpus/typed/borrow_tuples.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(tuples) if site.lint == lint)
# The custom method also coerces its argument but lies outside Option coverage.
if driver.pop((35, 22, "warning"), 0) != 1:
    raise ValueError("missing custom method control")
if driver != Counter([(11, 25, "warning"), (12, 31, "warning"), (12, 35, "warning"),
                      (13, 37, "warning"), (24, 31, "error"), (25, 37, "error"),
                      (25, 41, "error"), (26, 42, "error")]):
    raise ValueError(driver)
_, report, _ = scan(tuples, deny_warnings=False)
found = Counter((row["line"], row["column"], row["severity"])
                for row in report["diagnostics"] if row["code"] == lint)
if found != driver:
    raise ValueError({"missed": driver - found, "extra": found - driver})
print("tuple field borrows and severity", found.total(), "matched")
