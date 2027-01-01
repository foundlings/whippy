"""Check boxed return layouts, visibility, and return-type edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::unnecessary_box_returns"
SOURCE = """#![warn(clippy::unnecessary_box_returns)]
trait Produce {
    fn make(&self) -> Box<u16>;
}
struct Label;
impl Produce for Label {
    fn make(&self) -> Box<u16> { Box::new(3) }
}
impl Label {
    fn weight(&self) -> Box<u16> { Box::new(9) }
}
fn count() -> Box<usize> { Box::new(12) }
fn marker() -> Box<Label> { Box::new(Label) }
fn pass<T>(x: Box<Vec<T>>) -> Box<Vec<T>> { x }
pub fn visible() -> Box<i32> { Box::new(2) }
fn toolbox() -> Box<i8> { Box::new(1) }
fn text(x: Box<str>) -> Box<str> { x }
fn huge(x: Box<[u8; 8192]>) -> Box<[u8; 8192]> { x }
fn unknown<T>(x: Box<T>) -> Box<T> { x }
fn indirect() { let _ = || -> Box<i32> { Box::new(4) }; }
mod own {
    struct Box<T>(T);
    fn make() -> Box<u8> { Box(7) }
}
#[allow(clippy::unnecessary_box_returns)]
fn exempt() -> Box<i8> { Box::new(7) }
fn edge(x: Box<[u8; 128]>) -> Box<[u8; 128]> { x }
fn beyond(x: Box<[u8; 129]>) -> Box<[u8; 129]> { x }
fn main() {}
"""


def main():
    reversal(LINT, SOURCE, (3, 10, 12, 13, 14, 27),
             SOURCE.replace("fn count", "fn boxed_count"), (3, 10, 13, 14, 27),
             applicability="Unspecified")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
