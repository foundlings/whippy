"""Compare literal-only string return bounds with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::unnecessary_literal_bound"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::unnecessary_literal_bound)]
struct Holder<'a>(&'a str);
impl<'a> Holder<'a> {
    fn direct(&self) -> &str { "fixed" }
    fn explicit(&self, choose: bool) -> &str {
        if choose { return "first"; }
        "second"
    }
    fn field(&self) -> &str { self.0 }
    fn mixed(&self, choose: bool) -> &str {
        if choose { return self.0; }
        "fixed"
    }
    fn static_result(&self) -> &'static str { "fixed" }
    fn conditional_tail(&self, choose: bool) -> &str {
        if choose { "first" } else { "second" }
    }
    fn nested(&self) -> &str {
        fn inner<'b>(value: &'b str) -> &str { return value; }
        let _ = inner;
        let inner = || -> &str { self.0 };
        let _ = inner;
        "fixed"
    }
}
trait Label { fn label(&self) -> &str; }
impl Label for u8 { fn label(&self) -> &str { "label" } }
impl Holder<'_> { #[allow(clippy::unnecessary_literal_bound)]
fn suppressed(&self) -> &str { "fixed" }
#[deny(clippy::unnecessary_literal_bound)]
fn denied(&self) -> &str { "fixed" } }
fn main() {}
'''
EDITED = SOURCE.replace('fn direct(&self) -> &str { "fixed" }',
    'fn direct(&self) -> &str { self.0 }').replace(
    'fn label(&self) -> &str { "label" }', 'fn label(&self) -> &str { "changed" }')
EXPECTED = Counter([
    Finding(NAME, "main.rs", 5, 25, "warning"),
    Finding(NAME, "main.rs", 6, 41, "warning"),
    Finding(NAME, "main.rs", 19, 25, "warning"),
    Finding(NAME, "main.rs", 28, 40, "warning"),
    Finding(NAME, "main.rs", 32, 21, "error"),
])

with TemporaryDirectory(prefix="whippy-literal-bound-") as directory:
    reference_dir = Path(directory)
    root = package(reference_dir)
    original = driver(reference_dir, SOURCE, {NAME})
    changed = driver(reference_dir, EDITED, {NAME})
    require("literal-only return bounds", EXPECTED, locations(original))
    require("served return edits", Counter([
        Finding(NAME, "main.rs", 6, 41, "warning"),
        Finding(NAME, "main.rs", 19, 25, "warning"),
    Finding(NAME, "main.rs", 28, 40, "warning"),
        Finding(NAME, "main.rs", 32, 21, "error"),
    ]), locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, {NAME}, original, messages=True, clippy=compat)
        second = check(root, EDITED, {NAME}, changed, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
        default_source = SOURCE.replace("#![warn(clippy::unnecessary_literal_bound)]\n", "")
        default_driver = driver(reference_dir, default_source, {NAME})
        default_expected = Counter([Finding(NAME, "main.rs", 31, 21, "error")])
        check(root, default_source, {NAME}, default_driver, messages=True, clippy=compat)
        require("default allow with explicit deny", default_expected,
                locations(default_driver))
    print("Direct and explicit literal returns matched with fields, mixed exits, static and conditional guards.")
