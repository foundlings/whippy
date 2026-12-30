"""Compare known iterator lengths and counts."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::iter_out_of_bounds"
SOURCE = """#![warn(clippy::iter_out_of_bounds)]
struct Custom;
impl Custom {
    fn skip(self, _: usize) {}
    fn take(self, _: usize) {}
}
fn opaque() -> impl Iterator<Item=i32> { std::iter::empty() }
fn main() {
    let values = [1, 2, 3];
    let count = 4;
    let empty = std::iter::empty::<i32>;
    for _ in values.iter().skip(count) {} // hit
    for _ in (&&[1, 2]).iter().take(3).enumerate() {} // hit
    for _ in [1; 4].iter().skip(5) {} // hit
    for _ in vec![1, 2].iter().skip(3) {} // hit
    for _ in vec![3; 2].iter().take(3) {} // hit
    for _ in empty().take(1) {} // hit
    for _ in std::iter::once(4).skip(2) {} // hit
    for _ in [1, 2].iter().take(3) {} // hit
    for _ in values.iter().take(3) {}
    for _ in values.iter().skip(2) {}
    for _ in [1; 4].iter().skip(4) {}
    for _ in opaque().skip(1) {}
    Custom.skip(10);
    Custom.take(10);
    let mut n = 6;
    n -= 5;
    for _ in values.iter().skip(n) {}
    macro_rules! vec { ($x:expr) => { std::vec![$x; 5] } }
    for _ in vec![1].iter().skip(2) {}
}
"""
EDITED = SOURCE.replace("let count = 4;", "let count = 3;").replace("skip(count) {} // hit", "skip(count) {}")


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
    require("unexpected iterator edits", fixes, actual)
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
