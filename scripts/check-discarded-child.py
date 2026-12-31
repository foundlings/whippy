"""Compare discarded standard Child calls with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::zombie_processes"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/zombie_discarded_child.rs")
SOURCE = SOURCE_PATH.read_text()
ALLOW = """#![allow(clippy::zombie_processes)]
use std::process::{Child, Command};
fn child() -> Child { Command::new("true").spawn().expect("spawn child") }
fn main() { child(); }
"""
EXPECT = """#![warn(clippy::zombie_processes)]
use std::process::{Child, Command};
fn child() -> Child { Command::new("true").spawn().expect("spawn child") }
#[expect(clippy::zombie_processes)]
fn expected() { child(); }
fn main() {}
"""


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "lint" not in line.partition("//")[2].split():
            continue
        findings[Finding(LINT, "main.rs", number, line.index("child(") + 1, level)] += 1
    return findings


def main():
    require("typed positive markers", 3, SOURCE.count("// lint"))
    require("typed quiet markers", 5, SOURCE.count("// quiet"))
    repaired = SOURCE.replace(
        "    child(); // lint",
        "    child().wait(); // quiet: the returned Child is waited on",
        1,
    )
    if repaired == SOURCE:
        raise ValueError("repair did not consume the discarded Child")
    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} positive starts", 3, sum(wanted.values()))
        require(f"{level} repaired starts", 2, sum(repaired_wanted.values()))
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
