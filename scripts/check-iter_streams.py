"""Compare the nine iterator consumer checks with original Clippy controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = {f"clippy::{name}" for name in (
    "infinite_iter", "iter_kv_map", "unnecessary_fold", "iter_count",
    "iter_overeager_cloned", "manual_find_map", "iter_out_of_bounds",
    "search_is_some", "map_identity",
)}

SOURCE = r"""#![allow(dead_code, unused_must_use, clippy::redundant_closure)]
#![warn(clippy::infinite_iter, clippy::iter_kv_map, clippy::unnecessary_fold,
    clippy::iter_count, clippy::iter_overeager_cloned, clippy::manual_find_map,
    clippy::iter_out_of_bounds, clippy::search_is_some, clippy::map_identity)]
use std::collections::HashMap;
fn run(map: HashMap<i32, String>, values: Vec<i32>, custom: Custom) {
    let _ = std::iter::repeat(1).count();
    let _ = map.iter().map(|(_, value)| value).collect::<Vec<_>>();
    let _ = values.iter().fold(0, |total, item| total + item);
    let _ = values.iter().count();
    let _ = map.values().cloned().take(1);
    let _ = [Some(1)].into_iter().find(|item| item.is_some()).map(|item| item.unwrap());
    let _ = [1, 2].iter().skip(3);
    let _ = values.iter().find(|item| **item > 0).is_some();
    let _ = values.iter().map(|item| item);
    let _ = custom.iter().count();
}
#[allow(clippy::map_identity)]
fn suppressed(values: Vec<i32>) { let _ = values.iter().map(|item| item); }
#[deny(clippy::iter_count)]
fn escalated(values: &Vec<i32>) { let _ = values.iter().count(); }
struct Custom;
impl Custom { fn iter(&self) -> CustomIter { CustomIter } }
struct CustomIter;
impl Iterator for CustomIter { type Item = i32; fn next(&mut self) -> Option<i32> { None } }
fn main() {}
"""

EDIT = SOURCE.replace("values.iter().map(|item| item)", "values.iter()")


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = driver(folder, SOURCE, NAMES)
        changed = driver(folder, EDIT, NAMES)
        original_locations = locations(original)
        edited_locations = locations(changed)
        require("all nine positive controls", Counter({name: 1 for name in NAMES}),
                Counter({site.lint: 1 for site in original_locations}))
        require("edited map identity removed", Counter(),
                Counter({site: count for site, count in edited_locations.items()
                         if site.lint == "clippy::map_identity"}))
        reports = [(text, check(root, text, NAMES, reference))
                   for text, reference in ((SOURCE, original), (EDIT, changed))]
        edits(root, *reports)
        print(f"matched {original_locations.total()} pinned iterator findings and served edit reversal")


if __name__ == "__main__":
    main()
