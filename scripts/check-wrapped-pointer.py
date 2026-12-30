"""Compare pointer wrapper visibility and reference edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::transmute_ptr_to_ref"
SOURCE = """#![warn(clippy::transmute_ptr_to_ref)]
use std::mem::transmute;
#[derive(Clone, Copy)]
struct Address(*const u16);
impl std::ops::Add for Address {
    type Output = Self;
    fn add(self, _: Self) -> Self { self }
}
struct Named<'a> { raw: *const &'a u16 }
struct Slice(*const [u16]);
struct Number(usize);
mod fields {
    pub struct Visible(pub *const u16);
    pub struct Hidden(*const u16);
}
unsafe fn inspect(p: Address, q: Named<'_>, values: Slice, x: fields::Visible,
                  hidden: fields::Hidden, n: Number) {
    unsafe {
        let _: &u16 = transmute(p); // hit
        let _: &i16 = transmute(p); // hit
        let _: &&u16 = transmute(q); // hit
        let _ = transmute::<_, &[u16]>(values); // hit
        let _: &u16 = transmute(p + p); // hit
        let _: &u16 = transmute(x); // hit
        let _: &u16 = transmute(hidden);
        let _: &u16 = transmute(n);
    }
    {
        fn transmute(_: Address) -> &'static u16 { &0 }
        let _: &u16 = transmute(p);
    }
}
#[clippy::msrv = "1.37"]
unsafe fn old(p: Address, q: Named<'_>) {
    unsafe {
        let _ = transmute::<_, &u16>(p); // hit
        let _: &&u16 = transmute(q); // hit
    }
}
fn main() {}
"""
EDITED = SOURCE.replace("Visible(pub *const", "Visible(*const").replace("transmute(x); // hit", "transmute(x);")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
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
    require("pointer ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 8)
        changed = reference(folder, EDITED, 7)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
