"""Compare arithmetic cast-sign findings and levels against Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/cast_sign_arithmetic.rs")
lint = "clippy::cast_sign_loss"
expected = Counter(
    (site, level)
    for site, level in reference_levels(
        source, invocation_sites=False, deny_warnings=False
    )
    if site.lint == lint
)
expected_lines = Counter({line: 1 for line in (16, 17, 18, 19, 20, 21, 22)})
expected_lines.update({29: 2})
observed_lines = Counter(site.line for site, _level in expected.elements())
if observed_lines != expected_lines:
    raise ValueError({"unexpected Clippy arithmetic controls": expected})

_folder, report, sites = scan(source, deny_warnings=False)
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
print("cast sign arithmetic", expected.total(), "matched exact primary locations and levels")
