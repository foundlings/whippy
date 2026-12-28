"""Compare successful Result returns with compiler visibility and exit checks."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::unnecessary_wraps"
SOURCE = """#![allow(dead_code, unused_variables)]
#![warn(clippy::unnecessary_wraps)]
type Outcome<T> = Result<T, String>;
fn with_database<T>(f: impl FnOnce() -> T) -> T { f() }
#[test]
fn inspect() -> Result<(), String> {
    let mut seen = Vec::new();
    for n in 1..3 { seen.push(n); }
    assert_eq!(seen, [1, 2]);
    Ok(())
}
mod local {
    pub struct Tracker;
    impl Tracker {
        #[deny(clippy::unnecessary_wraps)]
        pub fn label(&self) -> super::Outcome<String> {
            Ok(super::with_database(|| format!("{}", 7)))
        }
        pub fn fail(&self) -> super::Outcome<String> { Err(String::new()) }
    }
}
pub struct Visible;
impl Visible {
    pub fn api(&self) -> Outcome<u8> { Ok(8) }
}
pub fn published() -> Result<u8, String> { Ok(4) }
fn can_fail(value: Outcome<bool>) -> Outcome<()> { assert!(value?); Ok(()) }
fn propagate(value: Outcome<u8>) -> Outcome<u8> { Ok(value?) }
fn early(value: bool) -> Outcome<u8> { if value { return Err(String::new()) } Ok(1) }
trait Convert {
    fn convert(&self) -> Outcome<u8> { Ok(5) }
}
impl Convert for Visible {
    fn convert(&self) -> Outcome<u8> { Ok(5) }
}
mod shadow {
    macro_rules! assert_eq { ($a:expr, $b:expr) => { if $a != $b { return Err(String::new()) } } }
    pub fn compare(a: u8, b: u8) -> Result<(), String> { assert_eq!(a, b); Ok(()) }
}
#[allow(clippy::unnecessary_wraps)]
fn suppressed() -> Outcome<u8> { Ok(9) }
fn main() {
    let _cb = || -> Outcome<String> { Ok(String::new()) };
}
"""
EDITED = SOURCE.replace(
    "Ok(())", "if seen.is_empty() { return Err(String::new()); }\n    Ok(())", 1
).replace('Ok(super::with_database(|| format!("{}", 7)))', 'Err(String::new())')
EXPECTED = Counter([
    Finding(NAME, "main.rs", 6, 1, "warning"),
    Finding(NAME, "main.rs", 16, 9, "error"),
])

with TemporaryDirectory(prefix="whippy-wrappers-") as directory:
    reference_dir = Path(directory)
    root = package(reference_dir)
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[[bin]]", "[[test]]").replace("test=false", ""))
    original = driver(reference_dir, SOURCE, {NAME}, test_target="main.rs")
    changed = driver(reference_dir, EDITED, {NAME}, test_target="main.rs")
    require("success-only methods and tests", EXPECTED, locations(original))
    require("error path added", Counter(), locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, {NAME}, original, messages=True, clippy=compat)
        second = check(root, EDITED, {NAME}, changed, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
    print("Two success-only Result sites matched with exported, trait, shadow and propagation guards.")
