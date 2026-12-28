"""Compare conservative written iterator checks with original Clippy controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::manual_pop_if",
    "clippy::manual_retain",
    "clippy::manual_memcpy",
    "clippy::needless_range_loop",
    "clippy::into_iter_on_ref",
    "clippy::explicit_counter_loop",
    "clippy::manual_filter_map",
    "clippy::manual_find",
    "clippy::manual_contains",
]
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::manual_pop_if, clippy::manual_retain, clippy::manual_memcpy,
    clippy::needless_range_loop, clippy::into_iter_on_ref, clippy::explicit_counter_loop,
    clippy::manual_filter_map, clippy::manual_find, clippy::manual_contains)]
fn pop_if(mut values: Vec<i32>) { if values.last().is_some_and(|x| *x > 0) { values.pop().unwrap(); } }
fn retain(mut values: Vec<i32>) -> Vec<i32> { values = values.into_iter().filter(|x| *x > 0).collect(); values }
fn memcpy(src: &[i32], dst: &mut [i32]) { for i in 0..src.len() { dst[i] = src[i]; } }
fn range(values: &[i32]) { for i in 0..values.len() { let _ = values[i]; } }
fn into_ref(values: Vec<i32>) { let _ = (&values).into_iter().count(); }
fn counter(values: &[i32]) { let mut i = 0; for _ in values { i += 1; } }
fn maybe(x: i32) -> Option<i32> { Some(x) }
fn filter_map(values: &[i32]) -> Vec<i32> { values.iter().filter(|x| maybe(**x).is_some()).map(|x| maybe(*x).unwrap()).collect() }
fn find(values: &[i32]) -> Option<&i32> { for x in values { if *x > 0 { return Some(x); } } None }
fn contains(values: &[i32], needle: i32) -> bool { values.iter().any(|x| *x == needle) }
#[allow(clippy::manual_contains)]
fn quiet_contains(values: &[i32], needle: i32) -> bool { values.iter().any(|x| *x == needle) }
fn quiet(values: &[i32]) { for value in values { let _ = value; } }
fn near_misses(mut values: Vec<i32>, mut other: Vec<i32>, src: &[i32], dst: &mut [i32], needle: i32) -> Option<i32> {
    if values.last().is_some_and(|x| *x > 0) { other.pop().unwrap(); }
    values = other.into_iter().filter(|x| *x > 0).collect();
    for i in 1..src.len() { dst[i] += src[i]; }
    for i in 0..src.len() { let _ = src.get(i); }
    let _ = values.into_iter().count();
    let mut count = 0;
    for value in src { if *value > 0 { count += 1; } }
    let _ = count;
    let _ = src.iter().filter(|x| **x > 0).map(|x| other_value(*x)).collect::<Vec<_>>();
    for value in src { if *value > 0 { return Some(needle); } }
    let _ = src.iter().any(|x| *x > needle);
    None
}
fn other_value(value: i32) -> i32 { value }
fn main() {}
'''

CHANGED = SOURCE.replace(
    "values.iter().any(|x| *x == needle)", "values.contains(&needle)", 1
)
LEVELS = r'''#![allow(dead_code)]
#[allow(clippy::manual_contains)]
fn allowed(values: &[i32], needle: i32) -> bool { values.iter().any(|x| *x == needle) }
#[deny(clippy::manual_contains)]
fn denied(values: &[i32], needle: i32) -> bool { values.iter().any(|x| *x == needle) }
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    context_source = r'''#![allow(dead_code)]
#![warn(clippy::into_iter_on_ref, clippy::explicit_into_iter_loop)]
fn inspect<T>(items: &T) where for<'a> &'a T: IntoIterator<Item = &'a String> {
    for _ in items.into_iter() {}
}
fn concrete(items: &[u8]) {
    for _ in items.into_iter() {}
}
fn main() {}
'''
    context_names = ['clippy::into_iter_on_ref']
    context_driver = driver(folder, context_source, context_names)
    check(root, context_source, context_names, context_driver)
    mapping_source = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_filter_map)]
struct Row { label: Option<String>, fallback: Option<String> }
fn wrap<T>(item: T) -> Option<T> { Some(item) }
fn borrow<T>(item: T) -> T { item }
fn standard(options: Vec<Option<u8>>, results: Vec<Result<u8, ()>>) {
    let _ = options.into_iter().filter(|v| v.is_some()).map(|v| v.unwrap());
    let _ = results.into_iter().filter(|r| r.is_ok()).map(|item| item.unwrap());
}
fn nested(rows: &[Row]) {
    let _ = (1..5).filter(|&x| wrap(borrow(x)).is_some()).map(|y| wrap(borrow(y)).unwrap());
    let _ = rows.iter().filter(|r| r.label.is_some()).map(|r| r.label.as_ref().unwrap());
    let _ = rows.iter().filter(|r| r.label.is_some()).map(|r| r.fallback.as_ref().unwrap());
}
struct Similar(u32);
impl Similar {
    fn is_some(&self) -> bool { true }
    fn unwrap(self) -> u32 { self.0 }
}
fn mimic(x: u32) -> Similar { Similar(x) }
fn distinct(items: &[u32]) {
    let _ = items.iter().filter(|x| mimic(**x).is_some()).map(|x| mimic(*x).unwrap());
    let _ = items.iter().filter(|x| wrap(x).is_some()).map(|x| wrap(x).unwrap());
}
fn main() {}
'''
    mapping_names = ['clippy::manual_filter_map']
    mapping_driver = driver(folder, mapping_source, mapping_names)
    check(root, mapping_source, mapping_names, mapping_driver)
    guard_source = r'''#![allow(dead_code)]
#![warn(clippy::manual_find)]
fn last_return(v: Vec<u32>) -> Option<u32> {
    for n in v { if n > 5 { return Some(n); } }
    return None;
}
fn parts(v: Vec<(u32, String)>) -> Option<u32> {
    for (id, mut label) in v { if id > 5 && !label.as_mut_str().is_empty() { return Some(id); } }
    None
}
fn bound(v: Vec<[u16; 2]>) -> Option<[u16; 2]> {
    for a @ [first, ..] in v { if first > 5 { return Some(a); } }
    None
}
fn main() {}
'''
    guard_names = ['clippy::manual_find']
    guard_driver = driver(folder, guard_source, guard_names)
    check(root, guard_source, guard_names, guard_driver)
    reference = driver(folder, SOURCE, NAMES, paired_primary=("clippy::manual_pop_if", Counter()))
    found = locations(reference)
    require("original driver emits one site per assigned lint", 9, len(found))
    print("original driver lint counts:", sorted((name, sum(site.lint == name for site in found)) for name in NAMES))
    report = check(root, SOURCE, NAMES, reference)
    changed_reference = driver(folder, CHANGED, NAMES, paired_primary=("clippy::manual_pop_if", Counter()))
    changed_report = check(root, CHANGED, NAMES, changed_reference)
    edits(root, (SOURCE, report), (CHANGED, changed_report))
    level_reference = driver(folder, LEVELS, ["clippy::manual_contains"])
    check(root, LEVELS, ["clippy::manual_contains"], level_reference)
    require("allow suppresses and deny escalates", ["error"], sorted(site.level for site in locations(level_reference)))
    print("original driver locations:", sorted((s.lint, s.line, s.column, s.level, count) for s, count in found.items()))
    baseline = Counter(
        (item["code"], item["line"], item["column"], item["severity"])
        for item in report["diagnostics"] if item["code"] in NAMES
    )
    require("baseline Whippy locations", Counter({
        (site.lint, site.line, site.column, site.level): count for site, count in found.items()
    }), baseline)
    print("all nine iterator controls matched through edited and reversed scans")



# Only the filter feeding collect can justify a retain rewrite.
FILTER_CHAIN = r'''#![allow(dead_code, unused_assignments)]
#![warn(clippy::manual_retain)]
fn inspect(mut data: Vec<u8>, other: Vec<u8>) {
    data = data.into_iter().filter(|x| *x != 0).collect();
    data = data . into_iter () . filter (|x| *x != 0) . collect ();
    data = other.into_iter().filter(|x| *x != 0).collect();
    data = data.into_iter().flat_map(|x| (0..x).filter(|y| *y > 0)).collect();
    data = data.into_iter().filter(|x| *x != 0).map(|x| x + 1).collect();
}
struct Lookalike;
impl Lookalike {
    fn into_iter(self) -> Self { self }
    fn filter(self, _: fn(u8) -> bool) -> Self { self }
    fn collect(self) -> Self { self }
}
fn custom(mut data: Lookalike) {
    data = data.into_iter().filter(|x| x > 0).collect();
}
fn borrowed(mut data: Vec<u8>, other: Vec<u8>, mut text: String) {
    data = data.iter().filter(|&x| *x != 1).copied().collect();
    data = data.iter().filter(|&&x| x != 2).cloned().collect();
    text = text.chars().filter(|&ch| ch != ' ').to_owned().collect();
    data = data.iter().filter(|x| **x != 3).cloned().collect();
    data = other.iter().filter(|&x| *x != 4).copied().collect();
    data = data.iter().filter(|&x| *x != 5).copied().collect::<Vec<u8>>();
    text = text.chars().filter(|ch| *ch != '-').to_owned().collect();
}
#[clippy::msrv = "1.25"]
fn old(mut text: String) {
    text = text.chars().filter(|&ch| ch != ' ').to_owned().collect();
}
impl Lookalike {
    fn iter(self) -> MockIterator { MockIterator }
}
struct MockIterator;
impl MockIterator {
    fn filter(self, _: fn(&u8) -> bool) -> Lookalike { Lookalike }
}
impl Lookalike {
    fn copied(self) -> Self { self }
}
fn also_custom(mut data: Lookalike) {
    data = data.iter().filter(|&x| x > 0).copied().collect();
}
fn main() {}
'''
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    names = ["clippy::manual_retain"]
    sample = FILTER_CHAIN
    expected = driver(folder, sample, names)
    require("positive lines for filter_chain", [4, 5, 20, 21, 22],
            sorted(site.line for site in locations(expected).elements()))
    for profile in (False, True):
        check(root, sample, names, expected, clippy=profile)
    print("filter_chain matched in both profiles")
