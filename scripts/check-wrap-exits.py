"""Compare explicit success exits, early failures and served reversals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package, primary_ranges

NAME = "clippy::unnecessary_wraps"
SOURCE = """#![warn(clippy::unnecessary_wraps)]
#![allow(dead_code, unused_must_use)]
fn pick(a: bool, b: bool) -> Option<u8> {
    if a { return Some(8); }
    if b { Some(4); Some(3) } else { return Some(2); }
}
#[deny(clippy::unnecessary_wraps)]
fn choose(a: bool, b: bool) -> Option<u8> {
    if b { return Some(7); }
    if a { Some(6) } else { Some(5) }
}
fn record(a: bool, b: bool) -> Option<()> {
    if b { return Some(()); }
    if a { Some(()); Some(()) } else { return Some(()); }
}
fn finish(a: bool, b: bool) -> Result<(), u8> {
    if a { return Ok(()); }
    if b { Ok(()) } else { return Ok(()); }
}
fn nested(a: bool, b: bool) -> Option<u8> {
    if a { return Some(if b { return None } else { 7 }); }
    if b { Some(2) } else { Some(3) }
}
fn propagate(a: Option<bool>, b: bool) -> Option<u8> {
    if a? { return Some(1); }
    if b { Some(2) } else { Some(3) }
}
pub fn api(a: bool, b: bool) -> Option<u8> {
    if a { return Some(1); }
    if b { Some(2) } else { Some(3) }
}
#[allow(clippy::unnecessary_wraps)]
fn suppressed(a: bool, b: bool) -> Option<u8> {
    if a { return Some(1); }
    if b { Some(2) } else { Some(3) }
}
fn shadow(a: bool, b: bool) -> Option<u8> {
    #[allow(non_snake_case)]
    fn Some(_: u8) -> Option<u8> { None }
    if a { return Some(1); }
    if b { Some(2) } else { Some(3) }
}
fn main() {}
"""
EDITED = SOURCE.replace("return Some(8)", "return None").replace(
    "return Some(7)", "return None").replace("return Some(())", "return None").replace(
    "return Ok(())", "return Err(9)")


with TemporaryDirectory(prefix="whippy-exits-") as directory:
    folder = Path(directory)
    root = package(folder)
    spans, fixes = Counter(), Counter()
    initial = driver(folder, SOURCE, {NAME}, primary_ranges=spans, suggestions=fixes)
    changed = driver(folder, EDITED, {NAME})
    require("four successful functions", Counter(
        Finding(NAME, "main.rs", line, 1, "error" if line == 8 else "warning")
        for line in (3, 8, 12, 16)), locations(initial))
    require("early failures", Counter(), locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, {NAME}, initial, messages=True, clippy=compat)
        require("return spans", spans, primary_ranges(first, {NAME}))
        second = check(root, EDITED, {NAME}, changed, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
        print("Driver suggestion groups", fixes.total(), "Whippy", sum(
            len(row.get("suggestions", [])) for row in first["diagnostics"] if row["code"] == NAME))
