"""Compare integer annotation and const function diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, package, primary_ranges, require

CASES = {
'needless_type_cast': """#![warn(clippy::needless_type_cast)]
fn concrete(x: i32) -> i32 { x }
fn generic<T>(x: T) -> T { x }
fn main() {
    let a: u8 = 10;
    let _ = a as i32 + 2;
    let _ = a as i32 * 5;
    let b: u8 = 3;
    let _ = b as usize;
    let c: u8 = 4;
    let _ = concrete(c as i32);
    let _ = concrete(c as i32);
    let d: u8 = 1;
    let _ = generic(d as i32);
    let _ = generic(d as i32);
    let e: u8 = 1;
    let _ = e as i32;
    let _ = e as i64;
    let m: u8 = 2;
    let _ = m as i32;
    let _ = m + 1;
    let n: u8 = 3;
    let _ = n as i32;
    let _ = (n as i32).checked_add(4);
    let x: u8 = 5;
    let _ = x + 1;
    let x: u8 = 6;
    let _ = x as i32;
    let _ = x as i32;
    let v: u8 = 1;
    let _ = v as i32;
    println!("{v}");
    let y: u8 = 3;
    let _ = generic(y as i32 + 1);
    let _ = y as i32;
    let z: u8 = 4;
    let _ = Some(z as i32);
    let _ = z as i32;
}
""",
'missing_const_for_fn': """#![warn(clippy::missing_const_for_fn)]
fn value() -> i32 { 3 }
pub fn local() -> u8 { let x = 4; x }
unsafe fn raw() -> u32 { 8 }
fn identity<T>(v: T) -> T { v }
fn lifetime<'a>(v: &'a str) -> &'a str { v }
fn empty() {}
const fn done() -> i32 { 8 }
fn with_const<const N: usize>() -> usize { N }
fn dynamic() -> usize { std::env::args().len() }
trait Tr { fn associated() -> i32 { 3 } }
#[clippy::msrv = "1.45"]
fn legacy() -> i32 { 9 }
#[test]
fn unit_test() {}
#[cfg(test)]
fn test_helper() {}
fn opaque(value: impl Copy) -> impl Copy { value }
fn main() {}
""",
}
def apply_groups(source, groups, applicability):
    starts = [0]
    for line in source.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))
    replacements = []
    for site, group in groups.elements():
        (path, (line, column), (end_line, end_column), text, kind), = group
        require("edit location and applicability", ("main.rs", site.line, applicability),
                (path, line, kind))
        replacements.append((starts[line - 1] + column - 1,
                             starts[end_line - 1] + end_column - 1, text))
    for start, end, text in sorted(replacements, reverse=True):
        source = source[:start] + text + source[end:]
    return source


def compare(folder, root, source, lint, lines):
    names = {lint}
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, names, primary_ranges=ranges, suggestions=suggestions)
    require("pinned positive lines", Counter(lines),
            Counter(site.line for site, _ in expected.elements()))
    require("one suggestion per diagnosis", len(lines), suggestions.total())
    report = check(root, source, names, expected, messages=True, clippy=True)
    require("complete primary ranges", ranges, primary_ranges(report, names))
    actual = Counter(
        (Finding(lint, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == lint
        for group in scan_groups(row, lambda path: path)
    )
    require("exact replacements and applicability", suggestions, actual)
    return report, actual


def check_narrowing():
    # The pinned driver suggests a type that cannot represent this initializer.
    source = """#![warn(clippy::needless_type_cast)]
fn main() {
    let big: u32 = 300;
    let _ = big as u8;
    let _ = big as u8;
}
"""
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        names = {"clippy::needless_type_cast"}
        groups = Counter()
        driver(folder, source, names, suggestions=groups)
        require("pinned narrowing edit", [("main.rs", (3, 14), (3, 17), "u8", "MachineApplicable")],
                [edit for _, group in groups.elements() for edit in group])
        check(root, source, names, Counter(), messages=True, clippy=True)


def main():
    check_narrowing()
    for lint, source, lines, kind in (
        ("clippy::needless_type_cast", CASES["needless_type_cast"], (5, 8, 10, 22, 27), "MachineApplicable"),
        ("clippy::missing_const_for_fn", CASES["missing_const_for_fn"], (2, 3, 4, 5, 6, 7), "MachineApplicable"),
    ):
        with TemporaryDirectory(dir="scratch") as directory:
            folder = Path(directory).resolve()
            root = package(folder)
            original, groups = compare(folder, root, source, lint, lines)
            changed = apply_groups(source, groups, kind)
            fixed, _ = compare(folder, root, changed, lint, ())
            edits(root, (source, original), (changed, fixed), clippy=True)


if __name__ == "__main__":
    main()
