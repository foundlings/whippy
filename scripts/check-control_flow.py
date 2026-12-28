"""Check direct control-flow diagnostics against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = """#![allow(unused, dropping_copy_types, clippy::manual_unwrap_or_default, clippy::manual_unwrap_or, clippy::collapsible_if, clippy::manual_map, clippy::needless_return)]
#![warn(clippy::semicolon_if_nothing_returned, clippy::if_same_then_else,
        clippy::ifs_same_cond, clippy::never_loop, clippy::single_match,
        clippy::single_match_else, clippy::collapsible_match, clippy::needless_match)]
fn note() {}
fn unit_tail() {
    note()
}
fn value_tail() -> u8 {
    1
}
fn already_terminated() {
    note();
}
fn branches(flag: bool, alternate: bool) -> u8 {
    if flag { 1 } else { 1 }
}
fn different_branches(flag: bool) -> u8 {
    if flag { 1 } else { 2 }
}
fn conditions(n: u8) -> u8 {
    if n == 2 { 1 } else if n == 2 { 2 } else { 3 }
}
fn distinct_conditions(n: u8) -> u8 {
    if n == 2 { 1 } else if n == 3 { 2 } else { 3 }
}
fn exits(flag: bool) {
    loop {
        if flag { break; } else { return; }
    }
}
fn repeats(mut flag: bool) {
    loop {
        if flag { break; }
        flag = true;
    }
}
fn one(value: Option<u8>) {
    match value {
        Some(x) => drop(x),
        _ => (),
    }
}
fn two(value: Option<u8>) {
    match value {
        Some(x) => drop(x),
        _ => { note(); note(); },
    }
}
fn one_statement_else(value: Option<u8>) {
    match value {
        Some(x) => drop(x),
        _ => { note(); },
    }
}
fn guarded(value: Option<u8>) {
    match value {
        Some(x) if x > 0 => drop(x),
        _ => (),
    }
}
fn nested(value: Option<Option<u8>>) -> u8 {
    match value {
        Some(inner) => match inner { Some(x) => x, _ => 0 },
        _ => 0,
    }
}
fn distinct_fallbacks(value: Option<Option<u8>>) -> u8 {
    match value {
        Some(inner) => match inner { Some(x) => x, _ => 1 },
        _ => 0,
    }
}
fn identity(value: Option<u8>) -> Option<u8> {
    match value { Some(x) => Some(x), None => None }
}
fn changes_value(value: Option<u8>) -> Option<u8> {
    match value { Some(x) => Some(x + 1), None => None }
}
fn main() {}
"""

SITES = {
    "semicolon_if_nothing_returned": (7, 5),
    "if_same_then_else": (16, 13),
    "ifs_same_cond": (22, 8),
    "never_loop": (28, 5),
    "single_match": (39, 5),
    "single_match_else": (45, 5),
    "collapsible_match": (64, 24),
    "needless_match": (75, 5),
}
NAMES = {"clippy::" + name for name in SITES}
REPEATED = "clippy::ifs_same_cond"


def expected(level="warning", shift=0, removed=frozenset()):
    return Counter(Finding("clippy::" + name, "main.rs", line + shift, column, level)
                   for name, (line, column) in SITES.items() if name not in removed)


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        changed = SOURCE.replace("    note()\n", "    note();\n", 1).replace(
            "        _ => { note(); note(); },", "        _ => { note(); },", 1)
        variants = [
            (SOURCE, expected(), Counter({(22, 29): 1})),
            (changed, expected(removed={"semicolon_if_nothing_returned", "single_match_else"}),
             Counter({(22, 29): 1})),
            (SOURCE.replace("fn note()", "#![allow(clippy::all, clippy::pedantic)]\nfn note()"),
             Counter(), Counter()),
            (SOURCE.replace("fn note()", "#![deny(warnings)]\nfn note()"),
             expected("error", shift=1), Counter({(23, 29): 1})),
        ]
        oracle = []
        for text, want, companions in variants:
            observed_companions = Counter()
            observed = driver(directory, text, NAMES, paired_primary=(REPEATED, observed_companions))
            require("pinned Clippy", want, locations(observed))
            require("pinned Clippy partner", companions, observed_companions)
            oracle.append((text, observed))
        clean = [(text, check(root, text, NAMES, observed)) for text, observed in oracle]
        original, edited, _, _ = clean
        edits(root, original, edited)


if __name__ == "__main__":
    main()
