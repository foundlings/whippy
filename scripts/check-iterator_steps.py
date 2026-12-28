"""Compare resolved iterator rules against the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SITES = (
    ("iter_next_loop", "(3..8).next()", "error"),
    ("iter_skip_zero", "3 - 3", "error"),
    ("iterator_step_by_zero", "(3..8).step_by", "error"),
    ("iter_nth_zero", "(3..8).nth", "warning"),
    ("iter_skip_next", ".skip(2).next", "warning"),
    ("iter_nth", "names.iter().nth", "warning"),
    ("filter_next", "(3..8).filter", "error"),
    ("filter_next", "(4..9).filter", "error"),
    ("while_let_on_iterator", "while let Some(name)", "warning"),
    ("while_let_on_iterator", "while let Some(_) = self.next()", "warning"),
    ("while_let_on_iterator", "'walk: while let Some((key, value))", "warning"),
    ("for_unbounded_range", "for tick in 3u8.. {", "warning"),
)
NAMES = {"clippy::" + lint for lint, _, _ in SITES}

SOURCE = """#![allow(for_loops_over_fallibles, dead_code, clippy::eq_op, clippy::never_loop)]
#![deny(clippy::filter_next)]
struct Custom;
impl Custom {
    fn next(self) -> Option<u8> { Some(8) }
    fn step_by(self, _: usize) {}
    fn skip(self, _: usize) -> Self { self }
    fn nth(self, _: usize) -> Option<u8> { Some(8) }
    fn filter(self, _: fn(&u8) -> bool) -> Self { self }
    fn iter(self) -> Self { self }
}
fn main() {
    for _ in (3..8).next() {}
    let _ = (3..8).skip(3 - 3);
    let _ = (3..8).step_by(4 / 5);
    let _ = (3..8).nth(0);
    let _ = (3..8).skip(2).next();
    let names = [4, 5, 6];
    let _ = names.iter().nth(1);
    let _ = (3..8).filter(|x| *x > 5).next();
    let _ = (4..9).filter(|x| *x > 5).next_back();
    let mut names = names.into_iter();
    while let Some(name) = names.next() {
        std::hint::black_box(name);
    }
    let mut entries = [(4, 5)].into_iter();
    'walk: while let Some((key, value)) = entries.next() {
        if key == value { break 'walk; }
    }
    for tick in 3u8.. {
        std::hint::black_box(tick);
    }
}
struct CounterStream(std::ops::Range<u8>);
impl Iterator for CounterStream {
    type Item = u8;
    fn next(&mut self) -> Option<u8> { self.0.next() }
}
#[allow(clippy::while_let_on_iterator)]
fn clean_stream_with_reset(stream: &mut CounterStream) {
    while let Some(_) = stream.next() {}
    stream.0 = 0..8;
}
impl CounterStream {
    fn exhaust(&mut self) {
        while let Some(_) = self.next() {}
    }
}
fn negatives() {
    for _ in Custom.next() {}
    let _ = Custom.skip(0);
    Custom.step_by(0);
    let _ = Custom.nth(0);
    let _ = Custom.skip(2).next();
    let _ = Custom.iter().nth(1);
    let _ = Custom.filter(|_| true).next();
    let _ = (3..8).skip(2);
    let _ = (3..8).step_by(2);
    let _ = (3..8).nth(2);
    let mut cursor = 3..8;
    while let Some(4) = cursor.next() {}
    while let Some(_) = cursor.next() { let _ = cursor.next(); }
    while let Some(_) = (3..8).next() { break; }
    while let Some(_) = Custom.next() { break; }
    for tick in 3u8.. { if tick > 7 { break; } }
}
"""
SUPPRESSED = SOURCE.replace(
    "#![deny(clippy::filter_next)]",
    "#![allow(" + ", ".join(sorted(NAMES)) + ")]",
)
ESCALATED = SOURCE.replace(
    "#![deny(clippy::filter_next)]",
    "#![deny(" + ", ".join(sorted(NAMES)) + ")]",
)
EDITED = SOURCE.replace("skip(3 - 3)", "skip(4 - 3)").replace(
    "step_by(4 / 5)", "step_by(5 / 5)"
).replace(
    "for tick in 3u8.. {", "for tick in 3u8..9 {"
).replace(
    "    while let Some(name) = names.next() {",
    "    while let Some(name) = names.next() { let _ = names.next();",
)


def pinned(text, sites):
    expected = Counter()
    for lint, anchor, level in sites:
        index = text.index(anchor)
        line = text.count("\n", 0, index) + 1
        column = index - text.rfind("\n", 0, index)
        expected[Finding("clippy::" + lint, "main.rs", line, column, level)] += 1
    return expected


with TemporaryDirectory(prefix="whippy-iterator-steps-") as directory:
    temporary = Path(directory)
    rust = temporary / "driver"
    rust.mkdir()
    root = package(temporary)
    reference = driver(rust, SOURCE, NAMES)
    require("pinned driver sites", pinned(SOURCE, SITES), locations(reference))
    quiet = driver(rust, SUPPRESSED, NAMES)
    require("driver suppression", Counter(), locations(quiet))
    denied = driver(rust, ESCALATED, NAMES)
    escalated_sites = [(lint, anchor, "error") for lint, anchor, _ in SITES]
    require("driver escalation", pinned(ESCALATED, escalated_sites), locations(denied))
    edited_reference = driver(rust, EDITED, NAMES)
    removed = {"iter_skip_zero", "iterator_step_by_zero", "for_unbounded_range"}
    edited_sites = [site for site in SITES if site[0] not in removed and "Some(name)" not in site[1]]
    require("edited driver sites", pinned(EDITED, edited_sites), locations(edited_reference))
    initial = check(root, SOURCE, NAMES, reference)
    check(root, SUPPRESSED, NAMES, quiet)
    check(root, ESCALATED, NAMES, denied)
    edited = check(root, EDITED, NAMES, edited_reference)
    edits(root, (SOURCE, initial), (EDITED, edited))
    print(f"{sum(locations(reference).values())} driver sites, {sum(locations(edited_reference).values())} edited sites, suppression, escalation and served reversal")
