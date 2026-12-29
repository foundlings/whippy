"""Compare same-type raw-pointer casts and exclusion controls with pinned Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/redundant_raw_pointer_casts.rs")
lint = "clippy::unnecessary_cast"
expected = Counter((site.line, site.column, level)
                   for site, level in reference_levels(source) if site.lint == lint)
pinned = Counter((line, column, "warning")
                 for line, column in [(8, 5), (12, 5), (22, 13), (23, 13),
                                      (24, 13), (25, 13), (26, 13)])
if expected != pinned:
    raise ValueError(("pinned driver sites changed", expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("raw-pointer cast controls matched", actual.total(), flush=True)
