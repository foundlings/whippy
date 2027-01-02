"""Compare copied self, boxed records and same-source range endpoints."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::unnecessary_struct_initialization"
SOURCE = """#![warn(clippy::unnecessary_struct_initialization)]
#[derive(Copy)]
struct Point { x: u8 }
impl Clone for Point {
    fn clone(&self) -> Self { Self { ..*self } }
}
struct Plain { x: u8 }
impl Clone for Plain {
    fn clone(&self) -> Self { Self { ..*self } }
}
struct Entry { value: String }
struct Bounds { start: u8, end: u8 }
#[deny(clippy::unnecessary_struct_initialization)]
fn rebuild() {
    let _owned = &mut Entry { ..*Box::new(Entry { value: String::new() }) };
    let _copy = &mut Point { ..*Box::new(Point { x: 3 }) };
    let span = 2..9;
    let _same = span.start..span.end;
}
fn quiet(first: std::ops::Range<u8>, second: std::ops::Range<u8>, custom: Bounds, borrowed: &std::ops::Range<u8>) {
    let _mixed = first.start..second.end;
    let _custom = custom.start..custom.end;
    let _ref = borrowed.start..borrowed.end;
    #[allow(clippy::unnecessary_struct_initialization)]
    let _quiet = first.start..first.end;
}
fn borrowed_temporary(range: std::ops::Range<u8>) {
    let _value = &mut (range.start..range.end);
}
fn main() {}
"""
EDITED = SOURCE.replace("span.start..span.end", "span")
REPAIRED = EDITED.replace("Self { ..*self }", "*self", 1)
REPAIRED = REPAIRED.replace("Entry { ..*Box::new(Entry { value: String::new() }) }",
                            "*Box::new(Entry { value: String::new() })")
REPAIRED = REPAIRED.replace("Point { ..*Box::new(Point { x: 3 }) }", "*Box::new(Point { x: 3 })")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (5, 15, 16, 18), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (5, 15, 16), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
