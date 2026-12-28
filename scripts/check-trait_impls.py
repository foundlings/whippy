#!/usr/bin/env python3
"""Compare written standard trait implementations with the pinned compiler."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

SHORT_NAMES = (
    "non_canonical_clone_impl",
    "non_canonical_partial_ord_impl",
    "derive_ord_xor_partial_ord",
    "derived_hash_with_manual_eq",
    "to_string_trait_impl",
    "from_over_into",
    "infallible_try_from",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = """\
use std::cmp::Ordering;
use std::convert::Infallible;

#[derive(Copy)]
struct Byte(u8);

impl Clone for Byte {
    fn clone(&self) -> Self { Self(self.0) }
    fn clone_from(&mut self, source: &Self) { *self = *source; }
}

#[derive(Copy)]
struct CanonicalByte(u8);

impl Clone for CanonicalByte {
    fn clone(&self) -> Self { *self }
}

#[derive(Eq, PartialEq)]
struct Rank(u8);
impl Ord for Rank {
    fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) }
}
impl PartialOrd for Rank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(other.cmp(self))
    }
}

#[derive(Eq, PartialEq)]
struct CanonicalRank(u8);
impl Ord for CanonicalRank {
    fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) }
}
impl PartialOrd for CanonicalRank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Ord::cmp(self, other))
    }
}

#[derive(PartialEq, Eq, Ord)]
struct DerivedOrder;
#[allow(clippy::non_canonical_partial_ord_impl)]
impl PartialOrd for DerivedOrder {
    fn partial_cmp(&self, _: &Self) -> Option<Ordering> { Some(Ordering::Equal) }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct FullyDerived;

#[derive(Hash)]
struct Hashed;
impl PartialEq for Hashed {
    fn eq(&self, _: &Self) -> bool { true }
}

#[derive(PartialEq, Hash)]
struct DerivedHash;
impl PartialEq<u8> for DerivedHash {
    fn eq(&self, _: &u8) -> bool { false }
}

struct DirectString;
impl ToString for DirectString {
    fn to_string(&self) -> String { String::new() }
}

struct Rendered;
impl std::fmt::Display for Rendered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("rendered")
    }
}

struct DirectConversion;
impl Into<u8> for DirectConversion {
    fn into(self) -> u8 { 1 }
}

struct PreferredConversion;
impl From<u8> for PreferredConversion {
    fn from(_: u8) -> Self { Self }
}

struct CheckedConversion;
impl TryFrom<u8> for CheckedConversion {
    type Error = Infallible;
    fn try_from(_: u8) -> Result<Self, Self::Error> { Ok(Self) }
}
impl TryFrom<i16> for CheckedConversion {
    type Error = i16;
    fn try_from(value: i16) -> Result<Self, Self::Error> { Err(value) }
}

struct Stricter<T>(T);
impl<T: Clone> Clone for Stricter<T> {
    fn clone(&self) -> Self { Self(self.0.clone()) }
}
impl<T: Copy> Copy for Stricter<T> {}

mod user_traits {
    pub trait ToString {}
    pub trait Into<T> {}
    pub trait TryFrom<T> { type Error; }
    pub trait Clone { fn clone(&self) -> Self; }
    pub trait PartialOrd { fn partial_cmp(&self, _: &Self) -> Option<std::cmp::Ordering>; }
    pub trait PartialEq { fn eq(&self, _: &Self) -> bool; }
    pub trait Ord {}
    pub struct User;
    impl ToString for User {}
    impl Into<u8> for User {}
    impl TryFrom<u8> for User { type Error = std::convert::Infallible; }
    impl Clone for User { fn clone(&self) -> Self { Self } }
    impl PartialOrd for User {
        fn partial_cmp(&self, _: &Self) -> Option<std::cmp::Ordering> { None }
    }
    #[derive(Hash, std::cmp::PartialEq, Eq, std::cmp::PartialOrd)]
    pub struct CustomOrder;
    impl PartialEq for CustomOrder { fn eq(&self, _: &Self) -> bool { true } }
    impl Ord for CustomOrder {}
}

fn main() {}
"""

SITES = (
    ("non_canonical_clone_impl", " { Self(self.0) }", "warning"),
    ("non_canonical_clone_impl", "fn clone_from", "warning"),
    ("non_canonical_partial_ord_impl", "impl PartialOrd for Rank", "warning"),
    ("derive_ord_xor_partial_ord", "Ord)]\nstruct DerivedOrder", "error"),
    ("derived_hash_with_manual_eq", "Hash)]\nstruct Hashed", "error"),
    ("to_string_trait_impl", "impl ToString for DirectString", "warning"),
    ("from_over_into", "impl Into<u8> for DirectConversion", "warning"),
    ("infallible_try_from", "impl TryFrom<u8> for CheckedConversion", "warning"),
)


def sites(source, level=None, remove_clone=False):
    result = Counter()
    for name, anchor, default in SITES[remove_clone:]:
        offset = source.index(anchor) + (1 if anchor.startswith(" ") else 0)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(f"clippy::{name}", "main.rs", line, column, level or default)] += 1
    return result


def configure(level):
    return f"#![{level}({', '.join('clippy::' + name for name in SHORT_NAMES)})]\n"


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        suppressed = configure("allow") + SOURCE
        changed = configure("deny") + SOURCE.replace("Self(self.0) }", "*self }", 1)
        original_oracle = driver(root, SOURCE, NAMES)
        suppressed_oracle = driver(root, suppressed, NAMES)
        changed_oracle = driver(root, changed, NAMES)
        require("default driver findings", sites(SOURCE), locations(original_oracle))
        require("suppressed driver findings", Counter(), locations(suppressed_oracle))
        require("deny driver findings", sites(changed, "error", remove_clone=True),
                locations(changed_oracle))
        original_report = check(root, SOURCE, NAMES, original_oracle)
        check(root, suppressed, NAMES, suppressed_oracle)
        changed_report = check(root, changed, NAMES, changed_oracle)
        edits(root, (SOURCE, original_report), (changed, changed_report))
        print("pinned eight default findings, seven escalated findings, full suppression and served reversal")


if __name__ == "__main__":
    main()
