"""Check inclusive range edits at independent argument positions."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::range_plus_one"
SOURCE = """#![warn(clippy::range_plus_one)]
fn consume<T: Iterator<Item = u32>>(_: T) {}
fn paired<T: Iterator<Item = u32>>(_: T, _: T) {}
fn fixed(_: std::ops::Range<u32>) {}
struct Buffer;
impl Buffer { fn drain(&mut self, _: std::ops::Range<usize>) {} }
fn direct() {
    consume(2..7 + 1);
    consume({ 3..8 + 1 });
}
#[deny(clippy::range_plus_one)]
fn edit(mut data: Vec<u8>) {
    data.drain(1..4 + 1);
}
fn quiet(mut custom: Buffer, flag: bool) {
    custom.drain(0..5 + 1);
    paired(2..7 + 1, 0..9);
    fixed(1..3 + 1);
    consume(if flag { 1..7 } else { 1..6 + 1 });
    #[allow(clippy::range_plus_one)]
    consume(1..2 + 1);
}
fn main() {}
"""
EDITED = SOURCE.replace("2..7 + 1", "2..=7", 1)
REPAIRED = EDITED.replace("3..8 + 1", "3..=8", 1)
REPAIRED = REPAIRED.replace("1..4 + 1", "1..=4", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (8, 9, 13), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (9, 13), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
            fixture = Path(__file__).with_name("fixtures") / "range_call_arguments.rs"
            compare(folder, root, LINT, fixture.read_text(), (8, 10, 12), companions=0,
                    applicability="MachineApplicable", clippy=profile)
