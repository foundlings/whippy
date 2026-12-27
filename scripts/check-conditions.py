"""Compare written nested conditions with the installed Clippy driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/conditions.rs")
lint = "clippy::collapsible_if"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, 5), "warning")
                for line in (3, 4, 5, 7, 8, 13, 15))
known[Site(lint, source.name, 22, 5), "error"] += 1
if expected != known:
    raise ValueError({"unexpected Clippy conditions": expected})

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((Site(lint, d["path"], d["line"], d["column"]), d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
print("nested conditions", actual.total(), "matched primary locations and levels")
