"""Compare grouped borrow edits and competing receiver methods."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::needless_borrow"
SOURCE = """#![warn(clippy::needless_borrow)]
enum Either<'a> { Left(&'a u8), Right(&'a u8) }
fn take(_: &u8) {}
fn double(_: &&u8) {}
fn param(&ref n: &&u8) { take(*n); } // hit
fn keep(&ref n: &&u8) { double(n); }
fn cases(input: Option<&u8>, pair: Either<'_>, value: &u8) {
    match input { Some(ref n) => take(n), None => () } // hit
    match input { Some(ref n) => double(n), None => () }
    match input { Some(ref n) => take(*n), None => () } // hit
    match input { Some(ref n) => { take(*n); double(n); }, None => () }
    let (ref item,) = (value,); // hit
    take(*item);
    let item = &value;
    double(item);
    let (ref kept,) = (value,);
    double(kept);
    match pair { Either::Left(ref n) | Either::Right(ref n) => take(*n) } // hit
    match pair { Either::Left(ref n) | Either::Right(ref n) => double(n) }
    let _ = |&ref n: &&u8| take(n); // hit
    let _ = |&ref n: &&u8| double(n);
}
trait Read { fn read(&self) {} }
trait Move { fn read(self, byte: u8); }
struct Simple;
struct Named;
struct Other;
impl Read for Simple {}
impl Read for Named {}
impl Read for Other {}
impl Named { fn read(self, _: u8) {} }
impl Move for Other { fn read(self, _: u8) {} }
fn main() {
    (&Simple).read(); // hit
    (&Named).read();
    (&Other).read();
}
"""
EDITED = SOURCE.replace("take(n), None => () } // hit", "double(n), None => () }")


def reference(folder, text, count):
    fixes = Counter()
    companions = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes,
                      paired_primary=(LINT, companions), companion_count={0, 1})
    require("or-pattern companion", Counter((i, line.rindex("ref n") + 1)
            for i, line in enumerate(text.splitlines(), 1)
            if "Either::Right" in line and line.endswith("// hit")), companions)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", locations(expected), Counter(s for s, _ in fixes.elements()))
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("borrow ranges, replacements and applicability", fixes, actual)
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
