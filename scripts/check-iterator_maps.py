"""Compare iterator transformation sites and full reports across served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

NAMES = {
    f"clippy::{name}" for name in (
        "filter_map_identity", "flat_map_identity", "map_flatten",
        "unnecessary_filter_map", "unnecessary_find_map", "filter_map_bool_then",
        "map_all_any_identity", "map_clone", "unused_enumerate_index",
    )
}

SOURCE = """\
#![allow(dead_code, unused_must_use, clippy::redundant_closure)]
use std::convert::identity as unchanged;

struct Custom;
impl Custom {
    fn filter_map(self, _: impl Fn(i32) -> Option<i32>) {}
    fn map(self, _: impl Fn(i32) -> Option<i32>) -> Self { self }
    fn flatten(self) {}
}
fn identity(n: Option<i32>) -> Option<i32> { n.filter(|n| *n > 3) }

fn main() {
    [Some(7)].into_iter().filter_map(unchanged);
    [Some(7)].into_iter().filter_map(identity);
    [[7, 8]].into_iter().flat_map(|row| row);
    [[7, 8]].into_iter().flat_map(|row: [i32; 2]| row);
    [7].into_iter().map(|n| [n, n]).flatten();
    Custom.map(Some).flatten();
    Some(8).map(|n| Some(n + 1)).flatten();
    [7].into_iter().filter_map(|n| Some(n + 2));
    [7].into_iter().filter_map(|n| if n > 1 { Some(n + 2) } else { None });
    Custom.filter_map(|n| Some(n + 2));
    let _ = [7].into_iter().find_map(|n| Some(n + 3));
    let _ = [7].into_iter().find_map(|n| if n > 1 { Some(n + 3) } else { None });
    [7].into_iter().filter_map(|n| (n > 0).then(|| n * 2));
    [String::new()].into_iter().filter_map(|s| s.is_empty().then(|| s.len()));
    let _ = [7].into_iter().map(|n| n != 0).all(|ready| ready);
    let _ = [7].into_iter().map(|n| n != 0).any(|ready| !ready);
    [7].iter().map(|n| *n);
    [String::new()].iter().map(|s| s.clone());
    [Box::new(7)].iter().map(|n| **n);
    for (_, n) in [7].into_iter().enumerate() { std::hint::black_box(n); }
    for (index, n) in [7].into_iter().enumerate() { std::hint::black_box((index, n)); }
    [7].into_iter().enumerate().map(|(_, n)| n);
    [7].into_iter().enumerate().filter(|(_, n)| *n > 1);
}

#[allow(clippy::flat_map_identity)]
fn quiet() { [[7]].into_iter().flat_map(|row| row); }

#[deny(clippy::filter_map_identity)]
fn loud() { [Some(7)].into_iter().filter_map(|n| n); }
"""

PINNED = (
    ("filter_map_identity", 13, 27, "warning"),
    ("flat_map_identity", 15, 26, "warning"),
    ("map_flatten", 17, 21, "warning"),
    ("map_flatten", 19, 13, "warning"),
    ("unnecessary_filter_map", 20, 21, "warning"),
    ("unnecessary_find_map", 23, 29, "warning"),
    ("filter_map_bool_then", 25, 21, "warning"),
    ("map_all_any_identity", 27, 29, "warning"),
    ("map_clone", 29, 5, "warning"),
    ("map_clone", 30, 5, "warning"),
    ("unused_enumerate_index", 32, 34, "warning"),
    ("unused_enumerate_index", 34, 20, "warning"),
    ("filter_map_identity", 42, 35, "error"),
)

EDIT = SOURCE.replace(
    "[7].into_iter().map(|n| [n, n]).flatten();",
    "[7].into_iter().flat_map(|n| [n, n]);",
).replace(
    "fn quiet() { [[7]].into_iter().flat_map(|row| row); }",
    "fn quiet() { [7].into_iter().filter_map(|n| Some(n + 5)); }",
)


def pinned_sites(reference):
    return Counter(
        (site.lint.removeprefix("clippy::"), site.line, site.column, site.level)
        for site in locations(reference).elements()
    )


def main():
    with TemporaryDirectory(prefix="whippy-iterator-maps-") as directory:
        directory = Path(directory)
        reference = driver(directory, SOURCE, NAMES)
        original = pinned_sites(reference)
        if original != Counter(PINNED):
            raise ValueError(("unexpected original driver sites", original))
        edited_reference = driver(directory, EDIT, NAMES)
        edited = original.copy()
        edited["map_flatten", 17, 21, "warning"] -= 1
        edited["unnecessary_filter_map", 39, 30, "warning"] += 1
        if pinned_sites(edited_reference) != edited:
            raise ValueError(("unexpected edited driver sites", pinned_sites(edited_reference)))
        root = package(directory)
        initial_report = check(root, SOURCE, NAMES, reference)
        edited_report = check(root, EDIT, NAMES, edited_reference)
        edits(root, (SOURCE, initial_report), (EDIT, edited_report))
        print(f"Iterator transformation controls matched {original.total()} original and "
              f"{edited.total()} edited sites, including the served reversal")


if __name__ == "__main__":
    main()
