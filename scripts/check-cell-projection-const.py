"""Compare active Self and associated-type Cell constants with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::declare_interior_mutable_const"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::declare_interior_mutable_const)]
use std::cell::Cell;
trait HasCell { type Output; const VALUE: Self::Output; }
struct Example;
impl HasCell for Example { type Output = Cell<u8>; const VALUE: Self::Output = Cell::new(3); } // active
impl Example {
    const OPTION: Option<Cell<u8>> = Some(Cell::new(4)); // active
    const EMPTY: Option<Cell<u8>> = None;
    const UNUSED: Option<Cell<u8>> = { let _cell = Cell::new(5); None };
}
enum Slot { Cell(Cell<u8>), Empty }
impl Slot { const ACTIVE: Self = Self::Cell(Cell::new(6)); // active
    const VACANT: Self = Self::Empty;
}
trait Layer { type Inner; }
impl Layer for Example { type Inner = Cell<u8>; }
trait Outer { type Output; const PROJECTED: Self::Output; }
impl Outer for Example { type Output = <Self as Layer>::Inner; const PROJECTED: Self::Output = Cell::new(7); } // active
trait Generic { type Output<T>; const GENERIC: Self::Output<u8>; }
impl Generic for Example { type Output<T> = Cell<T>; const GENERIC: Self::Output<u8> = Cell::new(8); } // active
trait MaybeGeneric { type Output<T>; const WRAPPED: Self::Output<Cell<u8>>; }
impl MaybeGeneric for Example { type Output<T> = Option<T>; const WRAPPED: Self::Output<Cell<u8>> = Some(Cell::new(9)); } // active
struct Lookalike;
impl Lookalike { const fn new(_: Cell<u8>) -> Self { Self } }
const LOCAL: Lookalike = Lookalike::new(Cell::new(10));
mod custom {
    struct Cell(u8);
    impl Cell { const fn new(n: u8) -> Self { Self(n) } }
    const PLAIN: Cell = Cell::new(11);
}
const PTR: *const Cell<u8> = core::ptr::null();
const EMPTY: std::mem::MaybeUninit<Cell<u8>> = std::mem::MaybeUninit::uninit();
#[allow(clippy::declare_interior_mutable_const)]
const ALLOWED: Cell<u8> = Cell::new(12);
#[expect(clippy::declare_interior_mutable_const)]
const EXPECTED: Cell<u8> = Cell::new(13);
fn main() {}
"""


def marked_locations(source):
    return Counter((line, text.index("const ") + len("const ") + 1)
                   for line, text in enumerate(source.splitlines(), 1)
                   if text.endswith("// active"))


def compare(reference, source):
    findings = driver(reference, source, {LINT})
    actual = Counter()
    for site, count in locations(findings).items():
        actual[site.line, site.column] += count
    require("pinned active projected Cell sites", marked_locations(source), actual)
    return findings


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        source_path = root / "main.rs"
        for level in ("warn", "deny"):
            original_source = SOURCE.replace("warn(clippy::", f"{level}(clippy::")
            edited = original_source.replace("Some(Cell::new(4)); // active", "None;")
            expected = compare(reference, original_source)
            quiet = compare(reference, edited)
            require("empty edit removes one warning", len(expected) - len(quiet), 1)
            for compatibility in ("clippy", "default"):
                clippy = compatibility == "clippy"
                incomplete = """#![allow(dead_code)]
struct Example;
impl Example { const LOST: Self = Self::Unknown(std::cell::Cell::new(1)); }
fn main() {}
"""
                report = check(root, incomplete, {LINT}, Counter(), clippy=clippy, options=("--evidence",))
                call = "Self::Unknown(std::cell::Cell::new(1))"
                start = incomplete.encode().index(call.encode())
                span = {"start": start, "end": start + len(call.encode())}
                answers = [fact["answer"] for fact in report["evidence"]["main.rs"]
                           if fact["ask"] == {"span": span, "want": "active_cell_initializer"}]
                if answers != [{"unavailable": "unresolved"}]:
                    raise ValueError(("unresolved evidence", span, answers))
                original = check(root, original_source, {LINT}, expected,
                                 clippy=clippy)
                updated = check(root, edited, {LINT}, quiet, clippy=clippy)
                compare_served(BINARY, root, reference / f"cache-{compatibility}-{level}",
                               source_path, [(original_source, original), (edited, updated),
                                             (original_source, original)],
                               clippy=clippy)
    print("Pinned active Cell projection locations and edit reversal matched.")


if __name__ == "__main__":
    main()
