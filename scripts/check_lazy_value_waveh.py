"""Compare simple path and field lazy fallback controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_lazy_evaluations"
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unnecessary_lazy_evaluations)]
struct Holder { field: u8 }
struct DropValue;
impl Drop for DropValue { fn drop(&mut self) {} }
struct Custom;
impl Custom {
    fn unwrap_or_else(&self, fallback: impl FnOnce() -> u8) -> u8 { fallback() }
}
fn build_holder() -> Holder { Holder { field: 1 } }
fn build() -> u8 { 1 }
fn controls(value: Option<u8>, result: Result<u8, u8>, named: u8,
    holder: Holder, items: [Holder; 1], dropped: Option<DropValue>, custom: Custom) {
    let _ = value.unwrap_or_else(|| named);
    let _ = value.unwrap_or_else(|| holder.field);
    let _: Result<u8, u8> = value.ok_or_else(|| named);
    let _: Result<u8, u8> = value.ok_or_else(|| holder.field);
    let _ = result.unwrap_or_else(|_| named);
    let _ = result.unwrap_or_else(|_| holder.field);
    let _ = value.unwrap_or_else(|| build());
    let _ = dropped.unwrap_or_else(|| DropValue);
    let _ = result.unwrap_or_else(|error| error);
    let _ = custom.unwrap_or_else(|| named);
    let _ = value.unwrap_or_else(|| build_holder().field);
    let _ = value.unwrap_or_else(|| items[0].field);
}
fn main() {}
'''

PATH_AND_FIELD_LINES = [14, 15, 16, 17, 18, 19]

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, [LINT])
    expected_sites = Counter(site for site in locations(expected)
                             if site.line in PATH_AND_FIELD_LINES)
    if len(expected_sites) != len(PATH_AND_FIELD_LINES):
        raise ValueError(("pinned path and field controls", expected_sites))
    if any(site.line not in PATH_AND_FIELD_LINES for site in locations(expected)):
        raise ValueError(("unexpected pinned diagnostic", locations(expected)))
    check(root, SOURCE, [LINT], expected)
    check(root, SOURCE, [LINT], expected, clippy=True)
    changed = SOURCE.replace("value.unwrap_or_else(|| named)", "value.unwrap_or_else(|| 9)")
    edits(root, (SOURCE, check(root, SOURCE, [LINT], expected)),
          (changed, check(root, changed, [LINT], driver(folder, changed, [LINT]))))
    edits(root, (SOURCE, check(root, SOURCE, [LINT], expected, clippy=True)),
          (changed, check(root, changed, [LINT], driver(folder, changed, [LINT]), clippy=True)),
          clippy=True)
    print("six plain-place sites matched pinned Clippy; call, indexed, Drop, custom-method, and used-parameter controls stayed clean")
