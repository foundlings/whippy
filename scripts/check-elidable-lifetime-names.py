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
WARN_SOURCE = "#![warn(clippy::elidable_lifetime_names)]\n" + SOURCE
SUPPRESSED = "#![allow(clippy::elidable_lifetime_names)]\n" + SOURCE
CHANGED = """#![warn(clippy::elidable_lifetime_names)]
trait Marker {}
struct Changed<'a>(&'a u8);
impl<'a> Marker for Changed<'a> where 'a: 'static {}
fn main() {}
"""
NEGATIVE = """#![warn(clippy::elidable_lifetime_names)]
trait Marker {}
struct WhereCase<'a>(&'a u8);
struct BoundedCase<'a>(&'a u8);
struct Pair<'a, 'b>(&'a u8, &'b u8);
impl<'a> Marker for WhereCase<'a> where 'a: 'static {}
impl<'a: 'static> Marker for BoundedCase<'a> {}
impl<'a> Marker for Pair<'a, 'a> {}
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

        denied_companions = Counter()
        denied = driver(
            root,
            SOURCE,
            NAMES,
            paired_primary=(LINT, denied_companions),
            options=("-D", LINT),
        )
        source_line = SOURCE.splitlines()[2]
        source_anchor = (3, source_line.index("Single<'a>", source_line.index("for")) + 8)
        require_equal("denied paired primary", Counter({source_anchor: 1}), denied_companions)
        require_equal("one denied Clippy diagnostic", 1, sum(denied.values()))

        warning_companions = Counter()
        warned = driver(
            root,
            WARN_SOURCE,
            NAMES,
            paired_primary=(LINT, warning_companions),
        )
        warning_line = WARN_SOURCE.splitlines()[3]
        warning_anchor = (4, warning_line.index("Single<'a>", warning_line.index("for")) + 8)
        require_equal("warned paired primary", Counter({warning_anchor: 1}), warning_companions)
        require_equal("one warned Clippy diagnostic", 1, sum(warned.values()))

        suppressed_reference = driver(
            root,
            SUPPRESSED,
            NAMES,
            options=("-D", LINT),
        )
        negative_reference = driver(root, NEGATIVE, NAMES)
        changed_reference = driver(root, CHANGED, NAMES)
        require_equal("local suppression", Counter(), suppressed_reference)
        require_equal("negative controls", Counter(), negative_reference)
        require_equal("changed control", Counter(), changed_reference)

        for clippy in (False, True):
            check(root, SOURCE, NAMES, default, clippy=clippy)
            check(root, SOURCE, NAMES, denied, clippy=clippy, options=("-D", LINT))
            initial_report = check(root, WARN_SOURCE, NAMES, warned, clippy=clippy)
            check(
                root,
                SUPPRESSED,
                NAMES,
                suppressed_reference,
                clippy=clippy,
                options=("-D", LINT),
            )
            check(root, NEGATIVE, NAMES, negative_reference, clippy=clippy)
            changed_report = check(root, CHANGED, NAMES, changed_reference, clippy=clippy)
            edits(
                root,
                (WARN_SOURCE, initial_report),
                (CHANGED, changed_report),
                clippy=clippy,
            )


if __name__ == "__main__":
    main()
