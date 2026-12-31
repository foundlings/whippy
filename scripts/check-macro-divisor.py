"""Compare a same-file literal divisor macro with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

source = Path("corpus/typed/manual_div_ceil_macro_divisor.rs")
lint = "clippy::manual_div_ceil"
expected = Counter({Finding(lint, "main.rs", 17, 19, "warning"): 1})
text = source.read_text()
with TemporaryDirectory(dir="scratch", prefix="macro-divisor.") as temporary:
    folder = Path(temporary).resolve()
    driver_dir = folder / "driver"
    driver_dir.mkdir()
    root = package(folder / "project")
    original = driver(driver_dir, text, {lint})
    require("pinned macro-divisor control", expected, locations(original))
    for clippy in (False, True):
        report = check(root, text, {lint}, original, clippy=clippy)
        if report["diagnostics"]:
            raise ValueError(("unexpected other diagnostics", report["diagnostics"]))
        check(root, text.replace("#![warn", "#![allow", 1), {lint}, Counter(), clippy=clippy)
        check(root, text.replace("#![warn", "#![deny", 1), {lint},
              Counter({Finding(lint, "main.rs", 17, 19, "error"): 1}), clippy=clippy)
        check(root, text.replace("#![warn", "#![expect", 1), {lint}, Counter(), clippy=clippy)
        edits(root, text, text.replace("bucket_width!()", "9", 1), clippy=clippy)
print("Same-file literal divisor macro controls matched")
