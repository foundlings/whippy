"""Compare fallback and Option rules with original Clippy controls."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::unnecessary_lazy_evaluations", "clippy::unnecessary_map_or",
    "clippy::obfuscated_if_else", "clippy::option_as_ref_deref",
    "clippy::expect_fun_call", "clippy::unnecessary_option_map_or_else",
    "clippy::unnecessary_result_map_or_else", "clippy::manual_option_as_slice",
    "clippy::manual_option_zip",
]
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unnecessary_lazy_evaluations, clippy::unnecessary_map_or,
    clippy::obfuscated_if_else, clippy::option_as_ref_deref, clippy::expect_fun_call,
    clippy::unnecessary_option_map_or_else, clippy::unnecessary_result_map_or_else,
    clippy::manual_option_as_slice, clippy::manual_option_zip)]
fn make() -> u8 { 1 }
fn message() -> &'static str { "missing" }
fn controls(value: Option<u8>, result: Result<u8, u8>, other: Option<u8>) {
    let _ = value.unwrap_or_else(|| 7);
    let _ = value.map_or(false, |item| item == 7);
    let _ = true.then_some(1).unwrap_or(0);
    let _ = Some(Box::new(1)).as_ref().map(|item| &**item);
    let _ = value.expect(message());
    let _ = value.map_or_else(|| 0, |item| item);
    let _ = result.map_or_else(|error| error, |item| item);
    let _ = other.as_ref().map_or(&[][..], std::slice::from_ref);
    let _ = value.and_then(|left| other.map(|right| (left, right)));
    let _ = value.unwrap_or_else(make);
}
fn main() {}
#[allow(clippy::unnecessary_lazy_evaluations)]
fn allowed_lazy(value: Option<u8>) { let _ = value.unwrap_or_else(|| 7); }
#[deny(clippy::unnecessary_lazy_evaluations)]
fn denied_lazy(value: Option<u8>) { let _ = value.unwrap_or_else(|| 7); }
#[allow(clippy::unnecessary_map_or)]
fn allowed_map_or() { let _ = Some(5).map_or(false, |item| item == 5); }
#[deny(clippy::unnecessary_map_or)]
fn denied_map_or() { let _ = Some(5).map_or(false, |item| item == 5); }
#[allow(clippy::obfuscated_if_else)]
fn allowed_obfuscated() { let _ = true.then_some(1).unwrap_or(0); }
#[deny(clippy::obfuscated_if_else)]
fn denied_obfuscated() { let _ = true.then_some(1).unwrap_or(0); }
#[allow(clippy::option_as_ref_deref)]
fn allowed_as_ref_deref() { let _ = Some(Box::new(1)).as_ref().map(|item| &**item); }
#[deny(clippy::option_as_ref_deref)]
fn denied_as_ref_deref() { let _ = Some(Box::new(1)).as_ref().map(|item| &**item); }
#[allow(clippy::expect_fun_call)]
fn allowed_expect() { let _ = Some(1).expect(message()); }
#[deny(clippy::expect_fun_call)]
fn denied_expect() { let _ = Some(1).expect(message()); }
#[allow(clippy::unnecessary_option_map_or_else)]
fn allowed_option_identity() { let _ = Some(1).map_or_else(|| 0, |item| item); }
#[deny(clippy::unnecessary_option_map_or_else)]
fn denied_option_identity() { let _ = Some(1).map_or_else(|| 0, |item| item); }
#[allow(clippy::unnecessary_result_map_or_else)]
fn allowed_result_identity() { let _ = Result::<u8, u8>::Ok(1).map_or_else(|error| error, |item| item); }
#[deny(clippy::unnecessary_result_map_or_else)]
fn denied_result_identity() { let _ = Result::<u8, u8>::Ok(1).map_or_else(|error| error, |item| item); }
#[allow(clippy::manual_option_as_slice)]
fn allowed_as_slice() { let _ = Some(1).as_ref().map_or(&[][..], std::slice::from_ref); }
#[deny(clippy::manual_option_as_slice)]
fn denied_as_slice() { let _ = Some(1).as_ref().map_or(&[][..], std::slice::from_ref); }
#[allow(clippy::manual_option_zip)]
fn allowed_zip(left: Option<u8>, right: Option<u8>) { let _ = left.and_then(|left| right.map(|right| (left, right))); }
#[deny(clippy::manual_option_zip)]
fn denied_zip(left: Option<u8>, right: Option<u8>) { let _ = left.and_then(|left| right.map(|right| (left, right))); }
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    context_source = r'''#![allow(dead_code)]
#![warn(clippy::unnecessary_lazy_evaluations, clippy::map_unwrap_or)]
fn calls(v: Option<u32>, r: Result<u32, ()>) {
    let _ = v.map(|n| n + 1).unwrap_or_else(|| 0);
    let _ = r.map(|n| n + 1).unwrap_or_else(|_| 0);
    let _ = v.unwrap_or_else(|| 0);
}
fn main() {}
'''
    context_names = ['clippy::unnecessary_lazy_evaluations']
    context_driver = driver(folder, context_source, context_names)
    check(root, context_source, context_names, context_driver)
    expected = driver(folder, SOURCE, NAMES)
    present = {site.lint for site in locations(expected)}
    require("pinned positive controls", set(NAMES), present)
    clean = check(root, SOURCE, NAMES, expected)
    changed = SOURCE.replace("value.unwrap_or_else(|| 7)", "value.unwrap_or(7)")
    changed = changed.replace("value.map_or(false, |item| item == 7)", "value.is_some_and(|item| item == 7)")
    changed = changed.replace("true.then_some(1).unwrap_or(0)", "if true { 1 } else { 0 }")
    changed = changed.replace("Some(Box::new(1)).as_ref().map(|item| &**item)", "Some(Box::new(1)).as_deref()")
    changed = changed.replace("value.expect(message())", "value.expect(\"missing\")")
    changed = changed.replace("value.map_or_else(|| 0, |item| item)", "value.map_or(0, |item| item + 1)")
    changed = changed.replace("result.map_or_else(|error| error, |item| item)", "result.unwrap_or(0)")
    changed = changed.replace("other.as_ref().map_or(&[][..], std::slice::from_ref)", "other.as_slice()")
    changed = changed.replace("value.and_then(|left| other.map(|right| (left, right)))", "value.zip(other)")
    changed = changed.replace("value.unwrap_or_else(make)", "value.unwrap_or(7)")
    edited_expected = driver(folder, changed, NAMES)
    edited = check(root, changed, NAMES, edited_expected)
    edits(root, (SOURCE, clean), (changed, edited))
    print("all nine fallback and Option controls matched")
