"""Compare typed unsafe operation counts against Rust 1.100 and served scans."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

LINT = "clippy::multiple_unsafe_ops_per_block"
NAMES = {LINT}
CONTROL = Path("corpus/typed/multiple_unsafe_ops_per_block.rs")
EXPECTED_STARTS = Counter({
    (20, 5): 1,
    (28, 5): 1,
    (36, 5): 1,
    (44, 5): 1,
    (52, 5): 1,
    (60, 5): 1,
    (68, 5): 1,
    (76, 5): 1,
    (84, 5): 1,
    (133, 5): 1,
    (144, 5): 1,
})
SPLIT = """    unsafe { call(); }
    unsafe { call(); }
"""


def anchored(findings):
    starts = Counter((site.line, site.column) for site, _message in findings.elements())
    if starts != EXPECTED_STARTS:
        raise ValueError(f"unexpected original control starts: {starts}")


def main():
    text = CONTROL.read_text()
    if text.count("//~^ multiple_unsafe_ops_per_block") != len(EXPECTED_STARTS):
        raise ValueError("positive control marker count changed")
    with tempfile.TemporaryDirectory(prefix="unsafe-ops.", dir="scratch") as name:
        root = Path(name).resolve()
        project = package(root)
        expected = driver(root, text, NAMES)
        anchored(expected)
        if any(site.level != "warning" for site, _message in expected):
            raise ValueError(f"warn source has unexpected levels: {expected}")
        check(project, text, NAMES, expected, messages=True)
        check(project, text, NAMES, expected, messages=True, clippy=True)

        denied = text.replace(
            "#![warn(clippy::multiple_unsafe_ops_per_block)]",
            "#![deny(clippy::multiple_unsafe_ops_per_block)]",
        )
        denied_expected = driver(root, denied, NAMES)
        if any(site.level != "error" for site, _message in denied_expected):
            raise ValueError(f"deny source has unexpected levels: {denied_expected}")
        check(project, denied, NAMES, denied_expected, messages=True)
        check(project, denied, NAMES, denied_expected, messages=True, clippy=True)

        default_allow = text.replace(
            "#![warn(clippy::multiple_unsafe_ops_per_block)]\n", ""
        )
        default_expected = driver(root, default_allow, NAMES)
        if default_expected:
            raise ValueError(f"default allow emitted driver findings: {default_expected}")
        check(project, default_allow, NAMES, default_expected, messages=True)
        check(project, default_allow, NAMES, default_expected, messages=True, clippy=True)

        split = text.replace(
            "    unsafe {\n        //~^ multiple_unsafe_ops_per_block\n        call();\n        call();\n    }\n",
            SPLIT,
            1,
        )
        split_expected = driver(root, split, NAMES)
        split_starts = Counter((site.line, site.column) for site, _message in split_expected.elements())
        expected_after_split = Counter(
            (line - 3 if line > 28 else line, col)
            for line, col in EXPECTED_STARTS.elements() if line != 28
        )
        if split_starts != expected_after_split:
            raise ValueError(f"split repair findings differ: {split_starts}")
        unknown = """#![warn(clippy::multiple_unsafe_ops_per_block)]
unsafe fn call() {}
fn main() { unsafe { call(); missing(); call(); } }
"""
        for profile in (False, True):
            report = check(project, unknown, NAMES, Counter(), clippy=profile)
            gaps = [gap for gap in report["configuration_gaps"]
                    if gap.get("name") == LINT and gap.get("reason") == "unresolved"
                    and gap.get("path") == "main.rs"]
            if report["outcome"] != "incomplete" or len(gaps) != 1:
                raise ValueError(("unknown unsafe operations", report["configuration_gaps"]))
        original_report = check(project, text, NAMES, expected, messages=True)
        split_report = check(project, split, NAMES, split_expected, messages=True)
        edits(project, (text, original_report), (split, split_report), (text, original_report))
        original_clippy = check(project, text, NAMES, expected, messages=True, clippy=True)
        split_clippy = check(project, split, NAMES, split_expected, messages=True, clippy=True)
        edits(project, (text, original_clippy), (split, split_clippy), (text, original_clippy), clippy=True)


if __name__ == "__main__":
    main()
