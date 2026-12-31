"""Compare direct borrowed pointer payloads with pinned Clippy in both profiles."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::redundant_allocation"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_allocation)]
struct MyStruct;
enum MyEnum { Item }
struct Record<'a> { boxed: Box<&'a MyStruct>, shared: std::rc::Rc<&'a mut u8> }
enum Choice<'a> { Boxed(Box<&'a u8>), Shared(std::sync::Arc<&'a MyEnum>) }
fn box_generic<T>(_: Box<&T>) {}
fn box_struct(_: Box<&MyStruct>) {}
fn box_enum(_: Box<&MyEnum>) {}
fn rc_generic<T>(_: std::rc::Rc<&T>) {}
fn rc_struct(_: std::rc::Rc<&MyStruct>) {}
fn rc_enum(_: std::rc::Rc<&MyEnum>) {}
fn arc_generic<T>(_: std::sync::Arc<&T>) {}
fn arc_struct(_: std::sync::Arc<&MyStruct>) {}
fn arc_enum(_: std::sync::Arc<&MyEnum>) {}
fn mutable_lifetime<'a>(_: Box<&'a mut u8>) {}
struct Referent<'a>(&'a u8);
fn wrapped(_: Box<Referent<'_>>) {}
type Borrowed<'a> = &'a u8;
fn aliased(_: Box<Borrowed<'_>>) {}
mod custom {
    struct Box<T>(T);
    fn lookalike(_: Box<&'static u8>) {}
}
fn main() {}
'''
CLEAN = (SOURCE
         .replace("Record<'a>", "Record").replace("Choice<'a>", "Choice")
         .replace("Box<&'a MyStruct>", "Box<MyStruct>")
         .replace("std::rc::Rc<&'a mut u8>", "std::rc::Rc<u8>")
         .replace("Box<&'a u8>", "Box<u8>")
         .replace("std::sync::Arc<&'a MyEnum>", "std::sync::Arc<MyEnum>")
         .replace("Box<&T>", "Box<T>")
         .replace("Box<&MyStruct>", "Box<MyStruct>")
         .replace("Box<&MyEnum>", "Box<MyEnum>")
         .replace("std::rc::Rc<&T>", "std::rc::Rc<T>")
         .replace("std::rc::Rc<&MyStruct>", "std::rc::Rc<MyStruct>")
         .replace("std::rc::Rc<&MyEnum>", "std::rc::Rc<MyEnum>")
         .replace("std::sync::Arc<&T>", "std::sync::Arc<T>")
         .replace("std::sync::Arc<&MyStruct>", "std::sync::Arc<MyStruct>")
         .replace("std::sync::Arc<&MyEnum>", "std::sync::Arc<MyEnum>")
         .replace("Box<&'a mut u8>", "Box<u8>"))


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        states = []
        for label, text, expected_count in (("original", SOURCE, 14), ("owned", CLEAN, 0)):
            reference = driver(directory, text, NAMES)
            actual = locations(reference)
            require(f"{label} pinned primary count", expected_count,
                    sum(count for site, count in actual.items() if site.lint == NAME))
            states.append((text, reference))
        for clippy in (False, True):
            reports = [(text, check(root, text, NAMES, expected, clippy=clippy))
                       for text, expected in states]
            edits(root, reports[0], reports[1], clippy=clippy)
        print("Fourteen borrowed payload controls matched pinned Clippy in both profiles and reversed edits.")


if __name__ == "__main__":
    main()
