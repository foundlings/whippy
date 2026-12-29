"""Compare Result unwraps under compound guards with pinned Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/compound_result_unwrap.rs")
lint = "clippy::unnecessary_unwrap"
expected = Counter((site.line, site.column, level)
                   for site, level in reference_levels(source) if site.lint == lint)
pinned = Counter((line, 9, "warning") for line in (6, 7, 16, 17, 23, 24))
if expected != pinned:
    raise ValueError(("pinned compound Result controls changed", expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
if actual != pinned:
    raise ValueError({"missing": pinned - actual, "extra": actual - pinned})
print("compound Result unwrap controls matched", actual.total(), flush=True)
