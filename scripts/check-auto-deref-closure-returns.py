"""Compare typed closure return coercions with pinned Clippy."""
from collections import Counter
from pathlib import Path
import os
import tempfile
from unittest.mock import patch

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::explicit_auto_deref"
SOURCE = """#![feature(closure_lifetime_binder)]
#![warn(clippy::explicit_auto_deref)]
#![allow(dead_code, clippy::needless_return)]

fn declared(captured: &&'static str) {
    let _closure = || -> &'static str {
        return *captured; // deref
    };
    let _inferred = || {
        return *captured;
    };
}
fn bound_lifetimes() {
    let _closure = for<'a> |value: &'a &'a str, flag: bool| -> &'a str {
        if flag {
            return *value; // deref
        }
        *value // deref
    };
}
fn object_output() {
    let _closure = |value: &'static Box<dyn Iterator<Item = u8>>| -> &'static dyn Iterator<Item = u8> {
        &**value
    };
}
fn main() {}
"""


def expected_at(reference, source):
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("*") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// deref"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned typed closure output sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("|| -> &'static str {", "|| {").replace(
        "return *captured; // deref", "return *captured;"
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned closure return auto-dereferences and served reversal matched.")


if __name__ == "__main__":
    main()
