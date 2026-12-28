"""Compare supported direct integer truncation sites with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference, reference_levels, scan

source = Path("corpus/typed/integer_casts.rs")
lint = "clippy::cast_possible_truncation"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (8, 13), (9, 13), (10, 13), (11, 13), (12, 13), (14, 13), (15, 17),
        (16, 13), (16, 13), (24, 13), (25, 13), (26, 13), (27, 20), (39, 13),
        (40, 13), (44, 13)]):
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("integer truncation", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

reductions = Path("corpus/typed/cast_reductions.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(reductions) if site.lint == lint)
risk = Counter((line, 13, "warning") for line in (5, 7, 9, 11))
risk[(18, 13, "error")] = 1
# The remainder modulo 256 is at most 255, even though Clippy warns.
if driver != risk + Counter([(10, 13, "warning")]):
    raise ValueError(driver)


def check_reductions(path, expected):
    _, report, _ = scan(path, deny_warnings=False)
    actual = Counter((item["line"], item["column"], item["severity"])
                     for item in report["diagnostics"] if item["code"] == lint)
    if actual != expected:
        raise ValueError({"missed": expected - actual, "extra": actual - expected})
    print(path.name, actual.total(), "truncation risks")


check_reductions(reductions, risk)
limits = Path("corpus/typed/cast_limits.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(limits) if site.lint == lint)
risks = Counter((line, 13, "warning") for line in (4, 5, 7, 8))
risks.update((line, 13, "error") for line in (13, 14, 16))
# The inclusive interval [-128, 127] fits exactly into i8.
if driver != risks + Counter([(6, 13, "warning")]):
    raise ValueError(driver)
check_reductions(limits, risks)
check_reductions(Path("corpus/typed/cast_reduction_limits.rs"),
                 Counter([(13, 13, "warning"), (27, 13, "warning")]))

literals = Path("corpus/typed/cast_literal_reductions.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(literals) if site.lint == lint)
risks = Counter((line, 13, "warning") for line in (6, 7, 8, 10, 12, 14))
risks[(19, 13, "error")] = 1
# These literal expressions evaluate to 0, 255, 255, 0 and 255 respectively.
safe = Counter((line, 13, "warning") for line in (4, 5, 13, 15))
safe[(20, 13, "error")] = 1
if driver != risks + safe:
    raise ValueError(driver)
check_reductions(literals, risks)
