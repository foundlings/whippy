"""Check the base span and require distinct, resolved fields even in unfinished code."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

lint = "clippy::needless_update"
source = Path("corpus/typed/record_updates.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != Counter([(9, 39, "warning"), (12, 33, "warning"), (14, 36, "error")]):
    raise ValueError(driver)


def observed(path):
    _, report, _ = scan(path, deny_warnings=False)
    return Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)


actual = observed(source)
if actual != driver:
    raise ValueError({"missed": driver - actual, "extra": actual - driver})
invalid = observed(Path("corpus/typed/record_updates_invalid.rs"))
if invalid != Counter([(8, 39, "warning")]):
    raise ValueError(invalid)
print("record updates", actual.total(), "matched, invalid fields quiet")
