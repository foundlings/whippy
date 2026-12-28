"""Compare proven numeric fallback with Clippy on direct, isolated controls."""
from collections import Counter
from pathlib import Path

from live import reference, reference_levels, scan

source = Path("corpus/typed/numeric_fallback.rs")
lint = "clippy::default_numeric_fallback"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (9, 20), (10, 18), (11, 22), (12, 18), (12, 21), (13, 19), (13, 22), (13, 25),
        (14, 32), (14, 35), (14, 51), (14, 55), (15, 13), (16, 13)]):
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("numeric fallback", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

# The reference lint itself has known positives on syntactically or
# semantically constrained types. Keep those distinct from fallback evidence.
constrained = Path("corpus/typed/numeric_constraints.rs")
driver_constraints = Counter((site.line, site.column) for site in reference(constrained)
                             if site.lint == lint)
if driver_constraints != Counter([(11, 20), (12, 20), (13, 27), (14, 17), (16, 17)]):
    raise ValueError(f"unexpected constrained Clippy controls: {driver_constraints}")
_, report, sites = scan(constrained)
unknown = {"kind": "unanswered", "path": constrained.name, "reason": "unknown_numeric_origin"}
if unknown not in report["configuration_gaps"]:
    raise ValueError({"missing inference gap": report["configuration_gaps"]})
if found := Counter(site for site in sites if site.lint == lint):
    raise ValueError({"constrained literals reported": found})
print("constrained numeric literals", 0, "findings",
      driver_constraints.total(), "known Clippy heuristic findings")

matches = Path("corpus/typed/numeric_match.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(matches) if site.lint == lint)
# A suffixed pattern fixes the scrutinee type even when Clippy warns.
if driver.pop((13, 31, "warning"), 0) != 1:
    raise ValueError("expected one constrained scrutinee warning from Clippy")
if driver != Counter((line, column, "warning") for line, column in
                     [(3, 24), (4, 9), (4, 14), (5, 9), (5, 14), (6, 14)]):
    raise ValueError(driver)
_, report, _ = scan(matches, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("numeric match locations and severity", observed.total(), "matched")

closures = Path("corpus/typed/numeric_closures.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(closures) if site.lint == lint)
# An explicit output, a later typed call or a typed early return fixes the result.
for location in [(5, 30, "warning"), (7, 20, "warning"), (9, 72, "warning"), (9, 84, "warning")]:
    if driver.pop(location, 0) != 1:
        raise ValueError(f"unexpected constrained closure result at {location}")
if driver != Counter([(3, 30, "warning"), (4, 21, "warning")]):
    raise ValueError(driver)
_, report, _ = scan(closures, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("numeric closure outputs", observed.total(), "matched, four constrained warnings excluded")

methods = Path("corpus/typed/numeric_methods.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(methods) if site.lint == lint)
# Receiver substitutions, explicit generics, trait bounds and coupled outputs
# are outside the independent argument proof.
for line, column in [(16, 15), (17, 22), (18, 18), (20, 28)]:
    if driver.pop((line, column, "warning"), 0) != 1:
        raise ValueError(f"unexpected method reference at {line}:{column}")
if driver != Counter([(13, 15, "warning"), (14, 15, "warning")]):
    raise ValueError(driver)
_, report, _ = scan(methods, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("independent numeric method arguments", observed.total(), "matched")

constructors = Path("corpus/typed/numeric_constructors.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(constructors) if site.lint == lint)
# Aliases, substitutions, bounds and external uses can constrain these fields.
for line, column in [(17, 20), (18, 21), (19, 27), (20, 26), (21, 11), (23, 32), (25, 19)]:
    if driver.pop((line, column, "warning"), 0) != 1:
        raise ValueError(f"unexpected constructor reference at {line}:{column}")
if driver != Counter((line, column, "warning")
                     for line, column in [(12, 20), (13, 19), (14, 42), (15, 19)]):
    raise ValueError(driver)
_, report, _ = scan(constructors, deny_warnings=False)
observed = Counter((row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("independent numeric constructor fields", observed.total(), "matched")

vectors = Path("corpus/typed/numeric_vectors.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(vectors)
                 if s.lint == lint)
independent = Counter([(4, 23, "warning"), (4, 26, "warning"), (4, 29, "warning"),
                       (8, 28, "error"), (8, 43, "error")])
# An explicit sibling suffix, later type constraint or different macro
# prevents us from proving independent standard vector fallback.
excluded = Counter((line, column, "warning") for line, column in
                   [(14, 23), (17, 23), (17, 26), (26, 23), (26, 26)])
if driver != independent + excluded:
    raise ValueError(driver)
_, report, _ = scan(vectors, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != independent:
    raise ValueError({"missed": independent - observed, "extra": observed - independent})
print("numeric vector elements", observed.total(), "matched,", excluded.total(), "excluded")
