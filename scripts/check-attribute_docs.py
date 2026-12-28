"""Compare written attribute and documentation checks with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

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

#[cfg_attr(clippy, deny(clippy::non_minimal_cfg))]
fn conditional_clippy_lint() {}

/// First list item
/// - one
///       - overindented nested item
///
/// [outer]: https://example.invalid/outer
/// [inner]: [outer]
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

mod first;
mod second;

fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        (root / "shared.rs").write_text("pub struct Shared;\n")
        observed = driver(root, SOURCE, NAMES, modules=("shared.rs",))
        observed_names = {site.lint for site in locations(observed)}
        require("driver positive for each requested lint", NAMES, observed_names)
        original = check(root, SOURCE, NAMES, observed)

        clean_driver = driver(root, CLEAN, NAMES)
        require("quiet clean control", Counter(), locations(clean_driver))
        changed = check(root, CLEAN, NAMES, clean_driver)
        edits(root, (SOURCE, original), (CLEAN, changed))

        suppressed = "#![allow(" + ", ".join(SHORT_NAMES) + ")]\n" + SOURCE
        suppressed_driver = driver(root, suppressed, NAMES, modules=("shared.rs",))
        require("full suppression", Counter(), locations(suppressed_driver))
        check(root, suppressed, NAMES, suppressed_driver)

        escalated = SOURCE.replace("#![warn(", "#![deny(", 1)
        escalated_driver = driver(root, escalated, NAMES, modules=("shared.rs",))
        expected_errors = Counter(
            {site: count for site, count in locations(observed).items()}
        )
        require("deny escalation locations", expected_errors, locations(escalated_driver))
        if any(site.level != "error" for site in locations(escalated_driver)):
            raise ValueError(("deny escalation severity", locations(escalated_driver)))
        check(root, escalated, NAMES, escalated_driver)
        print("matched positive, clean, suppression, escalation and served reversal controls")


if __name__ == "__main__":
    main()
