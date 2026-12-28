"""Compare written documentation contracts against the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = {
    "clippy::missing_errors_doc",
    "clippy::missing_panics_doc",
    "clippy::missing_safety_doc",
    "clippy::unnecessary_safety_doc",
    "clippy::suspicious_doc_comments",
    "clippy::tabs_in_doc_comments",
}

SOURCE = """#![allow(dead_code)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc, clippy::unnecessary_safety_doc)]
//! Signal processing.

use std::io::{self, Result as IoResult};

pub async fn load_data() -> io::Result<u32> { Ok(1) }
pub fn decode_data() -> IoResult<u32> { Ok(1) }
/// # Errors
/// Reading may fail.
pub fn recorded_errors() -> Result<u32, std::io::Error> { Ok(1) }
fn internal_io() -> Result<u32, std::io::Error> { Ok(1) }
#[doc(hidden)]
pub fn hidden_io() -> Result<u32, std::io::Error> { Ok(1) }
#[allow(clippy::missing_errors_doc)]
pub fn allowed_io() -> Result<u32, std::io::Error> { Ok(1) }

pub fn require_data(n: u32) { assert!(n > 0); }
pub fn extract_data(value: Option<u32>) -> u32 { value.unwrap() }
/// # Panics
/// The given number must be positive.
pub fn recorded_panic(n: u32) { assert!(n > 0); }
pub fn debug_checks(n: u32) { debug_assert!(n > 0); }
pub fn compile_checks() { const { assert!(u8::BITS > 0); } }
#[allow(clippy::missing_panics_doc)]
pub fn allowed_panic() { panic!("disabled"); }

pub unsafe fn raw_data() {}
pub unsafe trait Transfer {}
/// # Implementation safety
/// Implementors retain ownership.
pub unsafe trait DocumentedTransfer {}
unsafe fn internal_raw() {}
#[allow(clippy::missing_safety_doc)]
pub unsafe fn allowed_raw() {}

/// # Safety
/// Left over from an earlier version.
pub fn ready() {}
/// # SAFETY
pub trait Ready {}
/// Safety is a topic, even without a dedicated section.
pub fn ready_without_section() {}
#[allow(clippy::unnecessary_safety_doc)]
/// # Safety
pub fn allowed_section() {}

///! Documentation intended for the module.
/// A middle line.
///! More text intended for the module.
pub struct Misplaced;
/// ! A normal outer doc comment.
pub struct Normal;
#[doc = "! This is a doc attribute instead."]
pub struct Literal;
#[allow(clippy::suspicious_doc_comments)]
///! Suppressed.
pub struct AllowedPlacement;

    /// Alpha\t\tBeta\tGamma.
pub struct Tabbed;
    /** Delta\tEpsilon. */
pub struct TabbedBlock;
#[doc = "Escaped\\ttext."]
pub struct LiteralTab;
#[allow(clippy::tabs_in_doc_comments)]
/// Alpha\tBeta.
pub struct AllowedTab;

fn main() {}
"""

SITES = (
    ("missing_errors_doc", "pub async fn load_data", 1),
    ("missing_errors_doc", "pub fn decode_data", 1),
    ("missing_panics_doc", "pub fn require_data", 1),
    ("missing_panics_doc", "pub fn extract_data", 1),
    ("missing_safety_doc", "pub unsafe fn raw_data", 1),
    ("missing_safety_doc", "pub unsafe trait Transfer", 1),
    ("unnecessary_safety_doc", "pub fn ready()", 1),
    ("unnecessary_safety_doc", "pub trait Ready", 1),
    ("suspicious_doc_comments", "///! Documentation intended", 1),
    ("tabs_in_doc_comments", "    /// Alpha", 14),
    ("tabs_in_doc_comments", "    /// Alpha", 20),
    ("tabs_in_doc_comments", "    /** Delta", 14),
)

CHANGES = (
    ("pub async fn load_data", "/// # Errors\n/// Reading can fail.\npub async fn load_data"),
    ("pub fn decode_data", "/// # Errors\n/// Decoding can fail.\npub fn decode_data"),
    ("pub fn require_data", "/// # Panics\npub fn require_data"),
    ("pub fn extract_data", "/// # Panics\npub fn extract_data"),
    ("pub unsafe fn raw_data", "/// # Safety\npub unsafe fn raw_data"),
    ("pub unsafe trait Transfer", "/// # Safety\npub unsafe trait Transfer"),
    ("/// # Safety\n/// Left over", "/// # Notes\n/// Left over"),
    ("/// # SAFETY\npub trait Ready", "/// # Notes\npub trait Ready"),
    ("///!", "/// !"),
    ("\t", "    "),
)


def checked_driver(directory, source, level, sites):
    expected = Counter(
        Finding(f"clippy::{name}", "main.rs", line, column, level)
        for name, prefix, column in sites
        for line, text in enumerate(source.splitlines(), 1)
        if text.startswith(prefix)
    )
    if sum(expected.values()) != len(sites):
        raise ValueError(("ambiguous control sites", expected, sites))
    actual = driver(directory, source, NAMES)
    require("pinned driver control", expected, locations(actual))
    return actual


def main():
    changed = SOURCE
    for before, after in CHANGES:
        changed = changed.replace(before, after)
    denied = SOURCE.replace(
        "#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc, clippy::unnecessary_safety_doc)]",
        "#![deny(" + ", ".join(sorted(NAMES)) + ")]",
    )
    with TemporaryDirectory(prefix="whippy-doc-sections-") as temp:
        directory = Path(temp)
        original_reference = checked_driver(directory, SOURCE, "warning", SITES)
        changed_reference = checked_driver(directory, changed, "warning", ())
        denied_reference = checked_driver(directory, denied, "error", SITES)
        root = package(directory)
        original_report = check(root, SOURCE, NAMES, original_reference)
        edited_report = check(root, changed, NAMES, changed_reference)
        check(root, denied, NAMES, denied_reference)
        edits(root, (SOURCE, original_report), (changed, edited_report))
        print(
            f"Matched {len(SITES)} sites across {len(NAMES)} lints at warning and error levels. "
            "The repaired source was quiet, and served reports matched clean scans through reversal."
        )


if __name__ == "__main__":
    main()
