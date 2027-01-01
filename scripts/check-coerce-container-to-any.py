"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::coerce_container_to_any"
SOURCE = """#![warn(clippy::coerce_container_to_any)]
use std::any::Any;
fn take(_: &dyn Any) {}
fn example(mut value: Box<dyn Any>) {
    take(&value);
    let borrowed = &value;
    take(borrowed);
    let _: &dyn Any = &value;
    let _: &dyn Any = &mut value;
    let _: &mut dyn Any = &mut value;
    take(&*value);
    take(&Box::new(3));
    take(&42);
}
#[allow(clippy::coerce_container_to_any)]
fn quiet(value: Box<dyn Any>) { take(&value); }
fn main() {}
"""


def main():
    changed = SOURCE.replace('take(&value);', 'take(&*value);', 1)
    reversal(LINT, SOURCE, (5, 7, 8, 9, 10), changed, (7, 8, 9, 10), applicability='MaybeIncorrect')
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
