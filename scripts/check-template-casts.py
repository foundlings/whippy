"""Compare macro-template float casts at the definitions Clippy underlines."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/template_casts.rs")
lint = "clippy::cast_possible_truncation"
driver = Counter(site for site in reference(source, invocation_sites=False) if site.lint == lint)
if Counter((site.line, site.column) for site in driver.elements()) != Counter([
        (5, 13), (5, 13), (8, 13), (20, 13), (23, 23), (45, 24)]):
    raise ValueError(f"unexpected driver controls {driver}")
# The integer-source cast is deliberately outside the float rule.
expected = Counter({site: count for site, count in driver.items() if site.line != 20})
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("template casts", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

levels = Path("corpus/typed/float_cast_levels.rs")
expected = Counter(site for site in reference(levels, invocation_sites=False) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (2, 13), (2, 13), (12, 13), (18, 13)]):
    raise ValueError(f"unexpected level controls {expected}")
actual = Counter(site for site in scan(levels)[2] if site.lint == lint)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
print("truncation levels matched", expected.total(), "including template multiplicity")
