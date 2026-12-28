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
fn controls(value: Option<u8>, result: Result<u8, u8>, other: Option<u8>, ready: bool) {
    let _ = value.unwrap_or_else(|| 7);
    let _ = value.map_or(false, |item| item == 7);
    let _ = ready.then_some(1).unwrap_or(0);
    let _ = Some(Box::new(1)).as_ref().map(|item| &**item);
    let _ = value.expect(message());
    let _ = value.map_or_else(|| 0, |item| item);
    let _ = result.map_or_else(|error| error, |item| item);
    let _ = other.as_ref().map_or(&[][..], std::slice::from_ref);
    let _ = value.and_then(|left| other.map(|right| (left, right)));
    let _ = value.unwrap_or_else(make);
}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    present = {site.lint for site in locations(expected)}
    require("pinned positive controls", set(NAMES), present)
    clean = check(root, SOURCE, NAMES, expected)
    changed = SOURCE.replace("value.unwrap_or_else(|| 7)", "value.unwrap_or(7)")
    changed = changed.replace("value.map_or(false, |item| item == 7)", "value.is_some_and(|item| item == 7)")
    changed = changed.replace("ready.then_some(1).unwrap_or(0)", "if ready { 1 } else { 0 }")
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
