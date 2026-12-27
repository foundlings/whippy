"""Compare macro-template casts at the definitions Clippy underlines."""
from collections import Counter
from pathlib import Path

from live import reference, reference_levels, scan

source = Path("corpus/typed/template_casts.rs")
lint = "clippy::cast_possible_truncation"
expected = Counter((site.line, site.column, level)
                   for site, level in reference_levels(source, invocation_sites=False)
                   if site.lint == lint)
warnings = [(5, 13), (5, 13), (8, 13), (20, 13), (23, 23), (45, 24),
            (71, 17), (72, 17), (71, 17), (72, 17)]
controls = Counter((line, column, "warning") for line, column in warnings)
controls[(20, 13, "error")] = 1
if expected != controls:
    raise ValueError(f"unexpected driver controls {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
print("template casts", actual.total(), "matched including levels and multiplicity")

levels = Path("corpus/typed/float_cast_levels.rs")
expected = Counter(site for site in reference(levels, invocation_sites=False) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (2, 13), (2, 13), (12, 13), (18, 13)]):
    raise ValueError(f"unexpected level controls {expected}")
actual = Counter(site for site in scan(levels)[2] if site.lint == lint)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
print("truncation levels matched", expected.total(), "including template multiplicity")
