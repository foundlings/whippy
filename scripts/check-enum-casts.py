"""Compare exact enum cast primary locations and severity with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/enum_casts.rs")
certain = "clippy::cast_enum_truncation"
possible = "clippy::cast_possible_truncation"
lints = {certain, possible}

expected = Counter((site.lint, site.line, site.column, severity)
                   for site, severity in reference_levels(source) if site.lint in lints)

known = Counter([
    (possible, 12, 17, "warning"), (certain, 13, 17, "warning"),
    (possible, 27, 13, "warning"), (certain, 28, 13, "warning"),
    (possible, 41, 13, "warning"), (certain, 42, 13, "warning"),
    (possible, 55, 13, "error"), (certain, 62, 13, "error"),
])
if expected != known:
    raise ValueError(f"unexpected Clippy controls: {expected}")

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["code"], d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] in lints)
print("enum casts and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
