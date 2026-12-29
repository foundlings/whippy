"""Compare direct standard matches! coverage with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, driver, edits, locations, package, require

LINT = "clippy::redundant_pattern_matching"
FILES = {
    "redundant_pattern_matching_if_let_true.rs": {(38, 5), (40, 5)},
    "redundant_pattern_matching_ipaddr.rs": {(19, 8), (23, 8)},
    "redundant_pattern_matching_poll.rs": {(22, 8), (26, 8)},
    "redundant_pattern_matching_option.rs": {
        (6, 5), (11, 13), (27, 14), (29, 14), (31, 13), (33, 13), (35, 13),
        (37, 13), (39, 8), (41, 13), (43, 13), (45, 25), (204, 13), (207, 13),
        (218, 17),
    },
    "redundant_pattern_matching_result.rs": {(196, 13), (199, 13), (229, 13)},
}
QUIET = {
    "redundant_pattern_matching_option.rs": {(211, 13)},
    "redundant_pattern_matching_result.rs": {(203, 13), (206, 13)},
}
SHADOWED = """#![allow(dead_code, unused_variables)]
#![warn(clippy::redundant_pattern_matching)]
macro_rules! matches { ($value:expr, $pattern:pat) => { false }; }
fn check(value: Option<i32>) { let _ = matches!(value, Some(_)); }
fn main() {}
"""


def target_sites(name: str) -> Counter:
    return Counter(Finding(LINT, "main.rs", line, column, "warning")
                   for line, column in FILES[name])


def main() -> None:
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for name, coordinates in FILES.items():
            source = Path("corpus/clippy/ui") / name
            text = source.read_text()
            original_driver = driver(folder, text, [LINT])
            actual = locations(original_driver)
            expected = target_sites(name)
            require(f"pinned positive sites in {name}", expected,
                    Counter({site: count for site, count in actual.items()
                             if (site.line, site.column) in coordinates}))
            quiet = QUIET.get(name, set())
            if any(actual[Finding(LINT, "main.rs", line, column, level)]
                   for line, column in quiet for level in ("warning", "error")):
                raise ValueError(("pinned quiet controls", name, quiet))
            original = check(root, text, [LINT], original_driver)
            changed = text
            if name == "redundant_pattern_matching_option.rs":
                changed = changed.replace("matches!(x, Some(_));", "matches!(x, Some(16));", 1)
                changed = changed.replace(
                    "None if !boolean)",
                    "None if let Some(value) = Some(1) && value > 0)",
                    1,
                )
                if changed == text:
                    raise ValueError("missing wildcard and nested-let guard edits")
            changed_driver = driver(folder, changed, [LINT])
            changed_expected = expected.copy()
            if name == "redundant_pattern_matching_option.rs":
                for line, column in ((6, 5), (204, 13)):
                    site = Finding(LINT, "main.rs", line, column, "warning")
                    changed_expected[site] -= 1
                    if changed_expected[site] == 0:
                        del changed_expected[site]
                changed_actual = locations(changed_driver)
                require(
                    "edited pinned sites",
                    changed_expected,
                    Counter({site: count for site, count in changed_actual.items()
                             if (site.line, site.column) in coordinates}),
                )
            fresh = check(root, changed, [LINT], changed_driver)
            edits(root, (text, original), (changed, fresh))
            compare_served(
                BINARY,
                root,
                folder / (name + "-cache"),
                root / "main.rs",
                [(text, original), (changed, fresh), (text, original)],
            )
            for clippy in (False, True):
                check(root, text, [LINT], original_driver, clippy=clippy)
                check(root, changed, [LINT], changed_driver, clippy=clippy)
                edits(root, (text, original), (changed, fresh), clippy=clippy)
        shadowed_driver = driver(folder, SHADOWED, [LINT])
        require("shadowed matches macro stays quiet", Counter(), locations(shadowed_driver))
        check(root, SHADOWED, [LINT], shadowed_driver)
    print("pinned matches! positives, quiet controls, both profiles and served reversals matched")


if __name__ == "__main__":
    main()
