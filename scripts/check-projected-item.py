"""Compare duplicate projected Item bounds with pinned Clippy in both profiles."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, edits, package

LINT = "clippy::trait_duplication_in_bounds"
SOURCE = """#![warn(clippy::trait_duplication_in_bounds)]
use std::iter::IntoIterator as Walk;
use std::borrow::ToOwned;
fn projected<T, U, V>()
where
    U: ToOwned,
    V: ToOwned,
    T: IntoIterator<Item = U::Owned> + IntoIterator<Item = U::Owned>,
    V: IntoIterator<Item = U::Owned> + IntoIterator<Item = V::Owned>,
{}
fn renamed<A, Q>()
where
    A: ToOwned,
    Q: Walk<Item = A::Owned> + IntoIterator<Item = A::Owned>,
{}
fn unrelated<A, Q>()
where
    A: ToOwned,
    Q: IntoIterator<Item = A::Owned> + Iterator<Item = A::Owned>,
{}
#[allow(clippy::trait_duplication_in_bounds)]
fn suppressed<W, U>()
where
    U: ToOwned,
    W: IntoIterator<Item = U::Owned> + IntoIterator<Item = U::Owned>,
{}
fn main() {}
"""
CHANGED = SOURCE.replace(
    "T: IntoIterator<Item = U::Owned> + IntoIterator<Item = U::Owned>",
    "T: IntoIterator<Item = U::Owned>",
    1,
).replace(
    "Q: Walk<Item = A::Owned> + IntoIterator<Item = A::Owned>",
    "Q: Walk<Item = A::Owned>",
    1,
)
UNKNOWN = f"""#![warn({LINT})]
pub fn unresolved<T, U: ToOwned>() where T: Missing<Item = U::Owned> + Missing<Item = U::Owned> {{}}
fn main() {{}}
"""


def line_containing(text, fragment):
    matches = [number for number, line in enumerate(text.splitlines(), 1) if fragment in line]
    if len(matches) != 1:
        raise ValueError((fragment, matches))
    return matches[0]


def main():
    positives = (
        line_containing(SOURCE, "T: IntoIterator<Item = U::Owned> +"),
        line_containing(SOURCE, "Q: Walk<Item = A::Owned> +"),
    )
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for profile in (False, True):
            original = compare(
                folder,
                root,
                LINT,
                SOURCE,
                positives,
                companions=0,
                applicability="MachineApplicable",
                clippy=profile,
            )
            changed = compare(
                folder,
                root,
                LINT,
                CHANGED,
                (),
                companions=0,
                applicability=None,
                clippy=profile,
            )
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
            missing = check(root, UNKNOWN, {LINT}, Counter(), clippy=profile)
            if missing["outcome"] != "incomplete":
                raise AssertionError(missing["outcome"])
            if not any(
                gap["kind"] == "unanswered" and gap["reason"] == "unresolved"
                for gap in missing["configuration_gaps"]
            ):
                raise AssertionError(missing["configuration_gaps"])


if __name__ == "__main__":
    main()
