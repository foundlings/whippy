#!/usr/bin/env python3
"""Compare written cfg and attribute sites with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, check, driver, locations, package, require
from nagz_differential import Finding

CFG = """\
#![allow(dead_code)]
#[cfg(all(any(windows), not(unix), all()))]
fn disabled() {}
#[cfg(all(unix, target_pointer_width = "64"))]
fn necessary() {}
#[cfg(any())]
#[cfg(all(unix))]
mod invisible {
    #[cfg(any(unix))]
    fn hidden() {}
}
#[allow(clippy::non_minimal_cfg)]
#[cfg(all(any()))]
mod quiet {
    #[cfg(all(unix))]
    fn hidden() {}
}
#[deny(clippy::deprecated_clippy_cfg_attr)]
#[cfg_attr(not(any(feature = "cargo-clippy")), derive(Debug))]
struct Legacy;
#[cfg(feature = "cargo-clippy")]
fn old_feature() {}
#[cfg_attr(clippy, derive(Debug))]
struct Modern;
#[allow(clippy::deprecated_clippy_cfg_attr)]
#[cfg(feature = "cargo-clippy")]
fn quiet_feature() {}
#[cfg_attr(rustfmt, rustfmt::skip)]
fn legacy_format() {}
#[rustfmt::skip]
fn modern_format() {}
#[allow(clippy::deprecated_cfg_attr)]
#[cfg_attr(rustfmt, rustfmt_skip)]
fn quiet_format() {}
#[clippy::msrv = "1.29"]
mod old_toolchain {
    #[cfg_attr(rustfmt, rustfmt::skip)]
    fn previous_format() {}
}
fn main() {}
"""

ATTRIBUTES = """\
#![allow(dead_code)]
#![warn(clippy::no_mangle_with_rust_abi)]
#[allow(unused)]
#[allow(unused, missing_docs)]
fn repeated() {}
#[allow(clippy::duplicated_attributes)]
#[allow(unused, unused)]
fn quiet_repeat() {}
#[allow(unused, reason = "internal")]
#[allow(missing_docs, reason = "internal")]
fn distinct() {}
#[rustfmt::skip]
#[rustfmt::skip]
fn repeated_tool() {}
/// Outside.
fn documented() {
    //! Inside.
}
#[allow(unused)]
fn mixed() {
    #![allow(dead_code)]
}
#[allow(clippy::mixed_attributes_style)]
/// Outside.
fn quiet_mixed() {
    //! Inside.
}
#[allow(unused)]
fn unrelated() {
    //! Inside.
}
#[unsafe(no_mangle)]
pub unsafe fn export() {}
#[unsafe(no_mangle)]
extern "Rust" fn explicit_rust() {}
#[unsafe(no_mangle)]
extern "C" fn explicit_c() {}
#[cfg_attr(all(), unsafe(no_mangle))]
pub fn conditional_export() {}
#[cfg_attr(any(), unsafe(no_mangle))]
pub fn conditional_quiet() {}
#[allow(clippy::no_mangle_with_rust_abi)]
#[unsafe(no_mangle)]
fn quiet_export() {}
#[cfg(any())]
#[unsafe(no_mangle)]
fn hidden_export() {}
fn main() {}
"""

CHANGED = (ATTRIBUTES.replace("allow(unused, missing_docs)", "allow(missing_docs)")
           .replace("    //! Inside.\n}", "    // Inside.\n}", 1)
           .replace("pub unsafe fn export()", 'pub unsafe extern "C" fn export()')
           .replace("#[cfg_attr(all(), unsafe(no_mangle))]", "#[cfg_attr(any(), unsafe(no_mangle))]"))


def sites(lint, entries):
    return [Finding("clippy::" + lint, "main.rs", line, column, severity)
            for line, column, severity in entries]


CFG_SITES = Counter(
    sites("non_minimal_cfg", [(2, 11, "warning"), (2, 36, "warning"),
                            (7, 7, "warning"), (9, 11, "warning")])
    + sites("deprecated_clippy_cfg_attr", [(19, 20, "error"), (21, 7, "warning")])
    + sites("deprecated_cfg_attr", [(28, 1, "warning")])
)
ATTRIBUTE_SITES = Counter(
    sites("duplicated_attributes", [(4, 9, "warning"), (13, 1, "warning")])
    + sites("mixed_attributes_style", [(15, 1, "warning"), (19, 1, "warning")])
    + sites("no_mangle_with_rust_abi", [(33, 1, "warning"), (39, 1, "warning")])
)
CHANGED_SITES = Counter(site for site in ATTRIBUTE_SITES if site.line in {13, 19})


def oracle(directory, text, expected, names):
    observed = driver(directory, text, names)
    require("pinned driver locations and levels", expected, locations(observed))
    return observed


def main():
    names = {site.lint for site in CFG_SITES | ATTRIBUTE_SITES}
    with TemporaryDirectory(prefix="whippy-cfg-") as temp:
        directory = Path(temp)
        root = package(directory)
        cfg = oracle(directory, CFG, CFG_SITES, names)
        initial = oracle(directory, ATTRIBUTES, ATTRIBUTE_SITES, names)
        changed = oracle(directory, CHANGED, CHANGED_SITES, names)
        check(root, CFG, names, cfg)
        original_report = check(root, ATTRIBUTES, names, initial)
        changed_report = check(root, CHANGED, names, changed)
        reversed_report = check(root, ATTRIBUTES, names, initial)
        compare_served(BINARY, root, directory / "cache", root / "main.rs",
                       [(ATTRIBUTES, original_report), (CHANGED, changed_report),
                        (ATTRIBUTES, reversed_report)])
        if (root / "target").exists():
            raise ValueError("unexpected served build output")
    print("six cfg and attribute rules match pinned driver sites, levels and served edits")


if __name__ == "__main__":
    main()
