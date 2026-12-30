"""Compare by-value receivers on inherent and trait methods."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::wrong_self_convention"
SOURCE = """#![warn(clippy::wrong_self_convention)]
struct Record(String);
impl Record {
    fn as_text(self) {} // hit
    pub fn is_ready(self) {} // hit
    fn to_number(self) -> usize { 3 } // hit
    fn as_borrowed(&self) {}
    fn is_empty(&self) -> bool { false }
    fn to_string_view(&self) {}
    fn isolate(self) {}
    #[allow(clippy::wrong_self_convention)]
    fn as_hidden(self) {}
}
#[derive(Clone, Copy)]
struct Index(u32);
impl Index {
    fn as_text(self) {}
    fn is_ready(self) {}
    fn to_number(self) {}
}
#[derive(Clone)]
struct Token(u32);
impl Copy for Token {}
impl Token {
    fn as_text(self) {}
    fn to_number(self) {}
}
trait Small: Copy {
    fn is_ready(self);
    fn as_text(self) {}
}
trait Inspect: Sized {
    fn as_string(self); // hit
    fn is_valid(self); // hit
    fn as_index(self) {} // hit
    fn is_present(self) {} // hit
    fn to_number(self) {}
}
impl Inspect for Record {
    fn as_string(self) {}
    fn is_valid(self) {}
}
fn main() {}
"""
EDITED = SOURCE.replace("fn as_text(self) {} // hit", "fn as_text(&self) {}")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", Counter(), fixes)
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("unexpected receiver edits", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 7)
        changed = reference(folder, EDITED, 6)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
