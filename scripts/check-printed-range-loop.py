"""Compare printed range-loop indexes with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import Finding, check, driver, edits, locations, package

LINT = "clippy::needless_range_loop"
SOURCE = """#![warn(clippy::needless_range_loop)]
#![allow(dead_code)]

fn main() {
    let values = [10, 20, 30, 40];
    let bound = [0; 4];
    for index in 1..values.len() { // loop
        println!("{} {}", values[index], index);
    }
    for index in 0..bound.len() { // loop
        println!("{} {}", values[index], index);
    }
    for index in 1..4 { // loop
        println!("{} {}", values[index], index);
    }
    for index in 0..values.len() {
        let _ = values[index];
        println!("{}", bound[index]);
    }
    for index in 0..values.len() { // loop
        let _ = values[index];
        println!("{}", values[index]);
    }
    for index in 0..values.len() { // loop
        let _ = values[index];
    }
    for index in 0..values.len() {
        let index = 2;
        println!("{}", values[index]);
    }
    for index in 0..values.len() {
        println!("{} {}", values[index], bound[index]);
    }
    for index in 0..values.len() {
        println!("{}", values[index + 1]);
    }
    for index in 0..values.len() {
        println!("{}", index);
    }
    for index in 0..values.len() {
        println!("{:?} {}", values, values[index]);
    }
}
"""


def expected(root, source):
    result = driver(root, source, {LINT})
    marked = Counter(
        Finding(LINT, "main.rs", number, line.index(" in ") + 5, "warning")
        for number, line in enumerate(source.splitlines(), 1)
        if line.endswith("// loop")
    )
    require("pinned printed range-loop sites, levels and multiplicities", marked,
            locations(result))
    return result


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        changed = SOURCE.replace(
            'for index in 1..values.len() { // loop',
            'for index in 1..values.len() { // quiet', 1)
        changed = changed.replace(
            'println!("{} {}", values[index], index);',
            'println!("{} {}", values[index], bound[index]);', 1)
        baseline = expected(folder, SOURCE)
        replacement = expected(folder, changed)
        for clippy in (False, True):
            clean = check(root, SOURCE, {LINT}, baseline, messages=True, clippy=clippy)
            edited = check(root, changed, {LINT}, replacement, messages=True, clippy=clippy)
            edits(root, (SOURCE, clean), (changed, edited), clippy=clippy)


if __name__ == "__main__":
    main()
