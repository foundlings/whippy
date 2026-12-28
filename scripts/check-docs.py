"""Compare documentation lint locations, levels and edited reports."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, Finding, locations, package, require

SOURCE = """#![warn(clippy::doc_link_with_quotes)]
#![warn(clippy::doc_comment_double_space_linebreaks)]
//! Missing[^12] and present[^7].
//!
//! [^7]: Definition.

//// An accidental documentation marker
fn marker() {{}}

// A regular comment.
///// A longer decorative marker
fn regular() {{}}

///
fn empty() {{}}

/// Content
///
fn populated() {{}}

/// A hard break{spaces}
/// and continuation.
fn paragraph() {{}}

/// Calls ['lookup'] or [`lookup`].
fn quotes() {{}}

/// ```rust
/// fn main() {{
///     let sample = 0;
/// }}
/// ```
fn example() {{}}

/// ```text
/// fn main() {{
///     let sample = 0;
/// }}
/// ```
fn text() {{}}

/// Unresolved [^words], escaped \\[^3] and `code[^3]`.
fn literal() {{}}

#[deny(clippy::empty_docs)]
#[doc = ""]
fn denied() {{}}

#[allow(clippy::empty_docs, clippy::doc_link_with_quotes,
        clippy::doc_suspicious_footnotes, clippy::doc_comment_double_space_linebreaks,
        clippy::needless_doctest_main, clippy::four_forward_slashes)]
mod quiet {{
    //!
    /// Missing[^5] and ['lookup']{spaces}
    /// more.
    /// ```
    /// fn main() {{ let _ = 0; }}
    /// ```
    fn quiet() {{}}
    //// Accidental marker
    fn marker() {{}}
}}
fn main() {{}}
""".format(spaces="  ")

SITES = [
    ("doc_suspicious_footnotes", 3, 12, "warning"),
    ("four_forward_slashes", 7, 1, "warning"),
    ("empty_docs", 14, 1, "warning"),
    ("doc_comment_double_space_linebreaks", 21, 17, "warning"),
    ("doc_link_with_quotes", 25, 12, "warning"),
    ("needless_doctest_main", 29, 5, "warning"),
    ("empty_docs", 46, 9, "error"),
]
NAMES = {f"clippy::{name}" for name, *_ in SITES}


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        oracle = driver(directory, SOURCE, NAMES)
        expected = Counter(Finding(f"clippy::{name}", "main.rs", line, column, severity)
                           for name, line, column, severity in SITES)
        require("pinned driver sites", expected, locations(oracle))
        original_report = check(root, SOURCE, NAMES, oracle)
        check(root, SOURCE, NAMES, oracle, clippy=True)
        edited = SOURCE.replace("Missing[^12]", "Resolved").replace(
            "//// An accidental documentation marker", "/// Documentation").replace(
            "/// A hard break  ", "/// A soft break")
        edited_oracle = driver(directory, edited, NAMES)
        require("edited driver sites", Counter({site: count for site, count in expected.items()
                if site.line not in (3, 7, 21)}), locations(edited_oracle))
        edited_report = check(root, edited, NAMES, edited_oracle)
        edits(root, (SOURCE, original_report), (edited, edited_report))
    print("Documentation lint sites and served edits match")


if __name__ == "__main__":
    main()
