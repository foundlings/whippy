"""Check discarded collection operations and reads that observe their results."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::collection_is_never_read"
SOURCE = """#![warn(clippy::collection_is_never_read)]
fn ignored() {
    let values = vec![1, 2, 3];
    values.is_empty();
}
#[deny(clippy::collection_is_never_read)]
fn cleared() {
    let mut values = vec![1, 2, 3];
    values.reverse();
    let _: () = values.clear();
}
fn overwritten() {
    let mut value = Some(true);
    value.insert(false);
}
fn inspected() -> bool {
    let values = vec![1, 2, 3];
    values.is_empty()
}
fn inserted() -> bool {
    let mut value = Some(true);
    *value.insert(false)
}
fn later() {
    let mut values = vec![1, 2];
    values.reverse();
    let _: () = values.clear();
    drop(values);
}
fn capture() {
    let values = vec![1, 2];
    values.is_empty();
    println!("{values:?}");
}
trait Extra { fn insert(&mut self, value: bool); }
impl Extra for Vec<u8> { fn insert(&mut self, _: bool) {} }
fn extension() {
    let mut values = vec![1u8, 2];
    Extra::insert(&mut values, false);
}
struct Fake;
impl Fake { fn is_empty(&self) -> bool { true } }
fn custom() { let values = Fake; values.is_empty(); }
#[allow(clippy::collection_is_never_read)]
fn quiet() { let values = vec![1, 2]; values.is_empty(); }
fn main() {}
"""
EDITED = SOURCE.replace("values.is_empty();", "let _empty = values.is_empty();", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (3, 8, 13), companions=0,
                             applicability=None, clippy=profile)
            after = compare(folder, root, LINT, EDITED, (8, 13), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
