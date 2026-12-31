"""Compare slice and array iterator collection controls with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::iter_cloned_collect"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/slice_vec.rs")
SOURCE = SOURCE_PATH.read_text()
ALLOW = """#![allow(clippy::iter_cloned_collect)]
fn main() {
    let values = [1i32];
    let _: Vec<i32> = values.iter().cloned().collect();
}
"""
EXPECT = """#![warn(clippy::iter_cloned_collect)]
#[expect(clippy::iter_cloned_collect)]
fn expected() {
    let values = [1i32];
    let _: Vec<i32> = values.iter().cloned().collect();
}
fn main() {}
"""


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "lint" not in line.partition("//")[2].split():
            continue
        start = len(line.partition("//")[0].rstrip()) + 1 if ".iter()" not in line else line.index(".iter()") + 1
        findings[Finding(LINT, "main.rs", number, start, level)] += 1
    return findings


def main():
    require("typed positive markers", 6, SOURCE.count("// lint"))
    require("typed quiet markers", 6, SOURCE.count("// quiet"))
    repaired = SOURCE.replace(
        "let _: Vec<i32> = values.iter().cloned().collect(); // lint",
        "let _: Vec<i32> = values.to_vec(); // quiet", 1)
    if repaired == SOURCE:
        raise ValueError("repair did not replace the first collected iterator")
    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} positive starts", 6, sum(wanted.values()))
        require(f"{level} repaired starts", 5, sum(repaired_wanted.values()))
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} locations", wanted, locations(pinned))
            repaired_pinned = driver(driver_folder, after, NAMES)
            require(f"pinned repaired {level} locations", repaired_wanted,
                    locations(repaired_pinned))
            require("explicit allow", Counter(), driver(driver_folder, ALLOW, NAMES))
            require("fulfilled expectation", Counter(), driver(driver_folder, EXPECT, NAMES))
            for clippy in (False, True):
                check(root, ALLOW, NAMES, Counter(), clippy=clippy)
                check(root, EXPECT, NAMES, Counter(), clippy=clippy)
                original = check(root, before, NAMES, pinned, clippy=clippy)
                changed = check(root, after, NAMES, repaired_pinned, clippy=clippy)
                edits(root, (before, original), (after, changed), (before, original),
                      clippy=clippy)
    print("slice and Vec iterator collection controls matched Rust 1.100 Clippy.")


if __name__ == "__main__":
    main()
