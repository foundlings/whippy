"""Compare direct borrowed pointer payloads with pinned Clippy in both profiles."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::redundant_allocation"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_allocation)]
struct Record<'a> { boxed: Box<&'a u8>, shared: std::rc::Rc<&'a mut u8> }
enum Choice<'a> { Boxed(Box<&'a u8>), Shared(std::sync::Arc<&'a u8>) }
fn direct<'a>(_: Box<&'a u8>, _: std::rc::Rc<&'a mut u8>, _: std::sync::Arc<&'a u8>) {}
struct Referent<'a>(&'a u8);
fn wrapped(_: Box<Referent<'_>>) {}
mod custom {
    struct Box<T>(T);
    fn lookalike(_: Box<&'static u8>) {}
}
fn main() {}
'''
CLEAN = SOURCE.replace("&'a u8", "u8").replace("&'a mut u8", "u8")


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        versions = []
        for label, text, expected_count in (("original", SOURCE, 7), ("owned", CLEAN, 0)):
            reference = driver(directory, text, NAMES)
            actual = locations(reference)
            require(f"{label} pinned primary count", expected_count,
                    sum(count for site, count in actual.items() if site.lint == NAME))
            versions.append((text, check(root, text, NAMES, reference)))
        for clippy in (False, True):
            reports = [check(root, text, NAMES, locations(driver(directory, text, NAMES)), clippy=clippy)
                       for text in (SOURCE, CLEAN)]
            edits(root, (SOURCE, reports[0]), (CLEAN, reports[1]), clippy=clippy)
        print("Seven borrowed payload controls matched pinned Clippy in both profiles and reversed edits.")


if __name__ == "__main__":
    main()
