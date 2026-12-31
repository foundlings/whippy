"""Compare original duplicate trait-bound controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = Path("corpus/typed/trait_duplication_in_bounds.rs")
LINT = "clippy::trait_duplication_in_bounds"
NAMES = [LINT]
UNRESOLVED = '''
#![warn(clippy::trait_duplication_in_bounds)]
#[allow(dead_code)]
fn unresolved<T: MissingTrait + MissingTrait>() {}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = SOURCE.read_text()

    warning_expected = driver(folder, original, NAMES)
    warning_sites = locations(warning_expected)
    starts = [(5, 25), (9, 8), (13, 27), (18, 15), (21, 33), (28, 12), (31, 34), (37, 31)]
    marked = Counter(Finding(LINT, "main.rs", line, column, "warning")
                     for line, column in starts)
    require("pinned warning starts and exclusions", marked, warning_sites)
    if any(site.level != "warning" for site in warning_sites):
        raise ValueError(f"unexpected warning levels: {warning_sites}")

    denied = original.replace("#![warn(clippy::trait_duplication_in_bounds)]",
                              "#![deny(clippy::trait_duplication_in_bounds)]", 1)
    denied_expected = driver(folder, denied, NAMES)
    denied_sites = locations(denied_expected)
    expected_denied_sites = Counter(
        Finding(site.lint, site.path, site.line, site.column, "error")
        for site in warning_sites
    )
    require("pinned deny preserves exact starts", expected_denied_sites,
            denied_sites)
    require("pinned deny positive count", 8, sum(denied_sites.values()))
    if any(site.level != "error" for site in denied_sites):
        raise ValueError(f"unexpected deny levels: {denied_sites}")

    for clippy in (False, True):
        report = check(root, original, NAMES, warning_expected, clippy=clippy)
        check(root, denied, NAMES, denied_expected, clippy=clippy)

        unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy)
        gaps = [
            gap for gap in unresolved["configuration_gaps"]
            if gap["kind"] == "unanswered"
            and gap["path"] == "main.rs"
            and gap["reason"] == "unresolved"
        ]
        if unresolved["outcome"] != "incomplete" or len(gaps) != 1:
            raise ValueError(("unresolved trait evidence was not reported", gaps))
        if any(diagnostic["code"] == LINT for diagnostic in unresolved["diagnostics"]):
            raise ValueError("unresolved trait bounds produced a lint")

        changed = original.replace(
            "fn repeated_function<T: Clone + Clone + Clone + Copy>",
            "fn repeated_function<T: Clone + Copy>",
            1,
        )
        if changed == original:
            raise ValueError("the duplicate-bound edit did not change the source")
        changed_expected = driver(folder, changed, NAMES)
        repaired = marked.copy()
        del repaired[Finding(LINT, "main.rs", 5, 25, "warning")]
        require("only the first duplicate is repaired", repaired, locations(changed_expected))
        changed_report = check(root, changed, NAMES, changed_expected,
                               clippy=clippy)
        edits(root, (original, report), (changed, changed_report), clippy=clippy)

    print("trait duplication controls, levels, unresolved gap, and edit matched")
