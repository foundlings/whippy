"""Compare one explicit shared unsigned divisor reference with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::manual_div_ceil"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/manual_div_ceil_shared_ref.rs")
SOURCE = SOURCE_PATH.read_text()
ALLOW = """#![allow(clippy::manual_div_ceil)]
pub fn shared(value: u64, divisor: &u64) -> u64 { (value + divisor - 1) / divisor }
fn main() {}
"""
EXPECT = """#![warn(clippy::manual_div_ceil)]
#[expect(clippy::manual_div_ceil)]
pub fn shared(value: u64, divisor: &u64) -> u64 { (value + divisor - 1) / divisor }
fn main() {}
"""


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "lint" not in line.partition("//")[2].split():
            continue
        findings[Finding(LINT, "main.rs", number, line.index("(") + 1, level)] += 1
    return findings


def main():
    require("typed positive markers", 1, SOURCE.count("// lint"))
    require("typed quiet markers", 3, SOURCE.count("// quiet"))
    repaired = SOURCE.replace(
        "    (value + divisor - 1) / divisor // lint",
        "    value.div_ceil(*divisor) // quiet: equivalent standard operation",
        1,
    )
    if repaired == SOURCE:
        raise ValueError("repair did not replace the shared-reference divisor")
    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} positive starts", 1, sum(wanted.values()))
        require(f"{level} repaired starts", 0, sum(repaired_wanted.values()))
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} locations", wanted, locations(pinned))
            repaired_pinned = driver(driver_folder, after, NAMES)
            require(
                f"pinned repaired {level} locations",
                repaired_wanted,
                locations(repaired_pinned),
            )
            require("explicit allow", Counter(), driver(driver_folder, ALLOW, NAMES))
            require("fulfilled expectation", Counter(), driver(driver_folder, EXPECT, NAMES))
            for clippy in (False, True):
                check(root, ALLOW, NAMES, Counter(), clippy=clippy)
                check(root, EXPECT, NAMES, Counter(), clippy=clippy)
                original = check(root, before, NAMES, pinned, clippy=clippy)
                changed = check(root, after, NAMES, repaired_pinned, clippy=clippy)
                edits(
                    root,
                    (before, original),
                    (after, changed),
                    (before, original),
                    clippy=clippy,
                )


if __name__ == "__main__":
    main()
