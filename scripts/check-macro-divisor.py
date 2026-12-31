"""Compare a same-file literal divisor macro with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

source = Path("corpus/typed/manual_div_ceil_macro_divisor.rs")
lint = "clippy::manual_div_ceil"
expected = Counter({Finding(lint, "main.rs", 8, 19, "warning"): 1})
text = source.read_text()
directory = Path(".scratch/macro-divisor")
directory.mkdir(parents=True, exist_ok=True)
root = package(directory)
original = driver(root, text, {lint})
require("pinned macro-divisor control", expected, locations(original))
for clippy in (False, True):
    report = check(root, text, {lint}, original, clippy=clippy)
    if report["diagnostics"]:
        raise ValueError(("unexpected other diagnostics", report["diagnostics"]))
    check(root, text.replace("#![warn", "#![allow", 1), {lint}, Counter(), clippy=clippy)
    check(root, text.replace("#![warn", "#![deny", 1), {lint},
          Counter({Finding(lint, "main.rs", 8, 19, "error"): 1}), clippy=clippy)
    check(root, text.replace("#![warn", "#![expect", 1), {lint}, Counter(), clippy=clippy)
    edits(root, text, text.replace("bucket_width!()", "9", 1), clippy=clippy)
print("Same-file literal divisor macro controls matched")
