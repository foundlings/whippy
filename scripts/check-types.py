"""Compare written reference, collection and boxed default controls with Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

NAMES = {
    "clippy::option_option", "clippy::ref_option_ref", "clippy::borrowed_box",
    "clippy::box_collection", "clippy::linkedlist", "clippy::vec_box",
    "clippy::box_default",
}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::option_option, clippy::ref_option_ref, clippy::linkedlist)]
use std::boxed::Box as Heap;
use std::collections::LinkedList as Chain;
use std::option::Option as Maybe;
use std::vec::Vec as Buffer;
type Nested = Option<Option<u64>>;
type HeapAlias<T> = Box<T>;
type VecAlias<T> = Vec<T>;
type ChainAlias<T> = Chain<T>;

fn optional(_: Maybe<Maybe<u64>>) {}
fn triple(_: Option<Option<Option<u64>>>) {}
fn alias_usage(_: Nested, _: Option<VecAlias<u64>>) {}
fn reference(_: &Maybe<&u64>, _: &mut Option<&u64>, _: &Option<&mut u64>) {}
fn borrowed(_: &Heap<u64>, _: &mut Box<u64>, _: &HeapAlias<u64>) {}
fn allocated(_: Heap<Buffer<u64>>, _: Box<[u64]>, _: Box<VecAlias<u64>>) {}
fn sequence(_: Chain<u64>, _: ChainAlias<u64>) {}
fn vec_element(_: Buffer<Heap<u64>>, _: Vec<Box<[u8; 4096]>>, _: Vec<Box<[u8]>>) {}
struct Generic<T: ?Sized>(Vec<Box<T>>);

pub fn exported(_: Box<Vec<u64>>, _: Chain<u64>) {}

mod custom {
    pub struct Option<T>(T);
    pub struct Box<T>(T);
    pub struct Vec<T>(T);
    pub struct LinkedList<T>(T);
    fn types(_: Option<Option<u64>>, _: &Option<&u64>, _: &Box<u64>,
             _: Box<Vec<u64>>, _: LinkedList<u64>, _: Vec<Box<u64>>) {}
    impl<T> Box<T> {
        fn new(value: T) -> Self { Self(value) }
    }
    fn constructor() {
        let _: Box<u64> = Box::new(Default::default());
    }
}

struct Own;
impl Own { fn default() -> Self { Self } }

#[allow(clippy::option_option, clippy::ref_option_ref, clippy::borrowed_box,
        clippy::box_collection, clippy::linkedlist, clippy::vec_box, clippy::box_default)]
fn suppressed(_: Option<Option<u64>>, _: &Option<&u64>, _: &Box<u64>,
              _: Box<Vec<u64>>, _: Chain<u64>, _: Vec<Box<u64>>) {
    let _: Box<u64> = Box::new(Default::default());
}

#[deny(clippy::option_option)]
fn escalated(_: Option<Option<u64>>) {}

fn main() {
    let _: Heap<u64> = Heap::new(u64::default());
    let _: Box<Vec<u64>> = Box::new(Vec::new());
    let _: Box<Own> = Box::new(Own::default());
    let _ = Box::new(u64::default());
    let _: Vec<Box<u64>>;
}
"""

PINNED = {
    ("option_option", 12, 16, "warning"),
    ("option_option", 13, 14, "warning"),
    ("ref_option_ref", 15, 17, "warning"),
    ("borrowed_box", 16, 16, "warning"),
    ("box_collection", 17, 17, "warning"),
    ("linkedlist", 18, 16, "warning"),
    ("vec_box", 19, 19, "warning"),
    ("option_option", 50, 17, "error"),
    ("box_default", 53, 24, "warning"),
    ("box_default", 54, 28, "warning"),
}
CHANGED = SOURCE.replace("Maybe<Maybe<u64>>", "Maybe<u64>").replace(
    "Heap::new(u64::default())", "Heap::new(1)"
)
REMOVED = {("option_option", 12, 16, "warning"), ("box_default", 53, 24, "warning")}


def verify_oracle(directory, source, pinned):
    expected = driver(directory, source, NAMES)
    actual = Counter((s.lint.removeprefix("clippy::"), s.line, s.column, s.level)
                     for s in locations(expected).elements())
    if actual != Counter(pinned):
        raise ValueError({"missing oracle sites": Counter(pinned) - actual,
                          "extra oracle sites": actual - Counter(pinned)})
    return expected


with TemporaryDirectory(dir="scratch") as folder:
    directory = Path(folder).resolve()
    original = verify_oracle(directory, SOURCE, PINNED)
    changed = verify_oracle(directory, CHANGED, PINNED - REMOVED)
    root = package(directory)
    cold = check(root, SOURCE, NAMES, original)
    edited = check(root, CHANGED, NAMES, changed)
    edits(root, (SOURCE, cold), (CHANGED, edited))
    print("written types and boxed defaults", len(PINNED),
          "exact Clippy sites with suppression, escalation and served edit reversal")
