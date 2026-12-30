"""Compare unsigned NonZero operators and MSRV boundaries."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::needless_nonzero_get"
SOURCE = """#![warn(clippy::needless_nonzero_get)]
use std::num::NonZero;
struct Custom;
impl Custom { fn get(&self) -> u16 { 4 } }
fn sample(mut n: u16, d: NonZero<u16>, r: &NonZero<u16>, signed: NonZero<i16>) {
    let _ = n / d.get(); // hit
    let _ = n % d /* keep */ .get(); // hit
    n /= d.get(); // hit
    n %= d.get(); // hit
    let _ = n / r.get();
    let _ = &n % d.get();
    let _ = 4i16 / signed.get();
    let _ = n / Custom.get();
    let _ = d.get() / n;
}
const fn fixed(n: u16, d: NonZero<u16>) -> u16 { n / d.get() }
#[clippy::msrv = "1.50"]
fn early(n: u16, d: NonZero<u16>) { let _ = n / d.get(); }
#[clippy::msrv = "1.51"]
fn supported(n: u16, d: NonZero<u16>) {
    let _ = n % d.get(); // hit
}
#[clippy::msrv = "1.78"]
fn old(mut n: u16, d: NonZero<u16>) { n %= d.get(); }
#[clippy::msrv = "1.79"]
fn boundary(mut n: u16, d: NonZero<u16>) {
    n /= d /* review */ .get(); // hit
}
fn main() {}
"""
EDITED = SOURCE.replace("1.79", "1.78").replace("/* review */ .get(); // hit", "/* review */ .get();")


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
    require("removal ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 6)
        changed = reference(folder, EDITED, 5)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
