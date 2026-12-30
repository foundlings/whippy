"""Compare Self diagnostics in trait implementation declarations."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::use_self"
SOURCE = """#![warn(clippy::use_self)]
#![allow(dead_code)]

struct Member;
type MemberAlias = Member;

trait Contract {
    type Output;
    fn exchange(input: &Self) -> &Self;
    fn nested(input: (u32, Option<Box<Self>>));
    fn mixed(input: (&Self, &Member));
    fn explicit(input: MemberAlias) -> Member;
    fn spelled(input: Self);
}

impl Contract for Member {
    type Output = Member; // self
    fn exchange(input: &Member) -> &Member { input } // self self
    fn nested(_: (u32, Option<Box<Member>>)) {} // self
    fn mixed(_: (&Member, &Member)) {}
    fn explicit(input: Member) -> Member { input }
    fn spelled(_: Self) {}
}

trait Old {
    fn step(input: Self);
}

#[clippy::msrv = "1.36"]
impl Old for Member {
    fn step(_: Member) {}
}

struct Generated;
macro_rules! generated {
    () => {
        impl Old for Generated {
            fn step(_: Generated) {}
        }
    };
}
generated!();

trait GenericContract { type Output; }
impl<T: Iterator> GenericContract for T {
    type Output = T;
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        _, sep, annotation = line.partition("//")
        if sep and annotation.split() in (["self"], ["self", "self"]):
            marked[number] = len(annotation.split())
    require("pinned trait declaration Self lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("type Output = Member; // self", "type Output = Self;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
