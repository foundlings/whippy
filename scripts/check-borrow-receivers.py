"""Compare written receiver borrow sites, multiplicity and effective severity."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/borrow_receivers.rs")
lint = "clippy::needless_borrow"
driver = Counter(
    (site, level) for site, level in reference_levels(source, invocation_sites=False)
    if site.lint == lint
)
pinned = Counter(
    [(line, 13, "warning") for line in (9, 10, 11, 55)]
    + [(20, 9, "warning"), (26, 9, "warning"), (49, 5, "error"), (51, 5, "error")]
)
# The fixture also elicits the lint through custom Deref and a generated expression.
excluded = Counter([(68, 13, "warning"), (69, 13, "warning"), (82, 22, "warning")])
if Counter((site.line, site.column, level) for site, level in driver.elements()) != pinned + excluded:
    raise ValueError(f"unexpected Clippy controls {driver}")
expected = Counter({
    (site, level): count for (site, level), count in driver.items()
    if (site.line, site.column, level) not in excluded
})
_, report, _ = scan(source, deny_warnings=False)
actual = Counter(
    (Site(item["code"], item["path"], item["line"], item["column"]), item["severity"])
    for item in report["diagnostics"] if item["code"] == lint
)
print("borrow receivers", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
