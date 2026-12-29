"""Compare Option and Result fallback API controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::unnecessary_lazy_evaluations"
LINTS = {LINT}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unnecessary_lazy_evaluations, clippy::bind_instead_of_map)]
struct Deep(Option<u8>);
struct Holder { field: u8 }
struct DropValue;
impl Drop for DropValue { fn drop(&mut self) {} }
struct Custom;
impl Custom {
    fn or_else(&self, fallback: impl FnOnce() -> Option<u8>) -> Option<u8> { fallback() }
}
fn build_option() -> Option<u8> { Some(1) }
fn build_value() -> u8 { 1 }
fn controls(option: Option<u8>, other: Option<u8>, result: Result<u8, u8>, named: u8,
    holder: Holder, mut deep: Deep, mut inserted: Option<u8>, mut dropped: Option<DropValue>, custom: Custom) {
    let _ = option.and_then(|_| other);
    let _ = Some(1).and_then(|_| other);
    let _ = deep.0.and_then(|_| other);

    let _ = option.or_else(|| other);
    let _ = option.or_else(|| None);
    let _: Option<u8> = None.or_else(|| other);
    let _: Option<u8> = None.or_else(|| None);
    let _ = deep.0.or_else(|| None);
    let _: Option<u8> = None.or_else(|| Some(3));
    let _ = deep.0.or_else(|| Some(3));
    let _ = option.or_else(|| Some(3));

    let _: Result<u8, u8> = result.and_then(|_| Err(2));
    let _: Result<u8, u8> = result.and_then(|_| Err(named));
    let _: Result<u8, u8> = result.and_then(|_| Err(holder.field));

    let _: Result<u8, u8> = result.or_else(|_| Ok(2));
    let _: Result<u8, u8> = result.or_else(|_| Ok(named));
    let _: Result<u8, u8> = result.or_else(|_| Ok(holder.field));
    let _: Result<u8, u8> = result.
        or_else(|_| Ok(holder.field));

    let _ = inserted.get_or_insert_with(|| 2);
    let _ = None::<u8>.get_or_insert_with(|| 2);
    let _ = deep.0.get_or_insert_with(|| 2);

    let _ = option.and_then(|_| build_option());
    let _ = option.or_else(|| build_option());
    let _ = inserted.get_or_insert_with(|| build_value());
    let _ = result.and_then(|_| Ok(2));
    let _ = result.or_else(|_| Err(2));
    let _ = result.and_then(|value| Ok(value));
    let _: Result<u8, u8> = result.or_else(|error| Ok(error));
    let _ = Some(1).and_then(|index| Some(index));
    let _ = custom.or_else(|| other);
    let _ = dropped.get_or_insert_with(|| DropValue);
    let _: Result<u8, u8> = result.and_then(|_| Err(build_value()));
    let _: Result<u8, u8> = result.or_else(|_| Ok(build_value()));
}
fn main() {}
'''

with TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, LINTS)
    source_lines = SOURCE.splitlines()
    primary_starts = [
        (15, "option.and_then"), (16, "Some(1).and_then"), (17, "deep.0.and_then"),
        (19, "option.or_else"), (20, "option.or_else"), (21, "None.or_else"),
        (22, "None.or_else"), (23, "deep.0.or_else"), (24, "None.or_else"),
        (25, "deep.0.or_else"), (26, "option.or_else"),
        (28, "result.and_then"), (29, "result.and_then"), (30, "result.and_then"),
        (32, "result.or_else"), (33, "result.or_else"), (34, "result.or_else"),
        (35, "result."), (38, "inserted.get_or_insert_with"),
        (39, "None::<u8>.get_or_insert_with"), (40, "deep.0.get_or_insert_with"),
    ]
    pinned = Counter(
        Finding(LINT, "main.rs", line,
                source_lines[line - 1].index(start) + 1, "warning")
        for line, start in primary_starts
    )
    require("exact pinned fallback locations", pinned, locations(expected))
    for clippy in (False, True):
        baseline = check(root, SOURCE, LINTS, expected, clippy=clippy)
        changed = SOURCE.replace(
            "let _ = option.or_else(|| None);",
            "let _ = option.or_else(|| build_option());",
        )
        changed_expected = driver(folder, changed, LINTS)
        require("one eager site removed by the edit", 20, locations(changed_expected).total())
        edited = check(root, changed, LINTS, changed_expected, clippy=clippy)
        edits(root, (SOURCE, baseline), (changed, edited), clippy=clippy)
    print("21 pinned Option and Result sites and fallback negatives matched in both profiles")
