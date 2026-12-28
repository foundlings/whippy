"""Compare primitive Boolean checks with independent driver controls."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SITES = {
    "bool_comparison": (5, 6, 34),
    "double_comparisons": (8, 9),
    "needless_bitwise_bool": (11, 14),
    "overly_complex_bool_expr": (15, 16),
    "nonminimal_bool": (18, 19, 20),
}
NAMES = tuple(f"clippy::{name}" for name in SITES)
CHANGED = {5, 8, 11, 15, 18}


def verify(directory):
    root = package(directory)
    original = Path("corpus/bools/main.rs").read_text()
    changed = (original.replace("a == false", "a != b", 1)
               .replace("x == y || x < y", "x == y || x >= y", 1)
               .replace("a & !b", "a & b", 1)
               .replace("a || a && b", "a || b", 1)
               .replace("a && true", "a || b", 1))
    before = driver(directory, original, NAMES)
    after = driver(directory, changed, NAMES)
    expected = Counter(Finding(f"clippy::{name}", "main.rs", line, 13,
                               "error" if line == 34 else "warning")
                       for name, lines in SITES.items() for line in lines)
    require("original pinned diagnostics", expected, locations(before))
    require("edited pinned diagnostics",
            Counter({site: count for site, count in expected.items() if site.line not in CHANGED}),
            locations(after))
    defaults = original.replace(", clippy::all", "", 1).replace(
        original.splitlines(keepends=True)[1], "\n", 1)
    default_findings = driver(directory, defaults, NAMES)
    require("default warning and allow levels",
            Counter({site: count for site, count in expected.items() if site.lint in NAMES[:2]}),
            locations(default_findings))
    check(root, defaults, NAMES, default_findings, messages=True)
    cold = check(root, original, NAMES, before, messages=True)
    edited = check(root, changed, NAMES, after)
    check(root, original, NAMES, before, clippy=True)
    # The driver can flag a custom BitAnd that returns bool. Whippy excludes it.
    custom = original.replace("Switch(flag) & flag", "a & !flag")
    overloaded = Finding("clippy::needless_bitwise_bool", "main.rs", 62, 13, "warning")
    require("known overloaded bitwise divergence",
            expected + Counter({overloaded: 1}),
            locations(driver(directory, custom, NAMES)))
    check(root, custom, NAMES, before)
    grouped = (original.replace("a == false", "(a == false)", 1)
               .replace("x == y || x < y", "(x == y || x < y)", 1)
               .replace("a & !b", "(a & !b)", 1)
               .replace("a || a && b", "(a || a && b)", 1)
               .replace("a && true", "(a && true)", 1))
    grouped_findings = driver(directory, grouped, NAMES)
    require("parenthesized primary locations",
            Counter({Finding(site.lint, site.path, site.line, 14 if site.line == 5 else 13,
                             site.level): count for site, count in expected.items()}),
            locations(grouped_findings))
    check(root, grouped, NAMES, grouped_findings)
    edits(root, (original, cold), (changed, edited))
    print(f"{before.total()} original and {after.total()} edited diagnostics matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
