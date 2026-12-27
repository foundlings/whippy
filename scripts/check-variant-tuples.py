"""Check known fields of generic tuples against the live variant-size lint."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/variant_tuples.rs")
lint = "clippy::large_enum_variant"
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != Counter([(3, 1, "warning"), (8, 1, "error"), (20, 1, "warning")]):
    raise ValueError(f"unexpected variant controls {driver}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != driver:
    raise ValueError({"missed": driver - actual, "extra": actual - driver})
print("tuple variant sizes", actual.total(), "matched including levels")
