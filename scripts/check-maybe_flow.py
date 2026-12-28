"""Compare Option and Result flow checks with independent driver controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::question_mark, clippy::unnecessary_unwrap, clippy::manual_map,
    clippy::manual_filter, clippy::manual_unwrap_or, clippy::manual_unwrap_or_default,
    clippy::manual_ok_err, clippy::unnecessary_unwrap_unchecked, clippy::manual_ok_or)]
fn question(value: Option<i32>) -> Option<i32> {
    let Some(inner) = value else { return None; };
    Some(inner)
}
fn map(value: Option<i32>) -> Option<i32> {
    match value { Some(inner) => Some(inner + 1), None => None }
}
fn filter(value: Option<i32>) -> Option<i32> {
    value.and_then(|inner| if inner > 0 { Some(inner) } else { None })
}
fn unwrap_or(value: Option<i32>) -> i32 {
    match value { Some(inner) => inner, None => 7 }
}
fn unwrap_or_default(value: Option<i32>) -> i32 {
    match value { Some(inner) => inner, None => 0 }
}
fn ok_err(value: Result<i32, &'static str>) -> Option<i32> {
    match value { Ok(inner) => Some(inner), Err(_) => None }
}
fn unnecessary_unwrap(value: Option<i32>) -> i32 {
    if value.is_some() { value.unwrap() } else { 0 }
}
fn unchecked(value: &[u8]) -> &str {
    unsafe { std::str::from_utf8(value).unwrap_unchecked() }
}
fn ok_or(value: Option<i32>) -> Result<i32, &'static str> {
    value.map(Ok).unwrap_or(Err("missing"))
}
struct Custom(Option<i32>);
impl Custom {
    fn is_some(&self) -> bool { self.0.is_some() }
    fn unwrap(&self) -> i32 { self.0.unwrap_or(0) }
}
fn custom(value: Custom) -> i32 {
    if value.is_some() { value.unwrap() } else { 0 }
}
fn main() {}
'''

NAMES = [
    'clippy::question_mark', 'clippy::unnecessary_unwrap', 'clippy::manual_map',
    'clippy::manual_filter', 'clippy::manual_unwrap_or',
    'clippy::manual_unwrap_or_default', 'clippy::manual_ok_err',
    'clippy::unnecessary_unwrap_unchecked', 'clippy::manual_ok_or',
]

with tempfile.TemporaryDirectory(dir='scratch') as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    if not locations(expected):
        raise ValueError('pinned driver produced no branch control findings')
    actual = check(root, SOURCE, NAMES, expected)
    print(f'matched {sum(locations(expected).values())} diagnostics across {len(NAMES)} names')
