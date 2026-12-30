"""Compare eq_op primary locations, multiplicity and effective severity."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/equal_operands.rs")
lint = "clippy::eq_op"
driver = Counter((site, level) for site, level in reference_levels(source, test=True)
                 if site.lint == lint)
pinned = Counter([(line, 13, "error") for line in range(6, 21)] + [(31, 13, "warning"), (51, 13, "error")])
if Counter((site.line, site.column, level) for site, level in driver.elements()) != pinned:
    raise ValueError(f"unexpected Clippy controls {driver}")
_, report, _ = scan(source, test=True, deny_warnings=False)
actual = Counter(
    (Site(item["code"], item["path"], item["line"], item["column"]), item["severity"])
    for item in report["diagnostics"] if item["code"] == lint
)
print("equal operands", (driver & actual).total(), "matched",
      (driver - actual).total(), "missed", (actual - driver).total(), "extra")
if actual != driver:
    raise ValueError({"missed": driver - actual, "extra": actual - driver})
