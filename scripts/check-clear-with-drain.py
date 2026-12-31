"""Compare clear_with_drain controls with Rust 1.100 Clippy and Whippy."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::clear_with_drain"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/clear_with_drain.rs")
SOURCE = SOURCE_PATH.read_text()
DEFAULT = "#![allow(unused_must_use)]\nfn main() { let mut values = vec![1]; values.drain(..); }\n"
SUPPRESSED = """#![warn(clippy::clear_with_drain)]
fn main() {
    let mut values = vec![1];
    values.drain(..);
}
"""
EXPECTED = """#![warn(clippy::clear_with_drain)]
#[expect(clippy::clear_with_drain)]
fn expected() {
    let mut values = vec![1];
    values.drain(..);
}
fn main() {}
"""
UNRESOLVED = """#![warn(clippy::clear_with_drain)]
fn unresolved() { missing.drain(..); }
fn main() {}
"""


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "clear" not in line.partition("//")[2].split():
            continue
        start = line.index("drain") + 1
        findings[Finding(LINT, "main.rs", number, start, level)] += 1
    return findings


def require_unresolved(report):
    token = b"missing.drain(..)"
    start = UNRESOLVED.encode().index(token)
    ask = {"span": {"start": start, "end": start + len(token)},
           "want": "clear_with_drain"}
    answers = [fact["answer"] for fact in report["evidence"].get("main.rs", [])
               if fact["ask"] == ask]
    if answers != [{"unavailable": "unresolved"}]:
        raise ValueError(("unresolved drain method evidence", ask, answers))
    if any(item["code"] in NAMES for item in report["diagnostics"]):
        raise ValueError("unresolved drain method produced a lint")


def main():
    require("typed fixture positive markers", 15, SOURCE.count("// clear"))
    require("typed fixture quiet markers", 7, SOURCE.count("// quiet"))
    repaired = SOURCE.replace(
        "values.drain(0..values.len()); // clear",
        "values.drain(1..values.len()); // quiet", 1)
    if repaired == SOURCE:
        raise ValueError("repair did not change the first full drain range")
    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} positive starts", 15, sum(wanted.values()))
        require(f"{level} repaired starts", 14, sum(repaired_wanted.values()))
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            require("default driver silence", Counter(), driver(driver_folder, DEFAULT, NAMES))
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} starts", wanted, locations(pinned))
            repaired_pinned = driver(driver_folder, after, NAMES)
            require(f"pinned repaired {level} starts", repaired_wanted,
                    locations(repaired_pinned))
            require("explicit allow suppression", Counter(), driver(driver_folder, SUPPRESSED, NAMES))
            require("consumed expectation", Counter(), driver(driver_folder, EXPECTED, NAMES))
            for profile in ("clippy", "nagz"):
                clippy = profile == "clippy"
                nagz = profile == "nagz"
                require("default Whippy silence", Counter(),
                        check(root, DEFAULT, NAMES, Counter(), clippy=clippy, nagz=nagz))
                check(root, SUPPRESSED, NAMES, Counter(), clippy=clippy, nagz=nagz)
                check(root, EXPECTED, NAMES, Counter(), clippy=clippy, nagz=nagz)
                original = check(root, before, NAMES, pinned, clippy=clippy, nagz=nagz)
                changed = check(root, after, NAMES, repaired_pinned,
                                clippy=clippy, nagz=nagz)
                unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy,
                                  nagz=nagz, options=("--evidence",))
                require_unresolved(unresolved)
                edits(root, (before, original), (after, changed), (before, original),
                      clippy=clippy, nagz=nagz)
    print("clear_with_drain controls matched Rust 1.100 Clippy.")


if __name__ == "__main__":
    main()
