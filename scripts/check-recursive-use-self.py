"""Compare recursive Self diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, edits, locations, package

LINT = "clippy::use_self"
SOURCE = """#![warn(clippy::use_self)]
#![allow(dead_code)]

struct Node {
    child: Option<Box<Node>>, // self
}

struct Family<'a, T: 'static, const N: usize> {
    value: &'a T,
    children: [Option<Box<Family<'a, T, N>>>; N], // self
    other_type: Option<Box<Family<'a, u8, N>>>,
    other_lifetime: Option<Box<Family<'static, T, N>>>,
    other_length: Option<Box<Family<'a, T, 2>>>,
    spelled: Option<Box<Self>>,
}

enum Chain {
    Tail(Box<Chain>), // self
    End,
}

macro_rules! build {
    ($name:ident) => { struct $name(Option<Box<$name>>); };
}
build!(Generated);

#[clippy::msrv = "1.36"]
struct Old(Option<Box<Old>>);

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// self"))
    require("pinned recursive Self lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("Option<Box<Node>>, // self", "Option<Box<Self>>,")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        disabled = "recursive-self-in-type-definitions = false\n"
        (reference / "clippy.toml").write_text(disabled)
        quiet = driver(reference, SOURCE, {LINT})
        require("pinned recursive Self disabled", Counter(), quiet)
        (reference / "clippy.toml").unlink()
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
        config = root / "clippy.toml"
        config.write_text(disabled)
        quiet_report = check(root, SOURCE, {LINT}, quiet, messages=True, clippy=True)
        compare_served(BINARY, root, reference / "config-cache", config,
                       [("", original), (disabled, quiet_report), ("", original)],
                       clippy=True)


if __name__ == "__main__":
    main()
