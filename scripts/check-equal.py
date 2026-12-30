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
excluded = Counter({(51, 13, "error"): 1})
if Counter((site.line, site.column, level) for site, level in driver.elements()) != pinned:
    raise ValueError(f"unexpected Clippy controls {driver}")
expected = Counter({(site, level): count for (site, level), count in driver.items()
                    if (site.line, site.column, level) not in excluded})
_, report, _ = scan(source, test=True, deny_warnings=False)
actual = Counter(
    (Site(item["code"], item["path"], item["line"], item["column"]), item["severity"])
    for item in report["diagnostics"] if item["code"] == lint
)
print("equal operands", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
