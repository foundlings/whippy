"""Compare mapping identity sites, multiplicity and effective severity."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/map_identity.rs")
lint = "clippy::useless_conversion"
expected = Counter(
    (site, level) for site, level in reference_levels(source, invocation_sites=False)
    if site.lint == lint
)
pinned = Counter(
    [(line, 35, "warning") for line in range(6, 10)]
    + [(16, 40, "error"), (17, 40, "error"), (23, 42, "warning"), (24, 26, "warning"), (80, 36, "warning")]
    + [(84, 27, "warning"), (85, 27, "warning")]
)
if Counter((site.line, site.column, level) for site, level in expected.elements()) != pinned:
    raise ValueError(f"unexpected Clippy controls {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter(
    (Site(item["code"], item["path"], item["line"], item["column"]), item["severity"])
    for item in report["diagnostics"] if item["code"] == lint
)
print("mapping identity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
