"""Distinguish borrowed debug arguments from ownership transfers."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/debug_borrows.rs")
lint = "clippy::needless_pass_by_value"
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != Counter([(8, 14, "warning"), (9, 13, "warning"), (11, 14, "error"),
                      (23, 16, "warning")]):
    raise ValueError(driver)
_, report, _ = scan(source, deny_warnings=False)
found = Counter((row["line"], row["column"], row["severity"])
                for row in report["diagnostics"] if row["code"] == lint)
if found != driver:
    raise ValueError({"missed": driver - found, "extra": found - driver})
print("borrowed debug arguments and severity", found.total(), "matched")
