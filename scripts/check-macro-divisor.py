"""Compare a written literal divisor macro with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::manual_div_ceil"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = Path("corpus/typed/manual_div_ceil_macro_divisor.rs").read_text()
EXPRESSION = "(amount + 8) / bucket_width!()"


def main():
    repaired = SOURCE.replace(EXPRESSION, "amount.div_ceil(bucket_width!())", 1)
    assert repaired != SOURCE
    with TemporaryDirectory(dir="scratch", prefix="macro-divisor.") as temporary:
        folder = Path(temporary).resolve()
        driver_dir = folder / "driver"
        driver_dir.mkdir()
        root = package(folder)
        for level, severity in (("warn", "warning"), ("deny", "error")):
            before = SOURCE.replace("#![warn", f"#![{level}", 1)
            after = repaired.replace("#![warn", f"#![{level}", 1)
            pinned = driver(driver_dir, before, NAMES)
            quiet = driver(driver_dir, after, NAMES)
            require("pinned macro divisor", Counter({Finding(LINT, "main.rs", 17, 19, severity): 1}),
                    locations(pinned))
            require("pinned repaired division", Counter(), locations(quiet))
            for clippy in (False, True):
                original = check(root, before, NAMES, pinned, clippy=clippy)
                changed = check(root, after, NAMES, quiet, clippy=clippy)
                edits(root, (before, original), (after, changed), clippy=clippy)
        for level in ("allow", "expect"):
            text = SOURCE.replace("#![warn", f"#![{level}", 1)
            require(f"pinned {level}", Counter(), driver(driver_dir, text, NAMES))
            for clippy in (False, True):
                check(root, text, NAMES, Counter(), clippy=clippy)
    print("Same-file literal divisor macro controls matched")


if __name__ == "__main__":
    main()
