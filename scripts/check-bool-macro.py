"""Verify written Boolean comparisons across local macro edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::bool_comparison"
SOURCE = '''macro_rules! ordered { ($f:ident) => { $f() } }
macro_rules! m { ($f:ident) => { $f() } }
fn call() -> bool { true }
fn comparisons(value: bool) {
    let _ = false == m!(call);
    let _ = m!(call) == true;
    let _ = (false == m!(call)) as usize;
    let _ = (true == m!(call)) as usize;
    let _ = value < ordered!(call);
    let _ = ordered!(call) > value;
}
macro_rules! literal { () => { true } }
fn quiet(value: bool) {
    let _ = false == literal!();
    let _ = false == cfg!(unix);
    let _ = value <= ordered!(call);
    let _ = value == ordered!(call);
}
fn number() -> i32 { 7 }
fn negative(n: i32) { let _ = n < ordered!(number); }
fn main() {}
'''
CHANGED = SOURCE.replace("m { ($f:ident) => { $f() }", "m { ($f:ident) => { true }")


def reference(directory, source, lines):
    result = driver(directory, source, (NAME,))
    expected = Counter(Finding(NAME, "main.rs", line, 14 if line in (7, 8) else 13, "warning")
                       for line in lines)
    require("macro comparison decisions", expected, locations(result))
    return result


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        original = reference(directory, SOURCE, range(5, 11))
        changed = reference(directory, CHANGED, (9, 10))
        for profile in (False, True):
            before = check(root, SOURCE, (NAME,), original, clippy=profile)
            after = check(root, CHANGED, (NAME,), changed, clippy=profile)
            edits(root, (SOURCE, before), (CHANGED, after), clippy=profile)
    print("Local Boolean calls, literal edits and served reversals matched both profiles")


if __name__ == "__main__":
    main()
