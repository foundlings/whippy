"""Compare nested lifetime elision findings and severity against Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/nested_lifetimes.rs")
lint = "clippy::needless_lifetimes"
expected = Counter(
    (site, level)
    for site, level in reference_levels(
        source, invocation_sites=False, deny_warnings=False
    )
    if site.lint == lint
)
expected_locations = Counter((site.line, site.column) for site, _level in expected.elements())
if expected_locations != Counter({
    (5, 15): 1,
    (9, 25): 1,
    (13, 22): 1,
    (17, 20): 1,
    (24, 24): 1,
    (31, 22): 1,
    (35, 27): 1,
    (49, 28): 1,
    (96, 16): 1, (99, 16): 1, (102, 14): 1,
    (106, 17): 1, (108, 17): 1, (111, 14): 1,
    (114, 13): 1, (116, 21): 1, (117, 13): 1,
}):
    raise ValueError({"unexpected Clippy nested lifetime controls": expected})

_folder, report, _sites = scan(source, deny_warnings=False)
actual = Counter(
    (
        Site(diagnostic["code"], diagnostic["path"],
             diagnostic["line"], diagnostic["column"]),
        diagnostic["severity"],
    )
    for diagnostic in report["diagnostics"]
    if diagnostic["code"] == lint
)
if expected != actual:
    raise ValueError({
        "missed": expected - actual,
        "extra": actual - expected,
        "outcome": report["outcome"],
    })
print("nested needless lifetimes", expected.total(), "matched exact primary locations and levels")

objects = Path("corpus/typed/object_lifetimes.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(objects)
                 if s.lint == lint)
if driver != Counter([(8, 10, "warning"), (9, 13, "warning"), (11, 10, "error")]):
    raise ValueError(driver)
_, report, _ = scan(objects, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if driver != observed:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("borrowed trait objects", observed.total(), "matched exact primary locations and levels")
