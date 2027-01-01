from pathlib import Path
from tempfile import TemporaryDirectory
from collections import Counter
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require


SOURCE = """#![warn(clippy::volatile_composites)]
#[repr(C)]
#[derive(Clone, Copy)]
struct Registers { first: u32, second: u32 }
#[repr(transparent)]
struct Transparent(u32);
struct Empty;
struct NonNull;
impl NonNull { fn read_volatile(&self) -> Registers { Registers { first: 0, second: 1 } } }
fn read_volatile(_: *const Registers) {}
fn access(ptr: *mut Registers, value: Registers, raw: std::ptr::NonNull<Registers>) {
    unsafe {
        ptr.write_volatile(value);
        let _ = ptr.read_volatile();
        std::ptr::write_volatile(ptr, value);
        let _ = std::ptr::read_volatile(ptr);
        core::ptr::write_volatile(ptr, value);
        let _ = core::ptr::read_volatile(ptr);
        raw.write_volatile(value);
        let _ = raw.read_volatile();
    }
    read_volatile(ptr);
    let _ = NonNull.read_volatile();
}
fn excluded<T>(p: *mut T, z: *const Empty, s: *const u32, t: *const Transparent, h: *const *const u8) {
    unsafe {
        let _ = p.read_volatile();
        let _ = z.read_volatile();
        let _ = s.read_volatile();
        let _ = t.read_volatile();
        let _ = h.read_volatile();
    }
}
fn main() {}
"""
REVISED = SOURCE.replace('ptr: *mut Registers, value: Registers, raw: std::ptr::NonNull<Registers>', 'ptr: *mut u32, value: u32, raw: std::ptr::NonNull<u32>').replace('    read_volatile(ptr);','    read_volatile(ptr.cast());')
NAMES = {"clippy::volatile_composites"}


def compare(folder, root, source, lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, NAMES, primary_ranges=ranges, suggestions=suggestions)
    require("pinned positive lines", Counter(lines), Counter(site.line for site, _ in expected.elements()))
    require("no reference edits", Counter(), suggestions)
    report = check(root, source, NAMES, expected, messages=True, clippy=True)
    require("complete primary spans", ranges, primary_ranges(report, NAMES))
    actual = [group for row in report["diagnostics"] if row["code"] in NAMES
              for group in scan_groups(row, lambda path: path)]
    require("no volatile edits", [], actual)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, range(13, 21))
        revised = compare(folder, root, REVISED, ())
        edits(root, (SOURCE, original), (REVISED, revised), clippy=True)


if __name__ == "__main__":
    main()
