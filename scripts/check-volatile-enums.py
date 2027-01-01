from pathlib import Path
from tempfile import TemporaryDirectory
from collections import Counter
from project_edits import scan_groups
from rule_controls import check, driver, package, primary_ranges, require


SOURCE = """#![warn(clippy::volatile_composites)]
enum PlainEnum { A = 1, B = 2, C = 3 }
#[repr(u32)] enum FixedEnum { A = 1, B = 2, C = 3 }
#[repr(C)] enum CEnum { A = 1, B = 2, C = 3 }
enum SumType { A(String), B(u32), C }
#[repr(C)] enum ReprSumType { A(String), B(u32), C }
enum Single { Only }
enum Generic<T> { Value(T), Empty }
fn f(plain: *mut PlainEnum, fixed: *mut FixedEnum, c_like: *mut CEnum,
     sum: *mut SumType, repr_sum: *mut ReprSumType, single: *mut Single,
     generic: *mut Generic<u32>) {
    unsafe {
        plain.write_volatile(PlainEnum::A);
        fixed.write_volatile(FixedEnum::A);
        c_like.write_volatile(CEnum::A);
        sum.write_volatile(SumType::C);
        repr_sum.write_volatile(ReprSumType::C);
        single.write_volatile(Single::Only);
        generic.write_volatile(Generic::Empty);
    }
}
fn main() {}
"""
NAMES = {"clippy::volatile_composites"}
POSITIVE_LINES = (20, 23, 24)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        ranges, suggestions = Counter(), Counter()
        expected = driver(folder, SOURCE, NAMES, primary_ranges=ranges, suggestions=suggestions)
        require("pinned enum positive lines", Counter(POSITIVE_LINES),
                Counter(site.line for site, _ in expected.elements()))
        require("no reference edits", Counter(), suggestions)
        report = check(root, SOURCE, NAMES, expected, messages=True, clippy=True)
        require("complete primary spans", ranges, primary_ranges(report, NAMES))
        actual = [group for row in report["diagnostics"] if row["code"] in NAMES
                  for group in scan_groups(row, lambda path: path)]
        require("no volatile edits", [], actual)


if __name__ == "__main__":
    main()
