"""Compare undocumented unsafe block controls with the pinned Rust driver."""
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
"""


def main():
    with tempfile.TemporaryDirectory(prefix="undocumented-unsafe.", dir="scratch") as name:
        root = package(Path(name))
        (root / "main.rs").write_text(SOURCE)
        expected = driver(root, SOURCE, NAMES)
        if sum(expected.values()) != 2:
            raise ValueError(f"expected two undocumented unsafe block controls: {expected}")
        check(root, SOURCE, NAMES, expected)
        check(root, SOURCE, NAMES, expected, clippy=True)

        clean = SOURCE.replace("    // This comment describes the surrounding function.\n", "")
        clean_expected = driver(root, clean, NAMES)
        clean_report = check(root, clean, NAMES, clean_expected)
        changed_report = check(root, SOURCE, NAMES, expected)
        edits(root, (clean, clean_report), (SOURCE, changed_report))

        default_allow = SOURCE.replace("#![warn(clippy::undocumented_unsafe_blocks)]\n", "")
        default_expected = driver(root, default_allow, NAMES)
        if default_expected:
            raise ValueError(f"default allow should suppress all sites: {default_expected}")
        check(root, default_allow, NAMES, default_expected)
        check(root, default_allow, NAMES, default_expected, clippy=True)

        allow = SOURCE
        allow_expected = driver(root, allow, NAMES)
        if sum(allow_expected.values()) != 2:
            raise ValueError(f"local allow should suppress its single site: {allow_expected}")
        check(root, allow, NAMES, allow_expected)
        check(root, allow, NAMES, allow_expected, clippy=True)

        denied = SOURCE.replace("#![allow(unsafe_code)]", "#![deny(clippy::undocumented_unsafe_blocks)]")
        denied_expected = driver(root, denied, NAMES)
        if sum(denied_expected.values()) != 2 or any(site.level != "error" for site, _ in denied_expected):
            raise ValueError(f"explicit deny should retain two errors: {denied_expected}")
        check(root, denied, NAMES, denied_expected)
        check(root, denied, NAMES, denied_expected, clippy=True)


if __name__ == "__main__":
    main()
