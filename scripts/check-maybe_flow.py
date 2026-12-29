"""Compare Option and Result flow checks with independent driver controls."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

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
    value.map_or(Err("missing"), Ok)
}
struct Custom(Option<i32>);
impl Custom {
    fn is_some(&self) -> bool { self.0.is_some() }
    fn unwrap(&self) -> i32 { self.0.unwrap_or(0) }
}
fn custom(value: Custom) -> i32 {
    if value.is_some() { value.unwrap() } else { 0 }
}
#[allow(clippy::manual_map)]
fn allowed_map(value: Option<i32>) -> Option<i32> {
    match value { Some(inner) => Some(inner + 1), None => None }
}
#[deny(clippy::manual_map)]
fn denied_map(value: Option<i32>) -> Option<i32> {
    match value { Some(inner) => Some(inner + 1), None => None }
}
enum SeemsOption<T> { Some(T), None }
impl<T> SeemsOption<T> {
    fn is_none(&self) -> bool { matches!(self, Self::None) }
}
fn question_negative(value: SeemsOption<i32>) -> SeemsOption<i32> {
    if value.is_none() { return SeemsOption::None; }
    value
}
fn map_negative(value: Option<i32>) -> Option<i32> {
    match value { Some(inner) if inner > 0 => Some(inner), _ => None }
}
fn filter_negative(value: Option<i32>) -> Option<i32> {
    value.and_then(|inner| if inner > 0 { Some(inner + 1) } else { None })
}
fn unwrap_or_negative(value: Option<i32>) -> i32 {
    match value { Some(inner) => inner + 1, None => 7 }
}
fn unwrap_or_default_negative(value: Option<i32>) -> i32 {
    match value { Some(inner) => inner, None => 1 }
}
fn ok_err_negative(value: Result<i32, &'static str>) -> Option<i32> {
    match value { Ok(inner) => Some(inner + 1), Err(_) => None }
}
fn custom_result(value: &[u8]) -> Result<&str, ()> {
    std::str::from_utf8(value).map_err(|_| ())
}
fn unchecked_negative(value: &[u8]) -> &str {
    unsafe { custom_result(value).unwrap_unchecked() }
}
fn ok_or_negative(value: Option<i32>) -> Result<i32, &'static str> {
    value.map_or(Err("missing"), |inner| Ok(inner + 1))
}
fn unnecessary_unwrap_negative(x: Option<i32>, y: Option<i32>) -> i32 {
    if x.is_some() { y.unwrap() } else { 0 }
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
    guard_source = r'''#![allow(dead_code)]
#![warn(clippy::manual_map)]
fn slice(xs: &[u8]) -> Box<&[u8]> { Box::new(xs) }
fn calls(value: Option<&str>, xs: &[u8; 8]) {
    let _ = match value { Some(t) => Some(t.is_empty()), None => None };
    let _ = match Some(&String::new()) { Some(t) => Some(str::len(t)), None => None };
    let _: Option<Box<&[u8]>> = match Some(0) { Some(_) => Some(slice(xs)), None => None };
    let _: Option<Box<&[u8]>> = match Some(0) { Some(_) => Some(Box::new(xs)), None => None };
}
fn main() {}
'''
    guard_names = ['clippy::manual_map']
    guard_driver = driver(folder, guard_source, guard_names)
    check(root, guard_source, guard_names, guard_driver)
    expected = driver(folder, SOURCE, NAMES)
    sites = locations(expected)
    for name in NAMES:
        count = sum(amount for site, amount in sites.items() if site.lint == name)
        if count == 0:
            raise ValueError(f'pinned driver produced no positive control for {name}')
    manual_map_levels = [site.level for site, count in sites.items()
                         for _ in range(count) if site.lint == 'clippy::manual_map']
    if 'warning' not in manual_map_levels or 'error' not in manual_map_levels:
        raise ValueError(f'allow/deny controls did not preserve warning and escalation: {manual_map_levels}')
    manual_map_count = sum(amount for site, amount in sites.items()
                           if site.lint == 'clippy::manual_map')
    if manual_map_count != 2:
        raise ValueError(f'allow control leaked or deny count changed: {manual_map_count}')
    original = (SOURCE, check(root, SOURCE, NAMES, expected))
    changed_source = SOURCE.replace(
        'match value { Some(inner) => Some(inner + 1), None => None }',
        'value.map(|inner| inner + 1)',
        1,
    )
    changed_driver = driver(folder, changed_source, NAMES)
    changed = (changed_source, check(root, changed_source, NAMES, changed_driver))
    edits(root, original, changed)
    for name in NAMES:
        count = sum(amount for site, amount in sites.items() if site.lint == name)
        levels = sorted({site.level for site in sites if site.lint == name})
        print(f'{name}: {count} exact driver locations, levels={levels}')
    print('complete reports matched after an edit and reversal; custom controls stayed quiet')
