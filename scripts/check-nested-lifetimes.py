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
    (4, 15): 1,
    (8, 25): 1,
    (12, 22): 1,
    (16, 20): 1,
    (23, 24): 1,
    (30, 22): 1,
    (34, 27): 1,
    (41, 28): 1,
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
