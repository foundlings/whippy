"""Check exact same-source replacements and borrowing exclusions."""
from ordered_controls import reversal

LINT = "clippy::unnecessary_struct_initialization"
SOURCE = """#![warn(clippy::unnecessary_struct_initialization)]
struct Entry { left: String, right: String }
struct Other { left: String, right: String }
#[derive(Clone, Copy)]
struct Pair { count: u16 }
fn rebuild(first: Entry, second: Entry, third: Entry, fourth: Entry, mut fifth: Entry) {
    let _base = Entry { ..first };
    let _fields = Entry { left: second.left, right: second.right };
    let _mixed_update = Entry { left: third.left, ..third };
    let _shared = &Entry { ..fourth };
    let _exclusive = &mut Entry { ..fifth };
}
fn quiet(one: Entry, two: Entry, three: Entry, four: Entry, five: Entry, pair: Pair) {
    let _mixed = Entry { left: one.left, right: two.right };
    let _swapped = Entry { left: three.right, right: three.left };
    let _other = Other { left: four.left, right: four.right };
    let _immutable = &mut Entry { ..five };
    let copy = &Pair { ..pair };
    assert_eq!(copy.count, pair.count);
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (7, 8, 9, 10, 11)
    changed = SOURCE.replace("Entry { ..first }", "first", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
