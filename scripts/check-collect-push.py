"""Check multipart collection edits and native push_front ordering."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, package, require

LINT = "clippy::needless_collect"
SOURCE = """#![warn(clippy::needless_collect)]
use std::collections::{LinkedList, VecDeque, BinaryHeap};
fn one(it: impl Iterator<Item=i32>) -> Vec<i32> {
    let mut items = it.collect::<Vec<_>>();
    items.push(7);
    items.into_iter().map(|x| x+1).collect()
}
fn front(it: impl Iterator<Item=i32>) -> VecDeque<i32> {
    let mut values = it.collect::<VecDeque<_>>();
    values.push_front(1);
    values.push_front(2);
    values.into_iter().map(|x| x+1).collect()
}
fn mixed(it: impl Iterator<Item=i32>, other: Vec<i32>) -> LinkedList<i32> {
    let mut list = it.collect::<LinkedList<_>>();
    list.push_front(3);
    list.push_back(4);
    list.extend(other);
    list.into_iter().map(|x| x+1).collect()
}
fn heap(it: impl Iterator<Item=i32>) -> BinaryHeap<i32> {
    let mut h = it.collect::<BinaryHeap<_>>();
    h.push(3);
    h.into_iter().map(|x| x+1).collect()
}
fn main() {}
fn read(it: impl Iterator<Item=i32>) -> Vec<i32> {
    let mut v = it.collect::<Vec<_>>();
    let _ = v.len();
    v.push(4);
    v.into_iter().collect()
}
fn unused(it: impl Iterator<Item=i32>) {
    let mut v = it.collect::<Vec<_>>();
    v.push(4);
}
#[allow(clippy::needless_collect)]
fn quiet(it: impl Iterator<Item=i32>) -> Vec<i32> {
    let mut v = it.collect::<Vec<_>>();
    v.push(4);
    v.into_iter().collect()
}
"""


def compare(folder, root, source, lines, clippy):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, source, {LINT}, ordered_ranges=spans, suggestions=fixes)
    require("primary lines", Counter(lines), Counter(site.line for site, _ in expected.elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=clippy)
    found, primary = Counter(), Counter()
    for row in report["diagnostics"]:
        if row["code"] != LINT:
            continue
        primary[row["line"], tuple(
            (span["path"], span["line"], span["column"], span["end_line"], span["end_column"])
            for span in row["primary_spans"]
        )] += 1
        for group in scan_groups(row, lambda path: path):
            found[row["line"], group] += 1
    require("spans", Counter((site.line, group) for site, group in spans.elements()), primary)
    require("one fix per hit", Counter(lines), Counter(site.line for site, _ in fixes.elements()))
    wanted = Counter()
    for site, group in fixes.elements():
        require("parts", {4: 3, 9: 4, 15: 5}[site.line], len(group))
        require("review", {"MaybeIncorrect"}, {part[-1] for part in group})
        if not clippy and site.line == 9:
            group = tuple((*part[:-2], part[-2].replace("[1, 2]", "[2, 1]"), part[-1]) for part in group)
            require("front order", True, any(part[-2] == "[2, 1].into_iter().chain(it)" for part in group))
        wanted[site.line, group] += 1
    require("exact groups", wanted, found)
    return report


if __name__ == "__main__":
    for profile in (False, True):
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder)
            default = SOURCE.replace(f"#![warn({LINT})]", "")
            active = compare(folder, root, SOURCE, (4, 9, 15), profile)
            silent = compare(folder, root, default, (), profile)
            edits(root, (SOURCE, active), (default, silent), clippy=profile)
