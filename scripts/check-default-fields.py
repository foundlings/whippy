"""Compare field assignment groups after default initialization."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::field_reassign_with_default"
SOURCE = """#![warn(clippy::field_reassign_with_default)]
#[derive(Default)]
struct Pair<T> { a: T, b: T }
#[derive(Default)]
struct Guard { x: u8, y: bool }
impl Drop for Guard { fn drop(&mut self) {} }
#[derive(Default)]
struct Owned { x: u8, y: String }
impl Drop for Owned { fn drop(&mut self) {} }
mod hidden {
    #[derive(Default)]
    pub struct Private { pub x: u8, y: u8 }
}
struct Fake { x: i32 }
impl Fake { fn default() -> Self { Self { x: 2 } } }
fn main() {
    let mut p: Pair<i32> = Default::default();
    p.a = 1; // hit
    p.b = 9;
    let mut q = Pair::<u16>::default();
    q.b = 5; // hit
    q.b = 6;
    let mut g = Guard::default();
    g.x = 1; // hit
    let mut v: Pair<Vec<u8>> = Default::default();
    v.a = vec![2]; // hit
    let mut b: Pair<bool> = Default::default();
    b.b = Default::default(); // hit
    let mut o = Owned::default();
    o.x = 1;
    let mut h = hidden::Private::default();
    h.x = 2;
    let mut t: (u8,u8) = Default::default();
    t.0 = 1;
    let mut f = Fake::default();
    f.x = 1;
    let mut i: Pair<u8> = Default::default();
    let stop = 2;
    i.a = stop;
    let mut dep = Pair::<u32>::default();
    dep.a = 2;
    dep.b = dep.a;
}
"""
EDITED = SOURCE.replace("p.a = 1; // hit", "p.a = p.b;")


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
    require("unexpected field edits", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 5)
        changed = reference(folder, EDITED, 4)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
