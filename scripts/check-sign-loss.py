"""Compare exact primary locations for cast sign loss."""
from collections import Counter
from pathlib import Path

from live import reference, reference_levels, scan

source = Path("corpus/typed/cast_sign_loss.rs")
lint = "clippy::cast_sign_loss"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (9, 13), (10, 13), (12, 13), (13, 13), (14, 13),
        (17, 13), (19, 13), (21, 13), (22, 13), (24, 13), (36, 19)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("cast sign loss", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

extracted = Path("corpus/typed/extracted_sign.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(extracted)
                 if s.lint == lint)
standard = Counter([(4, 13, "warning"), (5, 13, "warning"),
                    (13, 13, "error"), (14, 13, "error")])
# The custom methods return positive constants. Clippy warns on those calls too.
if driver != standard + Counter([(26, 13, "warning"), (27, 13, "warning")]):
    raise ValueError(driver)
_, report, _ = scan(extracted, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != standard:
    raise ValueError({"missed": standard - observed, "extra": observed - standard})
print("extracted sign loss", observed.total(), "matched, custom methods excluded")

unchecked = Path("corpus/typed/unchecked_sign.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(unchecked)
                 if s.lint == lint)
payloads = Counter([(5, 17, "warning"), (9, 26, "warning"),
                    (11, 17, "warning"), (20, 17, "error")])
# Checked absolute values and roots cannot be negative on success.
# The two lookalike methods return positive constants.
excluded = Counter((line, 13, "warning") for line in (24, 25, 33, 34, 45))
if driver != payloads + excluded:
    raise ValueError(driver)
_, report, _ = scan(unchecked, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != payloads:
    raise ValueError({"missed": payloads - observed, "extra": observed - payloads})
print("unchecked sign loss", observed.total(), "matched", excluded.total(), "excluded")
