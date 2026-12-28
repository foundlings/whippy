"""Check direct loop and range controls against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = """#![warn(clippy::range_plus_one, clippy::range_minus_one)]
#![deny(clippy::manual_range_patterns)]
fn main() {
    let number = std::hint::black_box(4u32);
    match number {
        6 | 4 | 5 => (),
        2 | 7 | 9 => (),
        _ => (),
    }
    match number {
        10..13 | 13 => (),
        20..=22 | 23 => (),
        30..=32 | 34 => (),
        _ => (),
    }
    for outer in [number] {
        for inner in &[outer] {
            std::hint::black_box(inner);
        }
        for _ in [0, 1] {}
    }
    for _ in [number] { if number > 0 { break; } }
    let _ = '0'..'9';
    let _ = 'A'..='Z';
    let _ = match b'j' {
        b'a'..b'z' => true,
        _ => false,
    };
    for _ in 9..4 {}
    for _ in 5..5 {}
    for _ in 5..=5 {}
    for _ in number..2 {}
    let _ = 8..=2;
    for _ in 0..number + 1 {}
    for _ in 0..1 + number {}
    for _ in 0..=(number - 1) {}
    for _ in 0..number + 2 {}
    for _ in 0..number - 1 {}
    let _ = 0..number + 1;
}
#[allow(clippy::manual_range_patterns, clippy::single_element_loop,
        clippy::almost_complete_range, clippy::reversed_empty_ranges,
        clippy::range_plus_one, clippy::range_minus_one)]
fn suppressed(number: u32) {
    match number { 1 | 2 | 3 => (), _ => () }
    for value in [number] { std::hint::black_box(value); }
    let _ = 'a'..'z';
    for _ in 12..3 {}
    for _ in 0..number + 1 {}
    for _ in 0..=number - 1 {}
}
"""

NAMES = {"clippy::" + name for name in (
    "manual_range_patterns", "single_element_loop", "almost_complete_range",
    "reversed_empty_ranges", "range_plus_one", "range_minus_one",
)}
SITES = [
    ("manual_range_patterns", 6, 9, "error"),
    ("manual_range_patterns", 11, 9, "error"),
    ("manual_range_patterns", 12, 9, "error"),
    ("single_element_loop", 17, 9, "warning"),
    ("almost_complete_range", 23, 13, "warning"),
    ("almost_complete_range", 26, 9, "warning"),
    ("reversed_empty_ranges", 29, 14, "error"),
    ("reversed_empty_ranges", 30, 14, "error"),
    ("reversed_empty_ranges", 33, 13, "error"),
    ("range_plus_one", 34, 14, "warning"),
    ("range_plus_one", 35, 14, "warning"),
    ("range_minus_one", 36, 14, "warning"),
]


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        expected = driver(directory, SOURCE, NAMES)
        pinned = Counter(Finding("clippy::" + name, "main.rs", line, column, level)
                         for name, line, column, level in SITES)
        require("pinned Clippy findings", pinned, locations(expected))
        changed = SOURCE.replace("6 | 4 | 5", "8 | 4 | 5").replace("9..4", "1..4")
        changed_expected = driver(directory, changed, NAMES)
        removed = Counter(site for site in pinned
                          if site.lint == "clippy::manual_range_patterns" and site.line == 6
                          or site.lint == "clippy::reversed_empty_ranges" and site.line == 29)
        require("pinned Clippy findings after edits", pinned - removed, locations(changed_expected))
        cold = check(root, SOURCE, NAMES, expected)
        edited = check(root, changed, NAMES, changed_expected)
        check(root, SOURCE, NAMES, expected, clippy=True)
        check(root, changed, NAMES, changed_expected, clippy=True)
        edits(root, (SOURCE, cold), (changed, edited))
        print(f"range controls matched {sum(pinned.values())} sites and agreed after edits")


if __name__ == "__main__":
    main()
