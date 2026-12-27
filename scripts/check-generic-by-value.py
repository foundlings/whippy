"""Check borrowed generic values and reference blanket implementations."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/generic_by_value.rs")
lint = "clippy::needless_pass_by_value"
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != Counter([(7, 20, "warning"), (9, 29, "error"), (15, 28, "warning"),
                      (19, 41, "warning"), (20, 44, "warning"),
                      (23, 41, "warning"), (25, 18, "error"),
                      (36, 40, "warning"), (37, 46, "warning")]):
    raise ValueError(f"unexpected generic parameter controls {driver}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != driver:
    raise ValueError({"missed": driver - actual, "extra": actual - driver})
print("generic by-value parameters", actual.total(), "matched including levels")
