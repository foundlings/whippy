"""Compare written broken documentation links with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

NAME = "clippy::doc_broken_link"
NAMES = {NAME}

SOURCE = """#![allow(dead_code)]
#![warn(clippy::doc_broken_link)]

/// A URL split after its scheme.
/// [scheme](https://
/// example.invalid/path)
pub fn scheme_split() {}

/// A URL split inside its host.
/// [host](https://example
/// .invalid/path)
pub fn host_split() {}

/// A URL split after the HTTP scheme.
/// [http](http://
/// example.invalid/path)
pub fn http_split() {}

/// An intact single-line URL is valid.
/// [intact](https://example.invalid/path)
pub fn intact_link() {}

/// A complete URL may close on the next doc line.
/// [closing](https://example.invalid/path
/// )
pub fn closing_paren_next_line() {}

mod indented_docs {
    /// An indented URL split after its scheme.
    /// [indented](https://
    /// example.invalid/path)
    pub fn indented_scheme_split() {}
}

// Ordinary comments do not form documentation links.
// [ordinary](https://example
// .invalid/path)
pub fn ordinary_comment() {}

/// Brackets in prose are not necessarily links: [a type name].
pub fn bracket_prose() {}

#[allow(clippy::doc_broken_link)]
/// A locally suppressed split URL.
/// [suppressed](https://example
/// .invalid/path)
pub fn suppressed_link() {}

fn main() {}
"""

DENIED = SOURCE.replace(
    "#![warn(clippy::doc_broken_link)]",
    "#![deny(clippy::doc_broken_link)]",
)
DEFAULT = SOURCE.replace("#![warn(clippy::doc_broken_link)]\n", "")
EDITED = SOURCE.replace("https://\n/// example.invalid", "https://example.invalid")
EDITED = EDITED.replace("https://example\n/// .invalid", "https://example.invalid")
EDITED = EDITED.replace("http://\n/// example.invalid", "http://example.invalid")
EDITED = EDITED.replace("https://\n    /// example.invalid", "https://example.invalid")

SITES = (
    ("/// [scheme]", 5),
    ("/// [host]", 5),
    ("/// [http]", 5),
    ("    /// [indented]", 9),
)


def expected(source, level):
    findings = Counter()
    for prefix, column in SITES:
        matches = [
            line
            for line, text in enumerate(source.splitlines(), 1)
            if text.startswith(prefix)
        ]
        if source is not EDITED:
            if len(matches) != 1:
                raise ValueError((prefix, matches))
            findings[Finding(NAME, "main.rs", matches[0], column, level)] += 1
    return findings


def checked_driver(directory, source, level, enabled):
    expected_sites = expected(source, level) if enabled else Counter()
    observed = driver(directory, source, NAMES)
    require("pinned driver locations", expected_sites, locations(observed))
    return observed


def main():
    with TemporaryDirectory(prefix="whippy-doc-broken-link-") as temp:
        directory = Path(temp)
        warning = checked_driver(directory, SOURCE, "warning", True)
        clean = checked_driver(directory, EDITED, "warning", False)
        denied = checked_driver(directory, DENIED, "error", True)
        default = checked_driver(directory, DEFAULT, "warning", False)
        root = package(directory)

        warning_report = check(root, SOURCE, NAMES, warning)
        clean_report = check(root, EDITED, NAMES, clean)
        check(root, DENIED, NAMES, denied)
        check(root, DEFAULT, NAMES, default)
        edits(root, (SOURCE, warning_report), (EDITED, clean_report))

        compat_warning = check(root, SOURCE, NAMES, warning, clippy=True)
        compat_clean = check(root, EDITED, NAMES, clean, clippy=True)
        check(root, DENIED, NAMES, denied, clippy=True)
        check(root, DEFAULT, NAMES, default, clippy=True)
        edits(root, (SOURCE, compat_warning), (EDITED, compat_clean), clippy=True)
        require("distinct positive starts", 4, len(warning))
        print("Matched four distinct broken-link starts, deny severity, default allow, suppression, and served repair reversal.")


if __name__ == "__main__":
    main()
