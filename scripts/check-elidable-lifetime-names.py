"""Compare impl lifetime elision controls with Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package

LINT = "clippy::elidable_lifetime_names"
NAMES = {LINT}
SOURCE = """trait Marker {}
struct Single<'a>(&'a u8);
impl<'a> Marker for Single<'a> {}
fn main() {}
"""
CHANGED = """trait Marker {}
struct Single<'a>(&'a u8);
impl<'a> Marker for Single<'a> where Single<'a>: Marker {}
fn main() {}
"""
NEGATIVE = """trait Marker {}
struct Single<'a>(&'a u8);
struct Pair<'a, 'b>(&'a u8, &'b u8);
impl<'a> Marker for Single<'a> where Single<'a>: Marker {}
impl<'a> Marker for Single<'a> where 'a: 'static {}
impl<'a, 'b> Marker for Pair<'a, 'a> {}
fn main() {}
"""


def require_equal(label, expected, actual):
    if expected != actual:
        raise ValueError((label, expected, actual))


def main():
    with TemporaryDirectory() as temporary:
        root = package(Path(temporary))
        default = driver(root, SOURCE, NAMES)
        require_equal("default allow", Counter(), default)

        companions = Counter()
        expected = driver(
            root,
            SOURCE,
            NAMES,
            paired_primary=(LINT, companions),
            options=("-D", LINT),
        )
        line = SOURCE.splitlines()[2]
        require_equal(
            "paired Clippy primaries",
            Counter({(3, line.index("Single<'a>", line.index("for")) + 8): 1}),
            companions,
        )
        require_equal("one Clippy diagnostic", 1, sum(expected.values()))
        check(root, SOURCE, NAMES, Counter())
        for clippy in (False, True):
            check(
                root,
                SOURCE,
                NAMES,
                expected,
                clippy=clippy,
                options=("-D", LINT),
            )

        suppressed = "#![allow(clippy::elidable_lifetime_names)]\n" + SOURCE
        for clippy in (False, True):
            check(
                root,
                suppressed,
                NAMES,
                Counter(),
                clippy=clippy,
                options=("-D", LINT),
            )
            check(root, NEGATIVE, NAMES, Counter(), clippy=clippy, options=("-D", LINT))

        edits(root, SOURCE, CHANGED)
        edits(root, SOURCE, CHANGED, clippy=True)


if __name__ == "__main__":
    main()
