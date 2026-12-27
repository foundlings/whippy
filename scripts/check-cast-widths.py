"""Compare exact primary sites for integer wrap and precision casts."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/cast_widths.rs")
wrap = "clippy::cast_possible_wrap"
precision = "clippy::cast_precision_loss"
lints = {wrap, precision}
driver = Counter(site for site in reference(source) if site.lint in lints)
pinned = Counter(
    [(wrap, line, 17) for line in (11, 12, 13, 14, 15, 26, 28, 29, 30, 33, 34, 35)]
    + [(wrap, 43, 12), (wrap, 55, 13), (wrap, 66, 22)]
    + [(precision, line, 17) for line in (16, 17, 36, 37, 38, 39)]
    + [(precision, 62, 13), (precision, 68, 24)]
)
excluded = Counter({(wrap, 80, 13): 1})
if Counter((site.lint, site.line, site.column) for site in driver.elements()) != pinned + excluded:
    raise ValueError(f"unexpected driver controls {driver}")
expected = Counter({site: count for site, count in driver.items()
                    if (site.lint, site.line, site.column) not in excluded})
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint in lints)
print("cast widths", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
