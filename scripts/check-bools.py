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
    cold = check(root, original, NAMES, before)
    edited = check(root, changed, NAMES, after)
    check(root, original, NAMES, before, clippy=True)
    # The driver can flag a custom BitAnd that returns bool. Whippy excludes it.
    custom = original.replace("Switch(flag) & flag", "Switch(flag) & !flag")
    check(root, custom, NAMES, before)
    edits(root, (original, cold), (changed, edited))
    print(f"{before.total()} original and {after.total()} edited diagnostics matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
