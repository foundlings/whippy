"""Compare written transmute rules against pinned Clippy and edit replay."""
from collections import Counter
from pathlib import Path
import tempfile
from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unsound_collection_transmute, clippy::eager_transmute, clippy::wrong_transmute, clippy::useless_transmute, clippy::missing_transmute_annotations, clippy::transmute_int_to_non_zero, clippy::transmute_int_to_bool)]
fn positives(x: u8, f: f64, v: Vec<u8>) {
    unsafe {
        let _: bool = std::mem::transmute::<u8, bool>(x);
        let _: std::num::NonZeroU8 = std::mem::transmute::<u8, std::num::NonZeroU8>(x);
        let _: *const u8 = std::mem::transmute::<f64, *const u8>(f);
        let _: u8 = std::mem::transmute::<u8, u8>(x);
        let _: Vec<u16> = std::mem::transmute::<Vec<u8>, Vec<u16>>(v);
        let _ = (x < 2).then_some(std::mem::transmute::<u8, std::num::NonZeroU8>(x));
        let _: bool = std::mem::transmute(x);
    }
}
fn quiet(x: u16) { unsafe { let _: u16 = std::mem::transmute::<u16, u16>(x); } }
fn missing(x: u16) { let mut target: u16 = 0; target = unsafe { std::mem::transmute([0u8; 2]) }; let _ = target; }
mod custom { pub fn transmute(x: u8) -> u8 { x } }
fn custom(x: u8) { let _ = custom::transmute(x); }
fn typed_lifetime(data: &[u8]) { unsafe { let _: &str = std::mem::transmute::<&[u8], &'_ str>(data); } }
#[allow(clippy::transmute_int_to_bool)]
fn suppressed(x: u8) { unsafe { let _: bool = std::mem::transmute::<u8, bool>(x); } }
#[deny(clippy::transmute_int_to_bool)]
fn escalated(x: u8) { unsafe { let _: bool = std::mem::transmute::<u8, bool>(x); } }
fn lazy(x: u8) { let _ = (x < 2).then(|| unsafe { std::mem::transmute::<u8, std::num::NonZeroU8>(x) }); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
mod custom { pub fn transmute(x: u8) -> u8 { x } }
fn custom(x: u8) { let _ = custom::transmute(x); }
fn typed_lifetime(data: &[u8]) { unsafe { let _: &str = std::mem::transmute::<&[u8], &'_ str>(data); } }
fn main() {}
'''
NAMES = ["clippy::unsound_collection_transmute", "clippy::eager_transmute", "clippy::wrong_transmute", "clippy::useless_transmute", "clippy::missing_transmute_annotations", "clippy::transmute_int_to_non_zero", "clippy::transmute_int_to_bool"]


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    context_source = r'''#![allow(dead_code, unnecessary_transmutes)]
#![warn(clippy::useless_transmute)]
use std::{ffi::c_void, mem::transmute};
struct Borrow<'a>(&'a str);
struct Inner<T>(T);
unsafe fn erase<'a>(s: &'a str, slice: &[u8], word: &u16) {
    let record = Borrow(s);
    let _: &Borrow<'static> = unsafe { transmute(&record) };
    let _: &Inner<&Borrow<'static>> = unsafe { transmute(&Inner(&record)) };
    let _: *const () = unsafe { transmute(&slice) };
    let _: *const c_void = unsafe { transmute(&slice) };
    let _: *const u16 = unsafe { transmute(word) };
}
fn main() {}
'''
    context_names = ['clippy::useless_transmute']
    context_driver = driver(folder, context_source, context_names)
    check(root, context_source, context_names, context_driver)
    original_driver = driver(folder, SOURCE, NAMES)
    clean_driver = driver(folder, CLEAN, NAMES)
    observed_names = {site.lint for site in locations(original_driver)}
    require("one positive for every requested lint", set(NAMES), observed_names)
    denied = [site for site in locations(original_driver) if site.lint == "clippy::transmute_int_to_bool" and site.level == "error"]
    if len(denied) != 1:
        raise ValueError(("deny escalation", denied))
    suppressed_line = SOURCE.splitlines().index("fn suppressed(x: u8) { unsafe { let _: bool = std::mem::transmute::<u8, bool>(x); } }") + 1
    if any(site.line == suppressed_line for site in locations(original_driver)):
        raise ValueError("allow suppression failed")
    original = check(root, SOURCE, NAMES, original_driver)
    changed = check(root, CLEAN, NAMES, clean_driver)
    edits(root, (SOURCE, original), (CLEAN, changed))
    for site, count in sorted(locations(original_driver).items()):
        print(f"{site.lint} {site.path}:{site.line}:{site.column} {site.level} x{count}")
    if locations(clean_driver):
        raise ValueError(("clean negative controls", locations(clean_driver)))
