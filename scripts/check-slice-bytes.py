"""Compare slice byte counts and reference depth."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::manual_slice_size_calculation"
SOURCE = """#![warn(clippy::manual_slice_size_calculation)]
use std::mem::size_of;
struct Tail { bytes: [u16] }
fn sample(v: Vec<u16>, tail: &Tail, array: [u16; 3]) {
    let data = v.as_slice();
    let once = &data;
    let twice = &once;
    let n = data.len();
    let width = size_of::<u16>();
    let _ = data.len() * size_of::<u16>(); // hit
    let _ = size_of::<u16>() * once.len(); // hit
    let _ = size_of::<u16>() * twice.len(); // hit
    let _ = n * width; // hit
    let _ = n * size_of::<u16>(); // hit
    let _ = data.len() * width; // hit
    let _ = tail.bytes.len() * size_of::<u16>(); // hit
    let _ = v.len() * size_of::<u16>();
    let _ = array.len() * size_of::<u16>();
    let _ = data.len() * size_of::<i16>();
    {
        fn size_of<T>() -> usize { 1 }
        let _ = data.len() * size_of::<u16>();
    }
}
#[clippy::msrv = "1.84"]
const fn old(s: &&[u16]) -> usize { s.len() * size_of::<u16>() }
fn main() {}
"""
EDITED = SOURCE.replace("n * size_of::<u16>(); // hit", "n * size_of::<u32>();")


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
    require("slice ranges, replacements and applicability", fixes, actual)
    return text, report


SHADOWED = """fn main() {
    let data: &[u16] = &[5, 6];
    let count = data.len();
    let data = [1u8; 2];
    let _ = count * std::mem::size_of::<u16>();
}
"""


def check_shadow(root, clippy):
    # The old receiver is no longer accessible at the replacement site.
    report = check(root, SHADOWED, set(), Counter(), clippy=clippy)
    edits = Counter(group for d in report["diagnostics"] if d["code"] == LINT
                    for group in scan_groups(d, lambda name: name))
    require("shadowed receiver edits", Counter(), edits)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 7)
        changed = reference(folder, EDITED, 6)
        root = package(folder)
        for clippy in (False, True):
            check_shadow(root, clippy)
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
