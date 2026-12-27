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

signs = Path("corpus/typed/template_sign.rs")
sign = "clippy::cast_sign_loss"
driver = Counter((site.lint, site.line, site.column, level)
                 for site, level in reference_levels(signs, invocation_sites=False)
                 if site.lint in {sign, lint})
expected_signs = Counter({(sign, line, 17, "warning"): 2 for line in (4, 5, 6)})
expected_signs[(sign, 13, 13, "error")] = 1
expected_signs[(lint, 13, 13, "warning")] = 1
if driver != expected_signs:
    raise ValueError(f"unexpected sign controls {driver}")
_, report, _ = scan(signs, deny_warnings=False)
observed = Counter((row["code"], row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] in {sign, lint})
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("template sign and truncation levels", observed.total(), "matched")

widening = Path("corpus/typed/template_lossless.rs")
lossless = "clippy::cast_lossless"
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(widening, invocation_sites=False)
                 if site.lint == lossless)
if driver != Counter({(3, 13, "warning"): 2, (7, 17, "error"): 1}):
    raise ValueError(f"unexpected lossless controls {driver}")
_, report, _ = scan(widening, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lossless)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("template widening levels", observed.total(), "matched")
