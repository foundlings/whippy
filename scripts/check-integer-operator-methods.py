"""Compare exact primary sites within the direct primitive operator method scope."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/integer_operator_methods.rs")
lint = "clippy::arithmetic_side_effects"
driver = Counter(site for site in reference(source) if site.lint == lint)
# Pin the driver sites for custom impls, an unrelated trait and a macro body too.
excluded = {56, 57, 58, 69, 78}
if Counter(site.line for site in driver.elements()) != Counter(
        [6, 7, 8, 16, 17, 18, 22, 23, 24, 25, 26, 83, *excluded]):
    raise ValueError(f"unexpected driver controls {driver}")
expected = Counter({site: count for site, count in driver.items() if site.line not in excluded})
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("integer operator methods", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
