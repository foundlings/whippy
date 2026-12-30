"""Compare direct supertrait diagnostics and served type argument edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::implied_bounds_in_impls"
SOURCE = """#![warn(clippy::implied_bounds_in_impls)]
#![allow(dead_code)]
use std::ops::{Deref as Read, DerefMut as Write};
trait Left<T> {}
trait Right<T> {}
trait Both<A, B>: Left<B> + Right<A> {}
trait Further: Both<u16, i8> {}
fn two(_: impl Left<i8> + Right<u16> + Both<u16, i8>) {} // two
fn one<T>(_: impl Both<u32, T> + Left<T>) {} // one
fn different(_: impl Left<u32> + Both<u32, i8>) {}
fn indirect(_: impl Left<i8> + Further) {}
fn defaults(_: impl PartialOrd + PartialEq) {} // one
fn renamed(_: impl Read<Target = u32> + Write) {} // one
trait Base { type Key; type Value; }
trait Extra: Base { type Key; }
fn collision(_: impl Base<Key = u8> + Extra) {}
fn inherited(_: impl Base<Value = u8> + Extra) {} // one
mod unrelated {
    trait Base {}
    trait Extra {}
    fn separate(_: impl Base + Extra) {}
}
fn main() {}
"""


def verify(reference, root, source):
    expected = driver(reference, source, {LINT})
    marked = Counter({i: 2 if line.endswith("// two") else 1
                      for i, line in enumerate(source.splitlines(), 1)
                      if line.endswith(("// one", "// two"))})
    require("pinned bounds", marked, Counter(s.line for s in locations(expected).elements()))
    return source, check(root, source, {LINT}, expected, messages=True, clippy=True)


def main():
    edited = SOURCE.replace("Left<i8> + Right", "Left<i16> + Right").replace("// two", "// one")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        edits(root, verify(reference, root, SOURCE), verify(reference, root, edited), clippy=True)


if __name__ == "__main__":
    main()
