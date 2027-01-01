from pathlib import Path
from tempfile import TemporaryDirectory
from collections import Counter
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require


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
        Custom.write_volatile(PlainEnum::A);
    }
}
struct Custom;
impl Custom { fn write_volatile(self, _: PlainEnum) {} }
fn main() {}
"""
NAMES = {"clippy::volatile_composites"}
POSITIVE_LINES = (13, 16, 17)
REVISED = SOURCE.replace("enum PlainEnum", "#[repr(C)] enum PlainEnum")


def compare(folder, root, text, lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, text, NAMES, primary_ranges=ranges, suggestions=suggestions)
    require("pinned enum positive lines", Counter(lines),
            Counter(site.line for site, _ in expected.elements()))
    require("no reference edits", Counter(), suggestions)
    report = check(root, text, NAMES, expected, messages=True, clippy=True)
    require("complete primary spans", ranges, primary_ranges(report, NAMES))
    actual = [group for row in report["diagnostics"] if row["code"] in NAMES
              for group in scan_groups(row, lambda path: path)]
    require("no volatile edits", [], actual)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, POSITIVE_LINES)
        revised = compare(folder, root, REVISED, (16, 17))
        edits(root, (SOURCE, original), (REVISED, revised), clippy=True)
        generic = SOURCE.replace("Custom.write_volatile(PlainEnum::A);",
                                 "generic.write_volatile(Generic::Empty);")
        reference = driver(folder, generic, NAMES)
        require("known generic gap", Counter((*POSITIVE_LINES, 19)),
                Counter(site.line for site, _ in reference.elements()))
        check(root, generic, NAMES, Counter({key: n for key, n in reference.items()
                                            if key[0].line != 19}), messages=True, clippy=True)


if __name__ == "__main__":
    main()
