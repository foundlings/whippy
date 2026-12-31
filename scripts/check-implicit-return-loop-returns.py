"""Compare original tail-loop break controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::implicit_return"
SOURCE = Path("corpus/typed/implicit_return_loop_returns.rs").read_text()
SCRATCH = Path("scratch")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        marker = line.find("// lint=")
        if marker < 0:
            continue
        token = line[marker + len("// lint="):].strip()
        column = line.index("break ", 0, marker)
        if column < 0 or not token:
            raise ValueError(("missing marked expression", number, line))
        findings[Finding(LINT, "main.rs", number, column + 1, level)] += 1
    return findings


def main():
    SCRATCH.mkdir(exist_ok=True)
    original = marked(SOURCE, "error")
    require("explicit original marker count", 5, sum(original.values()))
    edited = SOURCE.replace("break 1; // lint=1", "return 1;", 1)
    repaired = marked(edited, "error")
    require("explicit one-site repair count", 4, sum(repaired.values()))

    for level in ("warn", "deny"):
        before = SOURCE.replace(
            "#![deny(clippy::implicit_return)]", f"#![{level}(clippy::implicit_return)]", 1
        )
        after = edited.replace(
            "#![deny(clippy::implicit_return)]", f"#![{level}(clippy::implicit_return)]", 1
        )
        severity = "warning" if level == "warn" else "error"
        with TemporaryDirectory(dir=SCRATCH) as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            before_driver = driver(driver_folder, before, {LINT})
            after_driver = driver(driver_folder, after, {LINT})
            require(f"pinned {level} starts", marked(before, severity), locations(before_driver))
            require(f"pinned repaired {level} starts", marked(after, severity), locations(after_driver))
            for clippy in (False, True):
                unresolved = (
                    "#![warn(clippy::implicit_return)]\n#![allow(dead_code, clippy::never_loop)]\n"
                    "fn unknown() -> Missing { loop { break missing(); } } fn main() {}\n"
                )
                report = check(root, unresolved, {LINT}, Counter(), clippy=clippy)
                gaps = [
                    gap for gap in report["configuration_gaps"]
                    if gap["kind"] == "unexpanded" and gap["name"] == LINT
                    and gap["path"] == "main.rs" and gap["reason"] == "unresolved"
                ]
                if report["outcome"] != "incomplete" or len(gaps) != 1 or gaps[0]["count"] != 1:
                    raise ValueError(("unresolved loop break", report["configuration_gaps"]))
                original_report = check(
                    root, before, {LINT}, before_driver, messages=True, clippy=clippy
                )
                repaired_report = check(
                    root, after, {LINT}, after_driver, messages=True, clippy=clippy
                )
                restored_report = check(
                    root, before, {LINT}, before_driver, messages=True, clippy=clippy
                )
                edits(
                    root,
                    (before, original_report),
                    (after, repaired_report),
                    (before, restored_report),
                    clippy=clippy,
                )
    print("Original tail-loop break controls and served reversal matched.")


if __name__ == "__main__":
    main()
