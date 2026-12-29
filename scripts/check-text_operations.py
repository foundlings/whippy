"""Compare written string and byte operations with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "manual_pattern_char_comparison",
    "manual_strip",
    "to_digit_is_some",
    "is_digit_ascii_radix",
    "bytes_count_to_len",
    "bytes_nth",
    "needless_character_iteration",
    "no_effect_replace",
    "char_indices_as_byte_indices",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::manual_pattern_char_comparison, clippy::manual_strip, clippy::to_digit_is_some, clippy::is_digit_ascii_radix, clippy::bytes_count_to_len, clippy::bytes_nth, clippy::needless_character_iteration, clippy::no_effect_replace, clippy::char_indices_as_byte_indices)]
fn positives(text: &str, digit: char) {
    let _ = text.find(|c| matches!(c, '|' | '\n'));
    let _ = text.find(|c| c == '/' || c == '\\');
    if text.starts_with("prefix") { let _ = &text[6..]; }
    let _ = digit.to_digit(10).is_some();
    let _ = digit.is_digit(10);
    let _ = text.bytes().count();
    let _ = text.bytes().nth(1);
    let _ = text.chars().all(|c| c.is_ascii());
    let _ = text.replace("x", "x");
    for (index, _) in text.chars().enumerate() { let _ = &text[index..]; }
}
fn quiet(text: &str, digit: char, n: usize) {
    let _ = text.find('/');
    let _ = text.find(|c| matches!(c, 'a' | '1'..='4'));
    if text.starts_with("prefix") { let _ = &text[n..]; }
    let _ = digit.to_digit(16).is_none();
    let _ = digit.is_digit(11);
    let _ = text.bytes().skip(1).count();
    let _ = text.bytes().skip(n).next();
    let _ = text.chars().next();
    let _ = text.replace("x", "y");
    for (index, _) in text.chars().enumerate() { let _ = index; }
}
mod custom { pub struct Text; impl Text { pub fn replace(&self, _: &str, _: &str) -> String { String::new() } } }
fn custom() { let _ = custom::Text.replace("x", "x"); }
#[allow(clippy::manual_strip)]
fn suppressed(text: &str) { if text.starts_with("prefix") { let _ = &text[6..]; } }
#[deny(clippy::no_effect_replace)]
fn escalated(text: &str) { let _ = text.replace("x", "x"); }
#[clippy::msrv = "1.86"]
mod before {
    pub const fn old(c: char) -> bool { c.to_digit(8).is_some() }
    pub fn runtime(c: char) -> bool { c.to_digit(8).is_some() }
}
#[clippy::msrv = "1.87"]
const fn boundary(c: char) -> bool { c.to_digit(8).is_some() }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
fn quiet(text: &str, digit: char, n: usize) {
    let _ = text.find('/');
    let _ = text.find(|c| matches!(c, 'a' | '1'..='4'));
    if text.starts_with("prefix") { let _ = &text[n..]; }
    let _ = digit.to_digit(16).is_none();
    let _ = digit.is_digit(11);
    let _ = text.as_bytes().len().checked_add(1);
    let _ = text.as_bytes().iter().nth(n);
    let _ = text.chars().next();
    let _ = text.replace("x", "y");
    for (index, _) in text.char_indices() { let _ = index; }
}
mod custom { pub struct Text; impl Text { pub fn replace(&self, _: &str, _: &str) -> usize { 2 } } }
fn custom() { let _ = custom::Text.replace("x", "x"); }
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        original_driver = driver(root.parent, SOURCE, NAMES)
        clean_driver = driver(root.parent, CLEAN, NAMES)
        # The pinned driver checks the result type, including custom methods
        # returning a String. A same-named method returning usize is quiet.
        line = next(i for i, text in enumerate(SOURCE.splitlines(), 1) if text.startswith("fn custom()"))
        custom = [site for site in locations(original_driver).elements()
                  if site.line == line and site.lint == "clippy::no_effect_replace"]
        require("custom String result", [(23, "warning")],
                [(site.column, site.level) for site in custom])
        digit_calls = Counter(SOURCE.splitlines()[site.line - 1].strip().split("(")[0]
                              for site in locations(original_driver).elements()
                              if site.lint == "clippy::to_digit_is_some" and site.line > line)
        require("const is_digit boundary and old runtime", Counter(["pub fn runtime", "const fn boundary"]),
                digit_calls)
        observed = {site.lint for site in locations(original_driver)}
        require("nonempty original indexed driver", NAMES, observed)
        suppressed_line = SOURCE.splitlines().index('fn suppressed(text: &str) { if text.starts_with("prefix") { let _ = &text[6..]; } }') + 1
        if any(site.lint == "clippy::manual_strip" and site.line == suppressed_line for site in locations(original_driver)):
            raise ValueError("manual_strip allow suppression failed")
        escalated = [site for site in locations(original_driver) if site.lint == "clippy::no_effect_replace" and site.level == "error"]
        if len(escalated) != 1:
            raise ValueError(("no_effect_replace deny escalation", escalated))
        original = check(root, SOURCE, NAMES, original_driver)
        changed = check(root, CLEAN, NAMES, clean_driver)
        original_clippy = check(root, SOURCE, NAMES, original_driver, clippy=True)
        changed_clippy = check(root, CLEAN, NAMES, clean_driver, clippy=True)
        edits(root, (SOURCE, original), (CLEAN, changed))
        edits(root, (SOURCE, original_clippy), (CLEAN, changed_clippy), clippy=True)
        if locations(clean_driver):
            raise ValueError(("clean negative controls", locations(clean_driver)))
        print("observed", Counter({site.lint: count for site, count in locations(original_driver).items()}))


if __name__ == "__main__":
    main()
