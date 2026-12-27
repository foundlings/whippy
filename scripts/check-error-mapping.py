"""Compare discarded error closures in ordinary and printed calls."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

lint = "clippy::map_err_ignore"
source = Path("corpus/typed/error_mapping.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != Counter([(7, 23, "warning"), (13, 32, "error")]):
    raise ValueError(driver)


def observed(path):
    _, report, _ = scan(path, deny_warnings=False)
    return Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)


actual = observed(source)
if actual != driver:
    raise ValueError({"missed": driver - actual, "extra": actual - driver})
print("error mapping", actual.total(), "matched")
