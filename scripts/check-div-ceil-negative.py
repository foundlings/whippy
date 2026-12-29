"""Compare negative literal ceil-division patterns with the pinned driver."""
from collections import Counter
import os
from pathlib import Path
from unittest.mock import patch

from live import reference_levels, scan

lint = "clippy::manual_div_ceil"
controls = {
    Path("corpus/typed/manual_div_ceil_negative.rs"): Counter(
        (line, 9, "warning") for line in (7, 8, 9)
    ),
    Path("corpus/typed/manual_div_ceil_negative_stable.rs"): Counter(),
}
for source, expected in controls.items():
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        driver = Counter((site.line, site.column, level)
                         for site, level in reference_levels(source) if site.lint == lint)
    if driver != expected:
        raise ValueError(("unexpected pinned signed division controls", source, driver, expected))
    _, report, _ = scan(source, deny_warnings=False)
    actual = Counter((row["line"], row["column"], row["severity"])
                     for row in report["diagnostics"] if row["code"] == lint)
    if actual != expected:
        raise ValueError({"source": str(source), "missing": expected - actual, "extra": actual - expected})
print("Negative divisor controls matched")
