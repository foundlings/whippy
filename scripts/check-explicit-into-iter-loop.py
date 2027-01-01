"""Compare original direct IntoIterator controls with pinned Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::explicit_into_iter_loop"
NAMES = {LINT}
SOURCE = """#![warn(clippy::explicit_into_iter_loop)]
#![allow(dead_code)]
fn generic<T>(values: &T)
where
    for<'a> &'a T: IntoIterator<Item = u8>,
{
    for _ in values.into_iter() {} // positive
}

struct Shared(u8);
impl IntoIterator for &Shared {
    type Item = u8;
    type IntoIter = std::iter::Once<u8>;
    fn into_iter(self) -> Self::IntoIter { std::iter::once(self.0) }
}

struct Mutable(u8);
impl IntoIterator for &mut Mutable {
    type Item = u8;
    type IntoIter = std::iter::Once<u8>;
    fn into_iter(self) -> Self::IntoIter { std::iter::once(self.0) }
}

struct Inherent;
impl Inherent {
    fn into_iter(self) -> std::ops::Range<u8> { 0..1 }
}

trait Similar { fn into_iter(self) -> std::ops::Range<u8>; }
struct Custom;
impl Similar for Custom {
    fn into_iter(self) -> std::ops::Range<u8> { 0..1 }
}

fn main() {
    let owned = vec![1_u8, 3];
    for _ in owned.into_iter() {} // positive
    let mut shared = Shared(3);
    for _ in shared.into_iter() {} // positive
    let borrow = &shared;
    for _ in borrow.into_iter() {} // positive
    let twice = &&shared;
    for _ in twice.into_iter() {}
    let unique = &mut shared;
    for _ in unique.into_iter() {} // positive
    let mut mutable = Mutable(5);
    for _ in mutable.into_iter() {} // positive
    let borrow = &mut mutable;
    for _ in borrow.into_iter() {} // positive
    for _ in Inherent.into_iter() {}
    for _ in Custom.into_iter() {}
    for _ in dbg!([1_u8, 2]).into_iter() {} // expanded
}
"""


BLOCK_SOURCE = """#![warn(clippy::explicit_into_iter_loop)]

fn owned() {
    struct Batch;

    impl IntoIterator for Batch {
        type Item = u8;
        type IntoIter = std::iter::Once<u8>;

        fn into_iter(self) -> Self::IntoIter {
            std::iter::once(1)
        }
    }

    let source = Batch;
    for _ in source.into_iter() {} // positive
}

fn referenced() {
    struct Batch;

    impl IntoIterator for &Batch {
        type Item = u8;
        type IntoIter = std::iter::Once<u8>;

        fn into_iter(self) -> Self::IntoIter {
            std::iter::once(2)
        }
    }

    let source = Batch;
    for _ in source.into_iter() {} // positive
    let shared = &source;
    for _ in shared.into_iter() {} // positive
    let mut owned = Batch;
    let unique = &mut owned;
    for _ in unique.into_iter() {} // positive
}

fn competing_method() {
    trait CustomIntoIter {
        fn into_iter(self) -> std::iter::Once<u8>;
    }
    struct Batch;
    impl CustomIntoIter for Batch {
        fn into_iter(self) -> std::iter::Once<u8> { std::iter::once(3) }
    }
    impl IntoIterator for &Batch {
        type Item = u8;
        type IntoIter = std::iter::Once<u8>;
        fn into_iter(self) -> Self::IntoIter { std::iter::once(4) }
    }
    let source = Batch;
    for _ in source.into_iter() {}
}

fn main() {
    owned();
    referenced();
    competing_method();
}
"""


def pinned(folder, source, level):
    ranges = Counter()
    groups = Counter()
    reference = driver(folder, source, NAMES, primary_ranges=ranges, suggestions=groups)
    lines = source.splitlines()
    expected = Counter(
        (number, "error" if level == "deny" else "warning")
        for number, line in enumerate(lines, 1)
        if level != "allow" and line.endswith("// positive")
    )
    filtered = Counter({
        (site, message): count
        for (site, message), count in reference.items()
        if not lines[site.line - 1].endswith("// expanded")
    })
    require("pinned direct loop sites", expected,
            Counter((site.line, site.level) for site in locations(filtered).elements()))
    allowed = set(locations(filtered))
    scoped_ranges = Counter({key: count for key, count in ranges.items() if key[0] in allowed})
    scoped_groups = Counter({group: count for (site, group), count in groups.items() if site in allowed})
    require("one pinned edit per loop", sum(expected.values()), sum(scoped_groups.values()))
    return filtered, scoped_ranges, scoped_groups


def scanned(root, source, oracle, clippy):
    diagnostics, ranges, groups = oracle
    report = check(root, source, NAMES, diagnostics, clippy=clippy)
    require("whole direct-call ranges", ranges, primary_ranges(report, NAMES))
    actual = Counter(group for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda path: path))
    require("exact iterator replacements", groups, actual)
    return report


def apply(source, groups):
    lines = source.splitlines(keepends=True)
    for _, (line, start), (end_line, end), replacement, applicability in sorted(
            (part for group in groups for part in group), reverse=True):
        if line != end_line or applicability != "MachineApplicable":
            raise ValueError("unexpected pinned iterator edit")
        current = lines[line - 1]
        lines[line - 1] = (current[:start - 1] + replacement + current[end - 1:]).replace(
            "// positive", "// repaired")
    return "".join(lines)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for control in (SOURCE, BLOCK_SOURCE):
            for level in ("warn", "deny", "allow"):
                source = control.replace("#![warn(", f"#![{level}(", 1)
                oracle = pinned(folder, source, level)
                for clippy in (False, True):
                    original = scanned(root, source, oracle, clippy)
                    if level == "warn":
                        updated = apply(source, oracle[2])
                        repaired = scanned(root, updated, pinned(folder, updated, level), clippy)
                        edits(root, (source, original), (updated, repaired), clippy=clippy)
    print("Explicit IntoIterator spans, replacements and served reversals matched.")


if __name__ == "__main__":
    main()
