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
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign};
struct Number(i32);
impl Add for Number { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 - rhs.0) } }
impl AddAssign for Number { fn add_assign(&mut self, rhs: Self) { self.0 -= rhs.0; } }
struct Text(String);
impl Hash for Text { fn hash<H: Hasher>(&self, state: &mut H) { self.0.as_bytes().hash(state); self.0.hash(state); } }
struct Counter;
impl Counter { fn next(&self) -> Option<u32> { Some(1) } fn abs(&self) -> u32 { 1 } }
fn inspect(value: Box<dyn std::any::Any>) { let _ = value.type_id(); }
fn casts(value: i32) { let _ = value as f64; }
mod custom { pub trait Add<Rhs> { type Output; fn add(self, rhs: Rhs) -> Self::Output; } pub struct Number; impl Add<u8> for Number { type Output = u8; fn add(self, _: u8) -> u8 { 0 } } }
struct Clean(i32);
impl Add for Clean { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) } }
impl AddAssign for Clean { fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; } }
struct CleanText(String);
impl Hash for CleanText { fn hash<H: Hasher>(&self, state: &mut H) { self.0.hash(state); } }
struct IteratorLike;
impl IteratorLike { fn next(&self) -> u32 { 1 } fn abs(&self) -> i32 { 1 } }
fn clean(value: Box<u32>) { let _ = value.type_id(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign};
struct Clean(i32);
impl Add for Clean { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) } }
impl AddAssign for Clean { fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; } }
struct CleanText(String);
impl Hash for CleanText { fn hash<H: Hasher>(&self, state: &mut H) { self.0.hash(state); } }
struct IteratorLike;
impl IteratorLike { fn next(&self) -> u32 { 1 } fn abs(&self) -> i32 { 1 } }
fn clean(value: Box<u32>) { let _ = value.type_id(); }
fn main() {}
'''

with TemporaryDirectory(dir="scratch") as directory:
    root = package(Path(directory))
    oracle = driver(root, SOURCE, NAMES)
    observed = {finding.lint for finding in locations(oracle)}
    require("all six named lints have original positive cases", NAMES, observed)
    original = check(root, SOURCE, NAMES, oracle)
    clean_oracle = driver(root, CLEAN, NAMES)
    require("plausible clean controls are quiet", Counter(), locations(clean_oracle))
    clean_report = check(root, CLEAN, NAMES, clean_oracle)
    edits(root, (SOURCE, original), (CLEAN, clean_report))
    print("six default positive names, clean negatives, and served edit reversal")
