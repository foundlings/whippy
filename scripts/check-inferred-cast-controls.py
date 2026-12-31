"""Compare inferred cast lints with the pinned driver in both Whippy profiles."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, locations, package

LINTS = ("clippy::as_underscore", "clippy::as_pointer_underscore")
EXPECTATION = "unfulfilled_lint_expectations"


def source(level):
    if level == "expect":
        header = "#![allow(clippy::as_underscore, clippy::as_pointer_underscore)]"
        annotations = (
            "#[expect(clippy::as_underscore)]\n"
            "fn bare(value: u8) { let _: u16 = value as _; }\n"
            "#[expect(clippy::as_pointer_underscore)]\n"
            "fn pointer(value: *const u8) { let _: *const u8 = value as *const _; }\n"
        )
    else:
        header = f"#![{level}(clippy::as_underscore, clippy::as_pointer_underscore)]"
        annotations = (
            "fn bare(value: u8) { let _: u16 = value as _; }\n"
            "fn pointer(value: *const u8) { let _: *const u8 = value as *const _; }\n"
        )
    return header + "\n" + annotations + "fn main() {}\n"


def expected(text, level):
    severity = {"warn": "warning", "deny": "error"}.get(level)
    if severity is None:
        return Counter()
    findings = Counter()
    for line_number, line in enumerate(text.splitlines(), 1):
        if "value as _" in line:
            findings[Finding(LINTS[0], "main.rs", line_number,
                             line.index("value as _") + 1, severity)] += 1
        if "*const _" in line:
            findings[Finding(LINTS[1], "main.rs", line_number,
                             line.index("*const _") + 1, severity)] += 1
    return findings


with tempfile.TemporaryDirectory(dir="scratch") as temporary:
    base = Path(temporary).resolve()
    for level in ("warn", "deny", "allow", "expect"):
        text = source(level)
        names = set(LINTS) | ({EXPECTATION} if level == "expect" else set())
        original = driver(base, text, names)
        wanted = expected(text, level)
        require(f"pinned Clippy {level}", wanted, locations(original))
        for profile in ("native", "clippy"):
            directory = base / f"{level}-{profile}"
            directory.mkdir()
            root = package(directory)
            report = check(root, text, names, original, clippy=profile == "clippy")
            pending = [gap for gap in report["configuration_gaps"]
                       if gap["kind"] == "unchecked_expectation" and gap["target"] in LINTS]
            if pending:
                raise ValueError((level, profile, pending))

print("inferred cast levels matched pinned Clippy in both Whippy profiles")
