#!/usr/bin/env python3
"""Compare trait and method identity checks with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {
    "clippy::suspicious_arithmetic_impl",
    "clippy::suspicious_op_assign_impl",
    "clippy::impl_hash_borrow_with_str_and_bytes",
    "clippy::should_implement_trait",
    "clippy::type_id_on_box",
    "clippy::confusing_method_to_numeric_cast",
}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::suspicious_arithmetic_impl, clippy::suspicious_op_assign_impl, clippy::impl_hash_borrow_with_str_and_bytes, clippy::should_implement_trait, clippy::type_id_on_box, clippy::confusing_method_to_numeric_cast)]
use std::any::Any;
use std::hash::{Hash, Hasher};
struct Number(i32);
impl std::ops::Add for Number { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 - rhs.0) } }
impl std::ops::AddAssign for Number { fn add_assign(&mut self, rhs: Self) { self.0 = self.0 - rhs.0; } }
struct Text(String);
impl std::hash::Hash for Text { fn hash<H: Hasher>(&self, state: &mut H) { self.0.as_bytes().hash(state); self.0.hash(state); } }
impl std::borrow::Borrow<str> for Text { fn borrow(&self) -> &str { &self.0 } }
impl std::borrow::Borrow<[u8]> for Text { fn borrow(&self) -> &[u8] { self.0.as_bytes() } }
pub struct Counter;
impl Counter { pub fn next(&mut self) -> Option<u32> { Some(1) } fn abs(&self) -> u32 { 1 } }
fn inspect(value: Box<dyn Any>) { let _ = value.type_id(); }
fn casts() { let _ = u16::max as usize; }
mod custom { pub trait Add<Rhs> { type Output; fn add(self, rhs: Rhs) -> Self::Output; } pub struct Number; impl Add<u8> for Number { type Output = u8; fn add(self, _: u8) -> u8 { 0 } } }
struct Clean(i32);
impl std::ops::Add for Clean { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) } }
impl std::ops::AddAssign for Clean { fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; } }
struct CleanText(String);
impl std::hash::Hash for CleanText { fn hash<H: Hasher>(&self, state: &mut H) { self.0.hash(state); } }
impl std::borrow::Borrow<str> for CleanText { fn borrow(&self) -> &str { &self.0 } }
struct IteratorLike;
impl IteratorLike { fn next(&self) -> u32 { 1 } fn abs(&self) -> i32 { 1 } }
fn clean(value: Box<u32>) { let _ = value.type_id(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::any::Any;
use std::hash::{Hash, Hasher};
struct Clean(i32);
impl std::ops::Add for Clean { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) } }
impl std::ops::AddAssign for Clean { fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; } }
struct CleanText(String);
impl std::hash::Hash for CleanText { fn hash<H: Hasher>(&self, state: &mut H) { self.0.hash(state); } }
impl std::borrow::Borrow<str> for CleanText { fn borrow(&self) -> &str { &self.0 } }
struct IteratorLike;
impl IteratorLike { fn next(&self) -> u32 { 1 } fn abs(&self) -> i32 { 1 } }
fn clean(value: Box<u32>) { let _ = value.type_id(); }
fn main() {}
'''

with TemporaryDirectory(dir="scratch") as directory:
    root = package(Path(directory))
    oracle = driver(root.parent, SOURCE, NAMES)
    observed = {finding.lint for finding in locations(oracle)}
    require("all six named lints have original positive cases", NAMES, observed)
    original = check(root, SOURCE, NAMES, oracle)
    original_clippy = check(root, SOURCE, NAMES, oracle, clippy=True)
    suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
    suppressed_oracle = driver(root.parent, suppressed, NAMES)
    require("allow suppression", Counter(), locations(suppressed_oracle))
    check(root, suppressed, NAMES, suppressed_oracle)
    check(root, suppressed, NAMES, suppressed_oracle, clippy=True)
    escalated = SOURCE.replace("#![warn(", "#![deny(", 1)
    escalated_oracle = driver(root.parent, escalated, NAMES)
    require("deny escalation", set(NAMES), {site.lint for site in locations(escalated_oracle) if site.level == "error"})
    escalated_report = check(root, escalated, NAMES, escalated_oracle)
    escalated_clippy = check(root, escalated, NAMES, escalated_oracle, clippy=True)
    clean_oracle = driver(root.parent, CLEAN, NAMES)
    require("plausible clean controls are quiet", Counter(), locations(clean_oracle))
    clean_report = check(root, CLEAN, NAMES, clean_oracle)
    clean_clippy = check(root, CLEAN, NAMES, clean_oracle, clippy=True)
    edits(root, (SOURCE, original), (CLEAN, clean_report))
    edits(root, (SOURCE, original_clippy), (CLEAN, clean_clippy), clippy=True)
    edits(root, (SOURCE, original), (escalated, escalated_report))
    edits(root, (SOURCE, original_clippy), (escalated, escalated_clippy), clippy=True)
    print("six default positives, clean negatives, suppression, escalation and served edits in both profiles")

HASH = "clippy::impl_hash_borrow_with_str_and_bytes"
IMPORTED = """#![warn(clippy::impl_hash_borrow_with_str_and_bytes)]
use std::hash::{Hasher, Hash};
struct Label(String);
impl Hash for Label {
    fn hash<H: Hasher>(&self, state: &mut H) { self.0.hash(state); }
}
impl std::borrow::Borrow<str> for Label { fn borrow(&self) -> &str { &self.0 } }
impl std::borrow::Borrow<[u8]> for Label { fn borrow(&self) -> &[u8] { self.0.as_bytes() } }
fn main() {}
"""
QUALIFIED = IMPORTED.replace("impl Hash", "impl std::hash::Hash")
SINGLE = "".join(line for line in IMPORTED.splitlines(True) if "Borrow<[u8]>" not in line)
LOCAL = IMPORTED.replace("use std::hash::{Hasher, Hash};", """use std::hash::Hasher;
trait Hash { fn hash<H: Hasher>(&self, state: &mut H); }
mod unrelated { use std::hash::{Hasher, Hash}; }""").replace("self.0.hash(state)", "state.write(self.0.as_bytes())")

with TemporaryDirectory(dir="scratch") as directory:
    root = package(Path(directory))
    cases = (QUALIFIED, IMPORTED, SINGLE, LOCAL)
    references = [driver(root.parent, text, {HASH}) for text in cases]
    for expected, count in zip(references, (1, 1, 0, 0), strict=True):
        require("Hash implementation sites", Counter({(4, 6, "warning"): count}) if count else Counter(),
                Counter((s.line, s.column, s.level) for s in locations(expected).elements()))
    for compat in (False, True):
        reports = [(text, check(root, text, {HASH}, expected, clippy=compat, messages=True))
                   for text, expected in zip(cases, references, strict=True)]
        qualified, imported, single, local = reports
        for changed in (qualified, single, local):
            edits(root, imported, changed, clippy=compat)
    print("Hash spelling, missing byte borrow and local trait reversals matched in both profiles")
