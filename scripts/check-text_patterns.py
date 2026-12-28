"""Compare original string-pattern controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAMES = {"clippy::" + name for name in (
    "suspicious_splitn", "match_str_case_mismatch", "manual_ignore_case_cmp",
    "manual_is_ascii_check", "manual_split_once", "needless_splitn",
    "collapsible_str_replace", "chars_last_cmp", "chars_next_cmp",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::suspicious_splitn, clippy::manual_ignore_case_cmp,
    clippy::manual_is_ascii_check, clippy::manual_split_once,
    clippy::needless_splitn, clippy::collapsible_str_replace,
    clippy::chars_last_cmp, clippy::chars_next_cmp)]
#![deny(clippy::match_str_case_mismatch)]
fn split_zero(s: &str) { let _ = s.splitn(0, ","); }
fn split_one(s: &str) { let _ = s.rsplitn(1, ","); }
fn mismatch(s: &str) { match s.to_lowercase().as_str() { "YES" => (), _ => () } }
fn case_compare(a: &str, b: &str) { let _ = a.to_ascii_lowercase() == b.to_ascii_lowercase(); }
fn ascii(c: char) { let _ = ('a'..='z').contains(&c); }
fn manual_once(s: &str) { let _ = s.splitn(2, ',').nth(1); }
fn needless(s: &str) { let _ = s.splitn(4, ',').nth(2); }
fn replace(s: &str) { let _ = s.replace('a', "x").replace('b', "x"); }
fn last(s: &str) { let _ = s.chars().last() == Some('x'); }
fn next(s: &str) { let _ = s.chars().next() == Some('x'); }
fn unicode_char(s: &str) { let _ = s.chars().next() == Some('é'); }
fn byte_ascii(c: u8) { let _ = (b'A'..=b'Z').contains(&c); }
fn non_ascii_letter_range(c: char) { let _ = ('a'..='f').contains(&c); }
fn no_some(s: &str) { let _ = s.chars().next() == None; let _ = s.chars().last() == None; }
struct Custom;
impl Custom {
    fn splitn(&self, _: usize, _: char) {}
    fn to_ascii_lowercase(&self) -> String { String::new() }
}
fn custom(value: &Custom) {
    let _ = value.splitn(0, ',');
    let _ = value.to_ascii_lowercase() == value.to_ascii_lowercase();
}
fn quiet(s: &str, c: char) {
    let _ = s.splitn(2, ',').count();
    let _ = s.replace('a', "x").replace('b', "y");
    let _ = c == 'x';
    let _ = s.to_lowercase() == s.to_ascii_lowercase();
}
fn main() {}
'''
LEVEL_CONTROL = r'''#![allow(dead_code, clippy::all)]
#[deny(clippy::all)]
#[allow(clippy::single_match)]
fn escalated(s: &str, a: &str, b: &str, c: char) {
    let _ = s.splitn(0, ",");
    match s.to_lowercase().as_str() { "YES" => (), _ => () }
    let _ = a.to_ascii_lowercase() == b.to_ascii_lowercase();
    let _ = ('a'..='z').contains(&c);
    let _ = s.splitn(2, ',').nth(1);
    let _ = s.splitn(4, ',').nth(2);
    let _ = s.replace('a', "x").replace('b', "x");
    let _ = s.chars().last() == Some('x');
    let _ = s.chars().next() == Some('x');
}
fn main() {}
'''
SUPPRESSED = r'''#![allow(dead_code, clippy::all)]
fn suppressed(s: &str, a: &str, b: &str, c: char) {
    let _ = s.splitn(0, ",");
    match s.to_lowercase().as_str() { "YES" => (), _ => () }
    let _ = a.to_ascii_lowercase() == b.to_ascii_lowercase();
    let _ = ('a'..='z').contains(&c);
    let _ = s.splitn(2, ',').nth(1);
    let _ = s.splitn(4, ',').nth(2);
    let _ = s.replace('a', "x").replace('b', "x");
    let _ = s.chars().last() == Some('x');
    let _ = s.chars().next() == Some('x');
}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    guard_source = r'''#![warn(clippy::collapsible_str_replace)]
#[clippy::msrv = "1.57"]
mod old {
    pub fn rewrite(s: &str) -> String { s.replace('q', "!").replace('r', "!") }
}
fn main() {
    let mut r = ["-", "+"].into_iter();
    let _ = old::rewrite("qr");
    let _ = "qr".replace('q', r.next().unwrap()).replace('r', r.next().unwrap());
}
'''
    guard_names = ['clippy::collapsible_str_replace']
    guard_driver = driver(folder, guard_source, guard_names)
    check(root, guard_source, guard_names, guard_driver)
    expected = driver(folder, SOURCE, NAMES)
    observed = locations(expected)
    known_sites = Counter({
        Finding(name, "main.rs", line, column, level): 1
        for name, line, column, level in (
            ("clippy::suspicious_splitn", 7, 34, "warning"),
            ("clippy::suspicious_splitn", 8, 33, "warning"),
            ("clippy::match_str_case_mismatch", 9, 58, "error"),
            ("clippy::manual_ignore_case_cmp", 10, 45, "warning"),
            ("clippy::manual_is_ascii_check", 11, 29, "warning"),
            ("clippy::manual_split_once", 12, 35, "warning"),
            ("clippy::needless_splitn", 13, 32, "warning"),
            ("clippy::collapsible_str_replace", 14, 33, "warning"),
            ("clippy::chars_last_cmp", 15, 28, "warning"),
            ("clippy::chars_next_cmp", 16, 28, "warning"),
        )
    })
    require("exact primary starts for the core controls", known_sites,
            Counter({site: count for site, count in observed.items() if site.line <= 16}))
    if not all(name in {site.lint for site in observed} for name in NAMES):
        raise ValueError(("missing lint positive", {site.lint for site in observed}, NAMES))
    byte_line = next(index for index, line in enumerate(SOURCE.splitlines(), 1) if line.startswith("fn byte_ascii"))
    byte_site = next(site for site in observed if site.lint == "clippy::manual_is_ascii_check" and site.line == byte_line)
    unicode_line = next(index for index, line in enumerate(SOURCE.splitlines(), 1) if line.startswith("fn unicode_char"))
    unicode_site = next(site for site in observed if site.lint == "clippy::chars_next_cmp" and site.line == unicode_line)
    if observed[byte_site] != 1 or observed[unicode_site] != 1:
        raise ValueError(("byte or Unicode multiplicity", byte_site, unicode_site))
    changed = SOURCE.replace("s.splitn(0, \",\")", "s.splitn(2, \",\")")
    changed = changed.replace('"YES" => (), _ => ()', '"yes" => (), _ => ()', 1)
    changed = changed.replace("a.to_ascii_lowercase() == b.to_ascii_lowercase()", "a == b")
    changed = changed.replace("('a'..='z').contains(&c)", "c.is_ascii_lowercase()")
    changed = changed.replace("s.splitn(2, ',').nth(1)", "s.splitn(3, ',').nth(2)")
    changed = changed.replace("s.splitn(4, ',').nth(2)", "s.splitn(3, ',').nth(2)")
    changed = changed.replace("s.replace('a', \"x\").replace('b', \"x\")",
                              "s.replace('a', \"x\").replace('b', \"y\")")
    changed = changed.replace("s.chars().last() == Some('x')", "s.ends_with('x')")
    changed = changed.replace("s.chars().next() == Some('x')", "s.starts_with('x')")
    changed_observed = driver(folder, changed, NAMES)
    changed_sites = locations(changed_observed)
    changed_byte_site = next(site for site in changed_sites if site.lint == "clippy::manual_is_ascii_check" and site.line == byte_line)
    changed_unicode_site = next(site for site in changed_sites if site.lint == "clippy::chars_next_cmp" and site.line == unicode_line)
    split_site = Finding("clippy::suspicious_splitn", "main.rs", 8, 33, "warning")
    require("edited source retains only named byte, Unicode and split controls", Counter({
        split_site: 1, changed_byte_site: 1, changed_unicode_site: 1,
    }), changed_sites)
    backwards = r'''#![warn(clippy::chars_last_cmp)]
fn main() {
    let s = "some text";
    let _ = s.chars().next_back() == Some('k');
    let _ = s.chars().next_back() == None;
}
'''
    backwards_driver = driver(folder, backwards, NAMES)
    require("standard reverse iterator", 1, sum(locations(backwards_driver).values()))
    check(root, backwards, NAMES, backwards_driver)
    escalated = driver(folder, LEVEL_CONTROL, NAMES)
    escalated_sites = locations(escalated)
    require("clippy::all escalation covers each check", Counter({
        site: 1 for site in escalated_sites
        if site.lint in NAMES and site.level == "error"
    }), escalated_sites)
    if {site.lint for site in escalated_sites} != NAMES:
        raise ValueError(("missing escalated lint", {site.lint for site in escalated_sites}, NAMES))
    suppressed_driver = driver(folder, SUPPRESSED, NAMES)
    require("clippy::all suppression", Counter(), locations(suppressed_driver))
    for compat in (False, True):
        current = check(root, SOURCE, NAMES, expected, clippy=compat)
        current_changed = check(root, changed, NAMES, changed_observed, clippy=compat)
        edits(root, (SOURCE, current), (changed, current_changed), clippy=compat)
        check(root, LEVEL_CONTROL, NAMES, escalated, clippy=compat)
        check(root, SUPPRESSED, NAMES, suppressed_driver, clippy=compat)
    print("nine pinned controls, typed negatives, byte and Unicode distinctions, level overrides, and served edit reversal matched")
