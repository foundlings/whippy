"""Compare written documentation findings with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = """#![warn(clippy::doc_markdown, clippy::doc_include_without_cfg)]
#![warn(clippy::too_long_first_doc_paragraph, clippy::doc_paragraphs_missing_punctuation)]
#![doc = include_str!("note.md")]

/// Use render_tile and TileIndex to process graphics.
pub fn markdown() {}

/// Compare `render_tile`, GitHub and [a_label](https://example.org).
pub fn formatted() {}

/// A paragraph without punctuation
pub fn punctuation() {}

/// This paragraph has punctuation.
pub fn punctuated() {}

/// A drawing routine uses a grid of cells with different dimensions and origins.
/// The routine can emit a collection of rectangles and keeps their relative alignment.
/// Its caller may place those rectangles on an independent drawing surface elsewhere.
pub fn lengthy() {}

/// A drawing routine uses a grid of cells with different dimensions and origins.
///
/// The routine can emit a collection of rectangles and keeps their relative alignment.
/// Its caller may place those rectangles on an independent drawing surface elsewhere.
pub fn split() {}

/// ```rust
/// #[test]
/// fn draws() {}
/// ```
pub fn example() {}

/// ```no_run
/// #[test]
/// fn draws() {}
/// ```
pub fn skipped_example() {}

#[cfg_attr(doc, doc = include_str!("note.md"))]
pub fn conditional_include() {}

#[allow(clippy::doc_markdown, clippy::doc_include_without_cfg, clippy::too_long_first_doc_paragraph,
        clippy::doc_paragraphs_missing_punctuation, clippy::test_attr_in_doctest)]
pub mod quiet {
    /// Try check_tile
    pub fn markdown() {}

    #[doc = include_str!("note.md")]
    pub fn include() {}

    /// A drawing routine uses a grid of cells with different dimensions and origins.
    /// The routine can emit a collection of rectangles and keeps their relative alignment.
    /// Its caller may place those rectangles on an independent drawing surface elsewhere.
    pub fn lengthy() {}

    /// ```
    /// #[test]
    /// fn draws() {}
    /// ```
    pub fn example() {}
}

#[deny(clippy::doc_markdown, clippy::doc_include_without_cfg, clippy::too_long_first_doc_paragraph,
       clippy::doc_paragraphs_missing_punctuation, clippy::test_attr_in_doctest)]
pub mod strict {
    /** Try render_tile */
    pub fn markdown() {}

    #[doc = include_str!("note.md")]
    pub fn include() {}

    /// A drawing routine uses a grid of cells with different dimensions and origins.
    /// The routine can emit a collection of rectangles and keeps their relative alignment.
    /// Its caller may place those rectangles on an independent drawing surface elsewhere.
    pub fn lengthy() {}

    /// ```
    /// #[test]
    /// fn draws() {}
    /// ```
    pub fn example() {}
}

fn main() {}
"""
SITES = [
    ("doc_include_without_cfg", 3, 1, "warning"),
    ("doc_markdown", 5, 9, "warning"),
    ("doc_markdown", 5, 25, "warning"),
    ("doc_paragraphs_missing_punctuation", 11, 36, "warning"),
    ("too_long_first_doc_paragraph", 17, 1, "warning"),
    ("test_attr_in_doctest", 29, 5, "warning"),
    ("doc_markdown", 67, 13, "error"),
    ("doc_paragraphs_missing_punctuation", 67, 24, "error"),
    ("doc_include_without_cfg", 70, 5, "error"),
    ("too_long_first_doc_paragraph", 73, 5, "error"),
    ("test_attr_in_doctest", 79, 9, "error"),
]
NAMES = {f"clippy::{name}" for name, *_ in SITES}


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        for base in (directory, root):
            (base / "note.md").write_text("A short note.\n")
        oracle = driver(directory, SOURCE, NAMES)
        expected = Counter(Finding(f"clippy::{name}", "main.rs", line, column, severity)
                           for name, line, column, severity in SITES)
        require("pinned driver sites", expected, locations(oracle))
        original = check(root, SOURCE, NAMES, oracle, messages=True)
        edited = SOURCE.replace('#![doc = include_str!("note.md")]',
                                '#![cfg_attr(doc, doc = include_str!("note.md"))]', 1).replace(
            "Use render_tile and TileIndex", "Use `render_tile` and `TileIndex`", 1).replace(
            "A paragraph without punctuation", "A punctuated paragraph.", 1).replace(
            "/// The routine can emit a collection of rectangles and keeps their relative alignment.",
            "///", 1).replace(
            "```rust", "```no_run", 1)
        oracle = driver(directory, edited, NAMES)
        require("edited driver sites", Counter({site: count for site, count in expected.items()
                if site.level == "error"}), locations(oracle))
        changed = check(root, edited, NAMES, oracle, messages=True)
        edits(root, (SOURCE, original), (edited, changed))
    print("Documentation text and markup sites and served edits match")


if __name__ == "__main__":
    main()
