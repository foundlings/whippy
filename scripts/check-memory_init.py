"""Compare initialization and replacement rules with original controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

NAMES = [
    "clippy::uninit_vec", "clippy::mem_replace_with_uninit",
    "clippy::uninit_assumed_init", "clippy::mem_replace_with_default",
    "clippy::mem_replace_option_with_none", "clippy::mem_replace_option_with_some",
    "clippy::replace_box", "clippy::manual_take",
]

SOURCE = r'''#![allow(dead_code, deprecated, invalid_value)]
#![warn(clippy::uninit_vec, clippy::mem_replace_with_uninit, clippy::uninit_assumed_init,
    clippy::mem_replace_with_default, clippy::mem_replace_option_with_none,
    clippy::mem_replace_option_with_some, clippy::replace_box, clippy::manual_take)]
use std::mem;
fn uninit_vec(n: usize) {
    let mut values: Vec<u8> = Vec::with_capacity(n);
    unsafe { values.set_len(n); }
}
fn uninit_replace(value: &mut Vec<u8>) -> Vec<u8> {
    unsafe { mem::replace(value, mem::uninitialized()) }
}
fn assume_init() -> String {
    unsafe { std::mem::MaybeUninit::<String>::uninit().assume_init() }
}
fn default_replace(value: &mut String) -> String { mem::replace(value, String::default()) }
fn option_none(value: &mut Option<u8>) -> Option<u8> { mem::replace(value, None) }
fn option_some(value: &mut Option<u8>) -> Option<u8> { mem::replace(value, Some(3)) }
fn replace_box(value: &mut Box<String>) { *value = Box::new(String::new()); }
fn manual_take(mut value: bool) -> bool { if value { value = false; true } else { false } }
fn quiet(value: &mut Option<u8>, n: usize) {
    let mut values: Vec<MaybeUninit<u8>> = Vec::with_capacity(n);
    unsafe { values.set_len(n); }
    let _ = mem::replace(value, Some(4));
    let _ = value.take();
    let mut text = String::new();
    let _ = mem::replace(&mut text, String::from("not default"));
    let mut byte = 0_u8;
    let _ = unsafe { mem::replace(&mut byte, mem::zeroed()) };
    let mut boxed = Box::new(String::new());
    boxed = Box::new(String::new());
    *boxed = String::new();
    let _ = unsafe { MaybeUninit::<MaybeUninit<u8>>::uninit().assume_init() };
    let mut flag = false;
    let _ = if flag { flag = false; true } else { true };
    let mut empty: Vec<u8> = Vec::with_capacity(2);
    unsafe { empty.set_len(0); }
    let _ = n;
}
use std::mem::MaybeUninit;
#[allow(clippy::mem_replace_option_with_none)]
fn allowed(value: &mut Option<u8>) { let _ = mem::replace(value, None); }
#[deny(clippy::mem_replace_with_default)]
fn denied(value: &mut String) { let _ = mem::replace(value, String::default()); }
#[clippy::msrv = "1.39"]
fn unavailable(s: &mut String) { let _ = mem::replace(s, String::default()); }
fn discarded(s: &mut String) { mem::replace(s, String::default()); }
fn consumed(s: &mut String) { let _ = mem::replace(s, String::default()); }
struct MaybeUninitCounter(u8);
struct Partial { ignored: MaybeUninit<u8>, required: u8 }
struct Raw(MaybeUninit<u8>);
type Alias = Raw;
fn elements(n: usize) {
    let mut counters: Vec<MaybeUninitCounter> = Vec::with_capacity(n);
    unsafe { counters.set_len(n); }
    let mut partial: Vec<Partial> = Vec::with_capacity(n);
    unsafe { partial.set_len(n); }
    let mut raw: Vec<Alias> = Vec::with_capacity(n);
    unsafe { raw.set_len(n); }
    let _: MaybeUninitCounter = unsafe { MaybeUninit::uninit().assume_init() };
    let _: Partial = unsafe { MaybeUninit::uninit().assume_init() };
    let _: Alias = unsafe { MaybeUninit::uninit().assume_init() };
}
fn main() {}
'''
EDITED = SOURCE.replace("mem::replace(value, Some(3))", "value.replace(3)").replace(
    "fn quiet(value: &mut Option<u8>, n: usize) {", "fn quiet(value: &mut Option<u8>, n: usize) {\n    let _clean = 1;")

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    guard_source = r'''#![allow(dead_code)]
#![warn(clippy::replace_box, clippy::manual_take)]
fn unrelated(mut active: bool) -> bool {
    if active { true } else { active = false; false }
}
fn writes(mut values: Box<u8>, mut text: Box<str>) {
    *values = Default::default();
    *values = u8::default();
    text = Default::default();
}
fn main() {}
'''
    guard_names = ['clippy::replace_box', 'clippy::manual_take']
    guard_driver = driver(folder, guard_source, guard_names)
    check(root, guard_source, guard_names, guard_driver)
    companions = Counter()
    original_result = driver(folder, SOURCE, NAMES, paired_primary=("clippy::uninit_vec", companions))
    print("uninit_vec companion starts", sorted(companions.items()))
    print("pinned driver primary locations:")
    for site, count in sorted(locations(original_result).items(), key=lambda item: (item[0].lint, item[0].line)):
        print(site.lint, site.line, site.column, site.level, count)
    baseline = check(root, SOURCE, NAMES, original_result)
    edited_companions = Counter()
    edited_result = driver(folder, EDITED, NAMES, paired_primary=("clippy::uninit_vec", edited_companions))
    changed = check(root, EDITED, NAMES, edited_result)
    edits(root, (SOURCE, baseline), (EDITED, changed))
    print("original driver controls and served edit reversal agree")
