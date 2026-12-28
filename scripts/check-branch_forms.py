"""Compare branch and block checks with the pinned Clippy driver."""
from pathlib import Path
from tempfile import TemporaryDirectory
from rule_controls import check, driver, edits, locations, package, require

NAMES = {f"clippy::{name}" for name in (
    "blocks_in_conditions", "redundant_guards", "needless_ifs", "needless_bool_assign",
    "unused_unit", "needless_return_with_question_mark", "swap_with_temporary", "block_scrutinee",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::blocks_in_conditions, clippy::redundant_guards, clippy::needless_ifs,
clippy::needless_bool_assign, clippy::unused_unit, clippy::needless_return_with_question_mark,
clippy::swap_with_temporary, clippy::block_scrutinee)]
fn condition(flag: bool) { if { let x = flag; x } {} }
fn guard(x: Option<u8>) -> u8 { match x { Some(n) if n == 2 => n, _ => 0 } }
fn empty(flag: bool) { if flag {} }
fn boolean(flag: bool) -> bool { let mut result = false; if flag { result = true; } else { result = false; } result }
fn unit() -> () { () }
fn question() -> Result<(), ()> { return Err(())?; }
fn exchange(mut a: u8, mut b: u8) { let temporary = a; a = b; b = temporary; }
fn scrutinee(flag: bool) { match { flag } { true => (), false => () } }
fn clean(flag: bool) { if flag { work(); } let value = if flag { true } else { false }; let _ = value; }
fn work() {}
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
fn clean(flag: bool) { if flag { work(); } let value = if flag { true } else { false }; let _ = value; }
fn work() {}
fn main() {}
'''

with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    for clippy in (False, True):
        expected = driver(folder, SOURCE, NAMES)
        observed = {site.lint for site in locations(expected)}
        require("pinned driver has every requested positive", NAMES, observed)
        original = check(root, SOURCE, NAMES, expected, clippy=clippy)
        clean_expected = driver(folder, CLEAN, NAMES)
        require("plausible clean negatives", {}, locations(clean_expected))
        clean = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
        edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
        print("profile", "clippy" if clippy else "native", sorted(observed))
