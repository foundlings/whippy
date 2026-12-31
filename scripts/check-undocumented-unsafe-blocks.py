"""Compare undocumented unsafe block controls with the pinned Rust driver."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from rule_controls import BINARY, check, driver, edits, package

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


def require_two_distinct_starts(findings):
    starts = Counter(
        (site.path, site.line, site.column)
        for (site, _message), count in findings.items()
        for _ in range(count)
    )
    expected = Counter({("main.rs", 13, 5): 1, ("main.rs", 21, 5): 1})
    if starts != expected or any(count != 1 for count in findings.values()):
        raise ValueError(f"expected anchored original starts {expected}, found {starts}")


def clippy_edits(root, original, changed):
    source = root / "main.rs"
    with subprocess.Popen(
        [str(BINARY), str(root), "--compat=clippy", "--serve"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        env=dict(os.environ, WHIPPY_CACHE_DIR=""),
        text=True,
    ) as child:
        if child.stdin is None or child.stdout is None:
            raise ValueError("served Clippy process did not expose its pipes")
        for text, expected in (original, changed, original):
            source.write_text(text)
            child.stdin.write("scan\n")
            child.stdin.flush()
            response = child.stdout.readline()
            if not response or json.loads(response) != expected:
                raise ValueError("served Clippy report differed from clean scan")
        child.stdin.close()
        if child.wait(timeout=180) != 1 or child.stdout.read():
            raise ValueError("unexpected served Clippy status or trailing bytes")


def main():
    with tempfile.TemporaryDirectory(prefix="undocumented-unsafe.", dir="scratch") as name:
        root = package(Path(name))
        (root / "main.rs").write_text(SOURCE)
        expected = driver(root, SOURCE, NAMES)
        require_two_distinct_starts(expected)
        check(root, SOURCE, NAMES, expected)
        check(root, SOURCE, NAMES, expected, clippy=True)

        clean = SOURCE.replace("    // This comment describes the surrounding function.\n", "")
        clean_expected = driver(root, clean, NAMES)
        clean_report = check(root, clean, NAMES, clean_expected)
        clean_clippy_report = check(root, clean, NAMES, clean_expected, clippy=True)
        changed_report = check(root, SOURCE, NAMES, expected)
        changed_clippy_report = check(root, SOURCE, NAMES, expected, clippy=True)
        edits(root, (clean, clean_report), (SOURCE, changed_report))
        clippy_edits(root, (clean, clean_clippy_report), (SOURCE, changed_clippy_report))

        default_allow = SOURCE.replace("#![warn(clippy::undocumented_unsafe_blocks)]\n", "")
        default_expected = driver(root, default_allow, NAMES)
        if default_expected:
            raise ValueError(f"default allow should suppress all sites: {default_expected}")
        check(root, default_allow, NAMES, default_expected)
        check(root, default_allow, NAMES, default_expected, clippy=True)

        allow = SOURCE
        allow_expected = driver(root, allow, NAMES)
        require_two_distinct_starts(allow_expected)
        check(root, allow, NAMES, allow_expected)
        check(root, allow, NAMES, allow_expected, clippy=True)

        denied = SOURCE.replace("#![allow(unsafe_code)]", "#![deny(clippy::undocumented_unsafe_blocks)]")
        denied_expected = driver(root, denied, NAMES)
        require_two_distinct_starts(denied_expected)
        if any(site.level != "error" for site, _ in denied_expected):
            raise ValueError(f"explicit deny should retain two errors: {denied_expected}")
        check(root, denied, NAMES, denied_expected)
        check(root, denied, NAMES, denied_expected, clippy=True)


if __name__ == "__main__":
    main()
