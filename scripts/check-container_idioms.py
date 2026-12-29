"""Check collection idioms against original pinned-driver controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::unnecessary_sort_by",
    "clippy::map_entry",
    "clippy::field_reassign_with_default",
    "clippy::for_kv_map",
    "clippy::iter_cloned_collect",
    "clippy::manual_clear",
    "clippy::manual_slice_fill",
    "clippy::redundant_slicing",
    "clippy::single_range_in_vec_init",
]

SOURCE = r"""#![allow(dead_code)]
#![warn(clippy::unnecessary_sort_by, clippy::map_entry,
    clippy::field_reassign_with_default, clippy::for_kv_map,
    clippy::iter_cloned_collect, clippy::manual_clear,
    clippy::manual_slice_fill, clippy::redundant_slicing,
    clippy::single_range_in_vec_init)]
use std::collections::HashMap;
#[derive(Default)]
struct Settings { count: usize, enabled: bool }
fn examples(mut values: Vec<i32>, mut map: HashMap<i32, i32>, slice: &mut [u8]) {
    values.sort_by(|left, right| left.cmp(right));
    let key = 1;
    if !map.contains_key(&key) { map.insert(key, 2); }
    let mut settings: Settings = Default::default();
    settings.count = 3;
    for (_key, value) in &map { let _ = value; }
    let _copy: Vec<_> = values.iter().cloned().collect();
    values.truncate(0);
    for index in 0..slice.len() { slice[index] = 0; }
    let view: &[i32] = &values;
    let _whole = &view[..];
    let _range = vec![0..3];
}
fn fill(slice: &mut [u8; 4]) { for slot in slice { *slot = 0; } }

// Plausible false positives: same spelling on unrelated types or intent.
struct Lookalike;
impl Lookalike {
    fn sort_by<F>(&mut self, _compare: F) {}
    fn truncate(&mut self, _length: usize) {}
}
struct Cache(HashMap<i32, i32>);
impl Cache {
    fn contains_key(&self, key: &i32) -> bool { self.0.contains_key(key) }
    fn insert(&mut self, key: i32, value: i32) { self.0.insert(key, value); }
}
fn quiet(mut cache: Cache, mut lookalike: Lookalike, ranges: Vec<std::ops::Range<i32>>) {
    if !cache.contains_key(&1) { cache.insert(1, 2); }
    lookalike.truncate(0);
    let mut settings: Settings = Default::default();
    let pause = 0;
    settings.count = pause;
    let map: HashMap<i32, i32> = HashMap::new();
    for (key, value) in &map { let _ = (key, value); }
    let _references: Vec<_> = map.keys().collect();
    let _whole = &ranges[..];
    let _several = vec![0..3, 3..5];
    let _ = ranges;
}
fn next_value() -> u8 { 0 }
fn standard_ranges() {
    let _ = std::vec![10..];
    let _ = vec![0..3,];
    let _ = vec![".."];
    let _ = vec![0..3; 2];
}
mod local_macro {
    macro_rules! vec { ($range:expr) => { Vec::from([$range, 1..2]) } }
    pub fn quiet() { let _ = vec![0..3]; }
}
fn side_effecting_fill(slice: &mut [u8; 4]) {
    for slot in slice { *slot = next_value(); }
}

#[allow(clippy::manual_clear)]
fn allowed(mut values: Vec<i32>) { values.truncate(0); }
#[deny(clippy::manual_clear)]
fn denied(mut values: Vec<i32>) { values.truncate(0); }
fn main() {}
"""


def controls(changed):
    text = SOURCE
    expected = Counter()
    if not changed:
        # Driver observations are asserted below before they are used as a local oracle.
        return text, expected
    replacements = {
        "values.sort_by(|left, right| left.cmp(right));": "values.sort();",
        "if !map.contains_key(&key) { map.insert(key, 2); }": "map.insert(key, 2);",
        "settings.count = 3;": "settings.enabled = true;",
        "for (_key, value) in &map { let _ = value; }": "for value in map.values() { let _ = value; }",
        "let _copy: Vec<_> = values.iter().cloned().collect();": "let _copy = values.clone();",
        "values.truncate(0);": "values.clear();",
        "for index in 0..slice.len() { slice[index] = 0; }": "slice.fill(0);",
        "let _whole = &values[..];": "let _whole = &values;",
        "let _range = vec![0..3];": "let _range = (0..3).collect::<Vec<_>>();",
    }
    for original, replacement in replacements.items():
        text = text.replace(original, replacement, 1)
    return text, expected


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    context_source = r'''#![warn(clippy::redundant_slicing)]
fn main() {
    let data = &mut [1, 2, 3][..];
    let _ = &data[..];
    let same: &[i32] = &*data;
    let _ = &same[..];
}
'''
    context_names = ['clippy::redundant_slicing']
    context_driver = driver(folder, context_source, context_names)
    check(root, context_source, context_names, context_driver)
    original, _ = controls(False)
    reference = driver(folder, original, NAMES)
    observed = locations(reference)
    for name in NAMES:
        count = sum(amount for site, amount in observed.items() if site.lint == name)
        require(f"pinned driver positive {name}", True, count > 0)
    lines = original.splitlines()
    allowed_line = next(i for i, line in enumerate(lines, 1) if line.startswith("fn allowed"))
    denied_line = next(i for i, line in enumerate(lines, 1) if line.startswith("fn denied"))
    manual_sites = Counter({site: count for site, count in observed.items()
                            if site.lint == "clippy::manual_clear"})
    require("allow suppresses manual_clear", True,
            all(site.line != allowed_line for site in manual_sites))
    require("deny escalates manual_clear", True,
            any(site.line == denied_line and site.level == "error" for site in manual_sites))
    changed, _ = controls(True)
    changed_reference = driver(folder, changed, NAMES)
    reports = [
        (original, check(root, original, NAMES, reference)),
        (changed, check(root, changed, NAMES, changed_reference)),
    ]
    edits(root, *reports)
    print("nine collection checks matched original controls and served edit reversal")



# Map components may be consumed exclusively through a macro.
MAP_USES = r'''#![allow(dead_code, unused_variables)]
#![warn(clippy::for_kv_map)]
use std::collections::BTreeMap;
fn inspect(map: &BTreeMap<u8, u8>, pairs: &[(u8, u8)]) {
    for (_, value) in map { let _ = value; }
    for (key, _value) in map { let _ = key; }
    for (_key, value) in map { let _ = value; }
    for (key, value) in map { println!("{}", key); let _ = value; }
    for (_key, value) in map { println!("{}", _key); let _ = value; }
    for (key, _value) in map { println!("{_value}"); let _ = key; }
    for (key, value) in map { let _ = key; }
    for (key, _) in pairs { let _ = key; }
}
fn main() {}
'''
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    names = ["clippy::for_kv_map"]
    sample = MAP_USES
    expected = driver(folder, sample, names)
    require("positive lines for map_uses", [5, 6, 7],
            sorted(site.line for site in locations(expected).elements()))
    for profile in (False, True):
        check(root, sample, names, expected, clippy=profile)
    print("map_uses matched in both profiles")
