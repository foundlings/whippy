"""Compare written receiver borrow sites, multiplicity and effective severity."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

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
    + [(20, 9, "warning"), (26, 9, "warning"), (49, 5, "error"), (51, 5, "error"), (107, 5, "warning")]
)
# The fixture also elicits the lint through custom Deref and a shared borrow of a union.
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
excluded_locations = {(line, column) for line, column, _ in excluded}
excluded_emissions = sum(count for (site, _), count in actual.items()
                         if (site.line, site.column) in excluded_locations)
print("excluded Clippy reports:", excluded.total(),
      "(2 custom deref, 1 shared union borrow); Whippy reports:", excluded_emissions)
if excluded_emissions:
    raise ValueError("Whippy reported an excluded receiver")
print("borrow receivers", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

union = Path("corpus/typed/borrow_union.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(union) if site.lint == lint)
if driver != Counter([(23, 22, "warning"), (24, 22, "warning"),
                      (26, 22, "error"), (27, 22, "warning")]):
    raise ValueError(driver)
# Type-check only the isolated control, preserving block copies and outer borrows.
lines = union.read_text().splitlines(keepends=True)
for line, column, _ in driver:
    text = lines[line - 1]
    start = column  # The primary span starts on the opening parenthesis.
    if not text.startswith("&mut ", start):
        raise ValueError(text)
    lines[line - 1] = text[:start] + text[start + len("&mut "):]
with TemporaryDirectory(dir=union.parent) as folder:
    fixed = Path(folder) / union.name
    fixed.write_text("".join(lines))
    if any(site.lint == lint for site, _ in reference_levels(fixed)):
        raise ValueError("remaining borrow after removing the four inner references")
_, report, _ = scan(union, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("union field reborrows", observed.total(), "matched and removals checked")
