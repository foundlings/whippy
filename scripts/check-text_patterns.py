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
fn ascii(c: char) { let _ = matches!(c, 'a'..='z'); }
fn manual_once(s: &str) { let _ = s.splitn(2, ',').nth(1); }
fn needless(s: &str) { let _ = s.splitn(4, ',').nth(2); }
fn replace(s: &str) { let _ = s.replace('a', "x").replace('b', "x"); }
fn last(s: &str) { let _ = s.chars().last() == Some('x'); }
fn next(s: &str) { let _ = s.chars().next() == Some('x'); }
fn quiet(s: &str, c: char) {
    let _ = s.splitn(2, ',').count();
    let _ = s.replace('a', "x").replace('b', "y");
    let _ = c == 'x';
    let _ = s.to_lowercase() == "already lowercase";
}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    observed = locations(expected)
    require("one intended diagnostic for every lint", Counter({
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
    }), observed)
    current = check(root, SOURCE, NAMES, Counter())
    changed = SOURCE.replace("s.splitn(0, \",\")", "s.splitn(2, \",\")")
    changed = changed.replace("s.to_ascii_lowercase() == b.to_ascii_lowercase()", "a == b")
    changed = changed.replace("s.chars().last() == Some('x')", "s.ends_with('x')")
    changed = changed.replace("s.chars().next() == Some('x')", "s.starts_with('x')")
    changed_observed = driver(folder, changed, NAMES)
    current_changed = check(root, changed, NAMES, Counter())
    edits(root, (SOURCE, current), (changed, current_changed))
    (Path("scratch/red.log")).write_text(
        "Pinned Clippy controls pass, while the staged Whippy binary misses these unregistered sites.\n"
        f"driver={dict(observed)!r}\nchanged_driver={dict(locations(changed_observed))!r}\n"
        f"whippy={current['outcome']} without the nine names; edit/reversal matched\n")
    print("pinned positives, negatives, and red Whippy edit/reversal confirmed")
