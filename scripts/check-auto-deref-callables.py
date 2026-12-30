"""Compare written callable reference coercions with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::explicit_auto_deref"
SOURCE = """#![warn(clippy::explicit_auto_deref)]
#![allow(dead_code)]
trait Callback {
    type Call: Fn(&str);
    fn callback(&self) -> Self::Call;
}

fn typed(
    input: String,
    pointer: fn(&str),
    bounded: impl Fn(&str),
    object: &dyn Fn(&str),
    projected: impl Callback,
) {
    let closure = |_: &str| ();
    closure(&*input); // deref
    pointer(&*input); // deref
    bounded(&*input); // deref
    object(&*input); // deref
    projected.callback()(&*input); // deref

    let inferred = |_| ();
    inferred(&*input);
}
fn generic<T: ?Sized>(input: Box<T>, consumer: impl Fn(&T)) {
    consumer(&*input);
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("&*") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// deref"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned typed callable sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("|_: &str|", "|_|").replace(
        "closure(&*input); // deref", "closure(&*input);"
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned callable auto-dereferences and served reversal matched.")


if __name__ == "__main__":
    main()
