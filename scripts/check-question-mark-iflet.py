"""Compare Option if-let extraction warnings with the pinned driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/question_mark_iflet.rs")
lint = "clippy::question_mark"
fallback = "clippy::manual_let_else"
lines = source.read_text().splitlines()
expected = Counter((lint, line, text.index("if let") + 1, "warning")
                   for line, text in enumerate(lines, 1) if text.endswith("// positive"))
fallback_line, = (line for line, text in enumerate(lines, 1) if text.endswith("// fallback"))
expected.update([(fallback, fallback_line, 5, "warning")])
driver = Counter((site.lint, site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint
                 or (site.lint == fallback and site.line == fallback_line))
if expected.total() != 4 or expected != driver:
    raise ValueError(("unexpected pinned Option if-let controls", driver, expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["code"], d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint
                 or (d["code"] == fallback and d["line"] == fallback_line))
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("Option if-let and manual let-else fallback controls matched", actual.total())
