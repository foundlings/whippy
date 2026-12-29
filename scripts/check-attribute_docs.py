"""Compare written attribute and documentation checks with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

SHORT_NAMES = (
    "useless_attribute",
    "unnecessary_clippy_cfg",
    "doc_lazy_continuation",
    "doc_nested_refdefs",
    "doc_overindented_list_items",
    "blanket_clippy_restriction_lints",
    "duplicate_mod",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::useless_attribute, clippy::unnecessary_clippy_cfg,
    clippy::doc_lazy_continuation, clippy::doc_nested_refdefs,
    clippy::doc_overindented_list_items, clippy::blanket_clippy_restriction_lints,
    clippy::duplicate_mod)]

#[allow(dead_code)]
fn misplaced_allow() {}

#[allow(unused_variables)]
use std::fmt;

#[cfg_attr(clippy, deny(clippy::non_minimal_cfg))]
fn conditional_clippy_lint() {}

/// - first item
/// continuation without list indentation
///
/// - second item
///      overindented continuation
///
/// - [inner]: https://example.invalid/inner
pub fn document() {}

#[warn(clippy::restriction)]
fn blanket_group() {}

#[path = "shared.rs"]
mod first;
#[path = "./shared.rs"]
mod second;

fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
#![warn(clippy::useless_attribute, clippy::unnecessary_clippy_cfg,
    clippy::doc_lazy_continuation, clippy::doc_nested_refdefs,
    clippy::doc_overindented_list_items, clippy::blanket_clippy_restriction_lints,
    clippy::duplicate_mod)]

fn misplaced_allow() {}

#[cfg_attr(not(clippy), deny(clippy::non_minimal_cfg))]
fn conditional_clippy_lint() {}

/// First list item
/// - one
///   - correctly indented nested item
///
/// [outer]: https://example.invalid/outer
/// [inner]: https://example.invalid/inner
pub fn document() {}

#[allow(clippy::restriction)]
fn blanket_group() {}

mod first {}
mod second {}

fn main() {}
'''


def require_each_lint(label, findings):
    observed = {site.lint for site in locations(findings)}
    require(label, NAMES, observed)


def paired_primaries(findings, companions, label):
    duplicate_records = [
        (site, message, count)
        for (site, message), count in findings.items()
        if site.lint == "clippy::duplicate_mod"
    ]
    require(f"{label} duplicate module diagnostic", 1, len(duplicate_records))
    (site, message, _count), = duplicate_records
    companion_count = sum(companions.values())
    require(f"{label} duplicate module companion primary", 1, companion_count)
    expected = findings.copy()
    for (line, column), count in companions.items():
        companion = Finding(site.lint, site.path, line, column, site.level)
        expected[(companion, message)] += count
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        for directory in (root, root.parent):
            (directory / "shared.rs").write_text("pub struct Shared;\n")
        companion_sites = Counter()
        observed = driver(
            root.parent, SOURCE, NAMES, modules=("shared.rs",),
            paired_primary=("clippy::duplicate_mod", companion_sites),
        )
        require_each_lint("driver positive for each requested lint", observed)
        expected = paired_primaries(observed, companion_sites, "original")
        original = check(root, SOURCE, NAMES, expected)
        original_clippy = check(root, SOURCE, NAMES, expected, clippy=True)

        clean_driver = driver(root.parent, CLEAN, NAMES)
        require("quiet clean control", Counter(), locations(clean_driver))
        changed = check(root, CLEAN, NAMES, clean_driver)
        clean_clippy = check(root, CLEAN, NAMES, clean_driver, clippy=True)
        edits(root, (SOURCE, original), (CLEAN, changed))
        edits(root, (SOURCE, original_clippy), (CLEAN, clean_clippy), clippy=True)

        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed_driver = driver(
            root.parent, suppressed, NAMES, modules=("shared.rs",),
            paired_primary=("clippy::duplicate_mod", Counter()),
        )
        require("full suppression", Counter(), locations(suppressed_driver))
        check(root, suppressed, NAMES, suppressed_driver)
        check(root, suppressed, NAMES, suppressed_driver, clippy=True)

        escalated = SOURCE.replace("#![warn(", "#![deny(", 1)
        escalated_companions = Counter()
        escalated_driver = driver(
            root.parent, escalated, NAMES, modules=("shared.rs",),
            paired_primary=("clippy::duplicate_mod", escalated_companions),
        )
        require_each_lint("escalated driver positive for each requested lint", escalated_driver)
        if any(site.level != "error" for site in locations(escalated_driver)):
            raise ValueError(("deny escalation severity", locations(escalated_driver)))
        expected_errors = paired_primaries(
            escalated_driver, escalated_companions, "escalated"
        )
        check(root, escalated, NAMES, expected_errors)
        check(root, escalated, NAMES, expected_errors, clippy=True)
        print("matched positive, clean, suppression, escalation and served reversal controls")


if __name__ == "__main__":
    main()
