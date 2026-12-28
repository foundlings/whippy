"""Compare iterator adapter checks with the pinned driver and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "lines_filter_map_ok",
    "suspicious_map",
    "manual_try_fold",
    "result_filter_map",
    "manual_flatten",
    "inspect_for_each",
    "manual_inspect",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::lines_filter_map_ok, clippy::suspicious_map, clippy::manual_try_fold, clippy::result_filter_map, clippy::manual_flatten, clippy::inspect_for_each, clippy::manual_inspect)]
use std::io::{self, BufRead};

fn lines(reader: impl BufRead) {
    let _ = reader.lines().filter_map(Result::ok).count();
}

fn flat_lines(reader: impl BufRead) {
    let _ = reader.lines().flat_map(Result::ok).count();
}

fn mapped() -> usize {
    [1, 2, 3].iter().map(|value| *value + 1).count()
}

fn folded() -> Result<(), &'static str> {
    [1, 2, 3].iter().fold(Ok(()), |result, value| {
        if *value > 1 { Err("stop") } else { Ok(()) }
    })
}

fn filtered() -> impl Iterator<Item = u8> {
    [Ok(1), Err("bad")].into_iter().filter_map(|value| value.ok())
}

fn flattened(values: &[Option<u8>]) -> usize {
    let mut count = 0;
    for value in values {
        if let Some(item) = value { count += usize::from(*item > 0); }
    }
    count
}

fn flattened_results(values: &[Result<u8, &'static str>]) -> usize {
    let mut count = 0;
    for value in values {
        if let Ok(item) = value { count += usize::from(*item > 0); }
    }
    count
}

fn inspected() -> usize {
    let mut total = 0;
    [1, 2, 3].iter().inspect(|value| total += **value).for_each(|_| {});
    total
}

fn manual_inspection() -> impl Iterator<Item = i32> {
    [1, 2, 3].into_iter().map(|value| { println!("{value}"); value })
}

fn manual_error_inspection() -> Result<(), i32> {
    Err(0).map_err(|error| { println!("{error}"); error })
}

fn option_inspection() -> Option<u8> {
    Some(2).map(|value| { println!("{value}"); value })
}

fn direct_result_pair(value: Result<u8, &'static str>) -> Option<u8> {
    if value.is_ok() { Some(value.unwrap()) } else { None }
}

fn result_filter_map(values: Vec<Result<u8, &'static str>>) -> Vec<u8> {
    values.into_iter().filter(Result::is_ok).map(Result::unwrap).collect()
}

fn result_filter_map_closures(values: Vec<Result<u8, &'static str>>) -> Vec<u8> {
    values.into_iter().filter(|value| value.is_ok()).map(|value| value.unwrap()).collect()
}

fn clean(values: &[Option<u8>]) -> usize {
    values.iter().filter_map(|value| *value).count()
}

mod custom {
    pub struct Iter;
    impl Iter {
        pub fn map<F>(self, _: F) -> Self { self }
        pub fn count(self) -> usize { 0 }
        pub fn filter_map<F>(self, _: F) -> Self { self }
        pub fn flatten(self) -> Self { self }
        pub fn for_each<F>(self, _: F) {}
    }
}

fn custom_names() {
    let _ = custom::Iter.map(|value| value).count();
    let _ = custom::Iter.filter_map(|value| value).flatten().for_each(|_| {});
}

#[allow(clippy::lines_filter_map_ok, clippy::suspicious_map, clippy::manual_try_fold, clippy::result_filter_map, clippy::manual_flatten, clippy::inspect_for_each, clippy::manual_inspect)]
fn suppressed(reader: impl BufRead) {
    let _ = reader.lines().filter_map(Result::ok).count();
    let _ = [1].iter().map(|value| *value + 1).count();
}

fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::io::BufRead;
fn clean(reader: impl BufRead, values: &[Option<u8>]) -> usize {
    let lines = reader.lines().map_while(Result::ok).count();
    let values = values.iter().flatten().count();
    lines + values
}
fn quiet_adapters() {
    let mut total = 0;
    let _ = [1, 2].iter().map(|value| total += *value).count();
    let _ = [1, 2].iter().map(|_| {}).count();
    let _ = [1, 2].iter().fold(0, |sum, value| sum + *value);
    let _ = [Ok(1), Err("bad")].into_iter()
        .filter(|result| result.is_err()).map(|result| result.unwrap_err()).collect::<Vec<_>>();
    for value in [Some(1), None] {
        if let None = value { let _ = value; }
    }
    let _ = [1, 2].iter().inspect(|_| {}).count();
    let _ = [1, 2].iter().map(|value| value + 1).collect::<Vec<_>>();
}
mod custom { pub struct Iter; impl Iter { pub fn map<F>(self, _: F) -> Self { self } pub fn count(self) -> usize { 0 } } }
fn custom_names() { let _ = custom::Iter.map(|value| value).count(); }
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        baseline = driver(root, SOURCE, NAMES)
        require("explicit pinned positive lint set", NAMES,
                {site.lint for site in locations(baseline)})
        clean_driver = driver(root, CLEAN, NAMES)
        require("clean negative driver controls", Counter(), locations(clean_driver))
        original = check(root, SOURCE, NAMES, baseline)
        clean_report = check(root, CLEAN, NAMES, clean_driver)
        edits(root, (SOURCE, original), (CLEAN, clean_report))
        for profile in (False, True):
            profiled = driver(root, SOURCE, NAMES)
            report = check(root, SOURCE, NAMES, profiled, clippy=profile)
            changed = check(root, CLEAN, NAMES, clean_driver, clippy=profile)
            edits(root, (SOURCE, report), (CLEAN, changed), clippy=profile)
        suppressed = "#![allow(clippy::all)]\n" + SOURCE
        suppressed_driver = driver(root, suppressed, NAMES)
        require("suppression", Counter(), locations(suppressed_driver))
        check(root, suppressed, NAMES, suppressed_driver)
        escalated = SOURCE.replace("#![warn(", "#![deny(", 1)
        escalated_driver = driver(root, escalated, NAMES)
        require("deny escalation", {"error"}, {site.level for site in locations(escalated_driver)})
        check(root, escalated, NAMES, escalated_driver)
        print("matched pinned adapter-flow controls and served reversals in both profiles")


if __name__ == "__main__":
    main()
