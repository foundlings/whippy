"""Compare exact PartialOrd body replacements with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::non_canonical_partial_ord_impl"
NAMES = {LINT}
SOURCE = r'''#![allow(unused)]
#![warn(clippy::non_canonical_partial_ord_impl)]
use std::cmp::Ordering;

#[derive(PartialEq, Eq)]
struct Rank(u8);

impl Ord for Rank {
    fn cmp(&self, rhs: &Self) -> Ordering { self.0.cmp(&rhs.0) }
}

impl PartialOrd for Rank {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&rhs.0)
    }
}

#[derive(PartialEq, Eq)]
struct Canonical(u8);
impl Ord for Canonical {
    fn cmp(&self, rhs: &Self) -> Ordering { self.0.cmp(&rhs.0) }
}
impl PartialOrd for Canonical {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> { Some(self.cmp(rhs)) }
}
fn main() {}
'''

SHADOWED = """#![allow(unused)]
#![warn(clippy::non_canonical_partial_ord_impl)]
use std::cmp::Ordering;
#[derive(PartialEq, Eq)]
struct Shadow(u8);
impl Shadow {
    fn cmp(&self, rhs: &Self) -> bool { self.0 == rhs.0 }
}
impl Ord for Shadow {
    fn cmp(&self, rhs: &Self) -> Ordering { self.0.cmp(&rhs.0) }
}
impl PartialOrd for Shadow {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&rhs.0)
    }
}
fn main() {}
"""


def expected_edit(parameter):
    return Counter({
        (("main.rs", (13, 56 + len(parameter)), (15, 6),
          f"{{ Some(self.cmp({parameter})) }}", "Unspecified"),): 1,
    })


def pinned(folder, source, expected):
    suggestions = Counter()
    diagnostics = driver(folder, source, NAMES, suggestions=suggestions)
    groups = Counter()
    for (_, group), count in suggestions.items():
        groups[group] += count
    require("Clippy body edits", expected, groups)
    return diagnostics


def scanned(root, source, expected, oracle, clippy):
    report = check(root, source, NAMES, oracle, clippy=clippy)
    groups = Counter(group for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("Whippy body edits", expected, groups)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for parameter in ("rhs", "other"):
            text = SOURCE.replace("rhs", parameter)
            expect = expected_edit(parameter)
            for level in ("warn", "deny", "allow"):
                source = text.replace("#![warn(", f"#![{level}(")
                expected = Counter() if level == "allow" else expect
                oracle = pinned(folder, source, expected)
                for clippy in (False, True):
                    scanned(root, source, expected, oracle, clippy)
            changed = text.replace(
                f"{{\n        self.0.partial_cmp(&{parameter}.0)\n    }}",
                f"{{ Some(self.cmp({parameter})) }}",
            )
            assert changed != text
            before = pinned(folder, text, expect)
            after = pinned(folder, changed, Counter())
            require("canonical body clears lint", Counter(), locations(after))
            for clippy in (False, True):
                original = scanned(root, text, expect, before, clippy)
                edited = scanned(root, changed, Counter(), after, clippy)
                edits(root, (text, original), (changed, edited), clippy=clippy)

        shadowed = driver(folder, SHADOWED, NAMES)
        assert locations(shadowed).total() == 1
        for clippy in (False, True):
            scanned(root, SHADOWED, Counter(), shadowed, clippy)


if __name__ == "__main__":
    main()
