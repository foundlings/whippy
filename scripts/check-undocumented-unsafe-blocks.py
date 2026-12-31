"""Compare undocumented unsafe block controls with the pinned Rust driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

LINT = "clippy::undocumented_unsafe_blocks"
NAMES = {LINT}
SOURCE = """#![allow(unsafe_code)]
#![warn(clippy::undocumented_unsafe_blocks)]
fn read(pointer: *const u8) -> u8 {
    // This comment describes the surrounding function.
    unsafe { *pointer }
}
fn documented(pointer: *const u8) -> u8 {
    // SAFETY: the caller guarantees a live, aligned pointer.
    unsafe { *pointer }
}
fn nested(pointer: *const u8) -> u8 {
    /* unrelated note */
    unsafe { *pointer }
}
unsafe fn declaration_only() {}
fn safe_block() { let _value = 7; }
#[allow(clippy::undocumented_unsafe_blocks)]
fn locally_allowed(pointer: *const u8) -> u8 { unsafe { *pointer } }
fn main() {}
"""


def require_two_distinct_starts(findings):
    starts = Counter(
        (site.path, site.line, site.column)
        for (site, _message), count in findings.items()
        for _ in range(count)
    )
    expected = Counter({("main.rs", 5, 5): 1, ("main.rs", 13, 5): 1})
    if starts != expected or any(count != 1 for count in findings.values()):
        raise ValueError(f"expected anchored original starts {expected}, found {starts}")


def main():
    with tempfile.TemporaryDirectory(prefix="undocumented-unsafe.", dir="scratch") as name:
        root = Path(name).resolve()
        package_root = package(root)
        (package_root / "main.rs").write_text(SOURCE)
        expected = driver(root, SOURCE, NAMES)
        require_two_distinct_starts(expected)
        check(package_root, SOURCE, NAMES, expected)
        check(package_root, SOURCE, NAMES, expected, clippy=True)

        clean = SOURCE.replace(
            "    // This comment describes the surrounding function.\n",
            "    // SAFETY: the caller guarantees a live, aligned pointer.\n",
        )
        clean_expected = driver(root, clean, NAMES)
        clean_starts = Counter(
            (site.path, site.line, site.column)
            for (site, _message), count in clean_expected.items()
            for _ in range(count)
        )
        if clean_starts != Counter({("main.rs", 13, 5): 1}):
            raise ValueError(f"preceding SAFETY explanation should leave only the second site: {clean_starts}")
        clean_report = check(package_root, clean, NAMES, clean_expected)
        clean_clippy_report = check(package_root, clean, NAMES, clean_expected, clippy=True)
        changed_report = check(package_root, SOURCE, NAMES, expected)
        changed_clippy_report = check(package_root, SOURCE, NAMES, expected, clippy=True)
        edits(package_root, (clean, clean_report), (SOURCE, changed_report))
        edits(package_root, (clean, clean_clippy_report), (SOURCE, changed_clippy_report), clippy=True)

        default_allow = SOURCE.replace("#![warn(clippy::undocumented_unsafe_blocks)]\n", "")
        default_expected = driver(root, default_allow, NAMES)
        if default_expected:
            raise ValueError(f"default allow should suppress all sites: {default_expected}")
        check(package_root, default_allow, NAMES, default_expected)
        check(package_root, default_allow, NAMES, default_expected, clippy=True)

        allow = SOURCE
        allow_expected = driver(root, allow, NAMES)
        require_two_distinct_starts(allow_expected)
        check(package_root, allow, NAMES, allow_expected)
        check(package_root, allow, NAMES, allow_expected, clippy=True)

        denied = SOURCE.replace(
            "#![warn(clippy::undocumented_unsafe_blocks)]",
            "#![deny(clippy::undocumented_unsafe_blocks)]",
        )
        denied_expected = driver(root, denied, NAMES)
        require_two_distinct_starts(denied_expected)
        if any(site.level != "error" for site, _ in denied_expected):
            raise ValueError(f"explicit deny should retain two errors: {denied_expected}")
        check(package_root, denied, NAMES, denied_expected)
        check(package_root, denied, NAMES, denied_expected, clippy=True)


if __name__ == "__main__":
    main()
