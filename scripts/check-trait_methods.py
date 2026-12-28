#!/usr/bin/env python3
"""Check constructor, receiver, getter, length and must-use conventions."""

from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

CONTROL = """#![allow(dead_code)]
pub struct Source {
    left: u8,
    right: u8,
    label: &'static str,
}
impl Source {
    pub fn new() -> u8 { 0 }
    pub fn left(&self) -> u8 { self.right }
    pub fn label(&self) -> &'static str { self.label }
    fn from_saved(self) -> Self { self }
    pub fn into_saved(self) -> Self { self }
}

pub struct Cache;
impl Cache {
    pub fn new() -> Self { Self }
    pub fn cache() -> Option<Self> { Some(Self) }
    pub fn len(&self) -> usize { 0 }
    pub fn size(&self) -> usize { 0 }
    #[must_use]
    pub fn reset(&mut self) {}
    #[must_use]
    pub fn refresh(&mut self) -> Result<(), ()> { Ok(()) }
    #[must_use = "inspect the failure"]
    pub fn retry(&self) -> Result<(), ()> { Ok(()) }
    #[must_use]
    pub fn value(&self) -> u8 { 0 }
}

#[derive(Default)]
pub struct Ready(u8);
impl Ready {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { usize::from(self.0) }
}
impl Ready {
    pub fn is_empty(&self) -> bool { self.0 == 0 }
}
fn main() {}
"""

SITES = {
    "new_ret_no_self": (8, 5),
    "misnamed_getters": (9, 5),
    "wrong_self_convention": (11, 19),
    "new_without_default": (17, 5),
    "self_named_constructors": (18, 5),
    "len_without_is_empty": (19, 5),
    "must_use_unit": (22, 5),
    "double_must_use": (24, 5),
}
NAMES = {f"clippy::{name}" for name in SITES}


def reference(directory, source, expected):
    observations = driver(directory, source, NAMES)
    require("pinned driver sites", expected, locations(observations))
    return observations


def expected_sites(level, offset=0):
    return Counter(
        Finding(f"clippy::{name}", "main.rs", line + offset, column, level)
        for name, (line, column) in SITES.items()
    )


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        initial = reference(directory, CONTROL, expected_sites("warning"))
        changed = CONTROL.replace(
            "    pub fn size(&self) -> usize { 0 }",
            "    pub fn is_empty(&self) -> bool { true }",
        ).replace("pub fn left(&self) -> u8 { self.right }",
                  "pub fn left(&self) -> u8 { self.left }")
        changed_expected = expected_sites("warning")
        for name in ("len_without_is_empty", "misnamed_getters"):
            line, column = SITES[name]
            del changed_expected[Finding(f"clippy::{name}", "main.rs", line, column, "warning")]
        edited = reference(directory, changed, changed_expected)
        allowed = "#![allow(" + ", ".join(sorted(NAMES)) + ")]\n" + CONTROL
        denied = "#![deny(" + ", ".join(sorted(NAMES)) + ")]\n" + CONTROL
        quiet = reference(directory, allowed, Counter())
        errors = reference(directory, denied, expected_sites("error", 1))
        initial_report = check(root, CONTROL, NAMES, initial)
        edited_report = check(root, changed, NAMES, edited)
        check(root, allowed, NAMES, quiet)
        check(root, denied, NAMES, errors)
        edits(root, (CONTROL, initial_report), (changed, edited_report))
        print("8 exact warnings and errors, 6 edited warnings, no allowed findings, served reversal matched")


if __name__ == "__main__":
    main()
