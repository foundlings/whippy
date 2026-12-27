"""Compare clone_on_copy primary locations, multiplicity and effective severity."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/qualified_clone.rs")
lint = "clippy::clone_on_copy"
expected = Counter((site, level) for site, level in reference_levels(source, invocation_sites=False)
                 if site.lint == lint)
pinned = Counter([(line, 13, "warning") for line in range(7, 20)] + [(24, 10, "error"), (74, 5, "warning")])
if Counter((site.line, site.column, level) for site, level in expected.elements()) != pinned:
    raise ValueError(f"unexpected Clippy controls {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter(
    (Site(item["code"], item["path"], item["line"], item["column"]), item["severity"])
    for item in report["diagnostics"] if item["code"] == lint
)
print("qualified clone", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
