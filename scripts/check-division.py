"""Compare supported direct integer divisions with Clippy primary sites."""
from collections import Counter
from pathlib import Path

from live import reference, scan

lint = "clippy::integer_division"

controls = Path("corpus/typed/integer_division.rs")
control_expected = Counter(site for site in reference(controls) if site.lint == lint)
control_known = Counter((line, 13) for line in (6, 7, 8, 9, 10))
control_known[(11, 20)] = 1
if Counter((site.line, site.column) for site in control_expected.elements()) != control_known:
    raise ValueError(f"unexpected synthetic Clippy controls: {control_expected}")

pinned = Path("corpus/clippy/ui/integer_division.rs")
pinned_expected = Counter(site for site in reference(pinned) if site.lint == lint)
pinned_known = Counter((line, 13) for line in (9, 12, 15, 21))
if Counter((site.line, site.column) for site in pinned_expected.elements()) != pinned_known:
    raise ValueError(f"unexpected pinned Clippy controls: {pinned_expected}")

for source, expected in ((controls, control_expected), (pinned, pinned_expected)):
    _, _, sites = scan(source)
    actual = Counter(site for site in sites if site.lint == lint)
    print(source.name, (expected & actual).total(), "matched",
          (expected - actual).total(), "missed", (actual - expected).total(), "extra")
    if actual != expected:
        raise ValueError({"source": str(source), "missed": expected - actual,
                          "extra": actual - expected})

levels = Path("corpus/typed/division_levels.rs")
expected = Counter(site for site in reference(levels) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([(4, 13)]):
    raise ValueError(f"unexpected division levels: {expected}")
actual = Counter(site for site in scan(levels)[2] if site.lint == lint)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

grouped = Path("corpus/typed/division_grouped.rs")
expected = Counter(site for site in reference(grouped) if site.lint == lint)
known = Counter([(5, 13), (6, 13), (7, 13), (7, 13), (8, 13), (8, 17),
                 (9, 22), (9, 29), (10, 22), (10, 22)])
if Counter((site.line, site.column) for site in expected.elements()) != known:
    raise ValueError(f"unexpected grouped Clippy controls: {expected}")
actual = Counter(site for site in scan(grouped)[2] if site.lint == lint)
print(grouped.name, (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
