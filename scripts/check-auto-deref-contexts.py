"""Compare contextual explicit auto-dereferences with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::explicit_auto_deref"
SOURCE = """#![warn(clippy::explicit_auto_deref)]
#![allow(dead_code, clippy::needless_borrow)]

fn accept(_: &str) {}
fn inferred<T: ?Sized>(_: &T) {}
fn nested(reference: &&str, owned: String) {
    accept(&&*reference); // inner
    accept(&&**reference); // inner
    inferred(&*owned);
}
fn direct<T: core::ops::Deref<Target = U>, U: ?Sized>(value: &T) -> &U {
    &**value // deref
}
fn typed_match(mut value: u32) {
    let _: &mut u32 = match &mut Some(&mut value) {
        Some(inner) => &mut *inner, // deref
        None => panic!(),
    };
}
fn inferred_match(mut value: u32) {
    let _ = match &mut Some(&mut value) {
        Some(inner) => &mut *inner,
        None => panic!(),
    };
}
fn ordinary_reborrow(mut value: u32, choose: bool) {
    let mut reference = &mut value;
    let _: &mut u32 = match choose {
        true => &mut reference,
        false => &mut *reference,
    };
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if line.endswith("// inner"):
            marked[number, line.index("&&") + 2] += 1
        elif line.endswith("// deref"):
            marked[number, line.index("&") + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned contextual auto-deref sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("let _: &mut u32 = match", "let _ = match").replace(
        "Some(inner) => &mut *inner, // deref", "Some(inner) => &mut *inner,"
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned contextual auto-dereferences and served reversal matched.")


if __name__ == "__main__":
    main()
