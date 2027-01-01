"""Compare raw field projections and direct reborrows against Clippy."""
from project_edits import scan_groups
from pathlib import Path
from tempfile import TemporaryDirectory
from collections import Counter
from rule_controls import check, driver, edits, package, primary_ranges, require
SOURCE = """#![warn(clippy::multiple_unsafe_ops_per_block)]
struct Leaf { x:i32 }
struct Record { leaf: Leaf }
static mut SLOT:Record=Record{leaf:Leaf{x:1}};
unsafe fn touch(){}
fn sample(ptr:*mut Record, mut own:Record, leaf:*mut Leaf){
    unsafe { touch(); let _ = &raw mut (*leaf).x; }
    unsafe { touch(); let _ = &raw const (*ptr).leaf.x; }
    unsafe { touch(); let _ = &raw mut SLOT.leaf.x; }
    unsafe { touch(); let _ = &raw mut own.leaf.x; }
    unsafe { touch(); let _ = &raw mut *ptr; }
    unsafe { touch(); let _ = &raw mut SLOT; }
    unsafe { let _ = &raw mut (*ptr).leaf.x; }
}
fn main(){}
"""

LINT = "clippy::multiple_unsafe_ops_per_block"
NAMES = {LINT}


def compare(folder, root, source, lines):
    spans, suggestions = Counter(), Counter()
    oracle = driver(folder, source, NAMES, primary_ranges=spans, suggestions=suggestions)
    require("unsafe blocks", Counter(lines), Counter(site.line for site, _ in oracle.elements()))
    require("exact operation counts", {"this `unsafe` block contains 2 unsafe operations, expected only one"},
            {msg for _, msg in oracle})
    require("no driver edits", Counter(), suggestions)
    report = check(root, source, NAMES, oracle, messages=True, clippy=True)
    require("exact unsafe block ranges", spans, primary_ranges(report, NAMES))
    require("no Whippy edits", [], [group for row in report["diagnostics"] if row["code"] == LINT
                                    for group in scan_groups(row, lambda path: path)])
    return report


def main():
    with TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, (7, 8, 9))
        changed = SOURCE.replace("&raw const (*ptr).leaf.x", "&raw const *ptr")
        after = compare(folder, root, changed, (7, 9))
        edits(root, (SOURCE, original), (changed, after), clippy=True)


if __name__ == "__main__":
    main()
