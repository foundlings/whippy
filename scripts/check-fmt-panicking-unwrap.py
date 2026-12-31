"""Compare formatted checked-unwrap controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = Path("corpus/typed/fmt_panicking_unwrap.rs")
LINT = "clippy::panicking_unwrap"
NAMES = [LINT]
UNRESOLVED = '''
#![warn(clippy::panicking_unwrap)]
#![allow(dead_code)]
fn unresolved<T>(value: T) {
    if value.is_none() { println!("{:?}", value.unwrap()); }
}
fn main() {}
'''


def markers(text):
    return Counter(
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith("// panic") or source.rstrip().endswith("// edit")
    )


def quiet_count(text):
    return sum(line.rstrip().endswith("// quiet") for line in text.splitlines())


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = SOURCE.read_text()
    require("negative marker count", 20, quiet_count(original))

    warning_expected = driver(folder, original, NAMES)
    warning_sites = locations(warning_expected)
    require("original positive count", 21, sum(warning_sites.values()))
    require("raw driver marker lines", markers(original), Counter(site.line for site in warning_sites.elements()))
    if any(site.level != "warning" for site in warning_sites):
        raise ValueError(f"unexpected warning levels: {warning_sites}")

    denied = original.replace("#![warn(clippy::panicking_unwrap)]",
                              "#![deny(clippy::panicking_unwrap)]", 1)
    denied_expected = driver(folder, denied, NAMES)
    denied_sites = locations(denied_expected)
    expected_denied = Counter(
        Finding(site.lint, site.path, site.line, site.column, "error")
        for site in warning_sites
    )
    require("deny exact starts and levels", expected_denied, denied_sites)
    require("denied positive count", 21, sum(denied_sites.values()))

    changed = original.replace(
        'if value.is_some() {} else { println!("{:?}", value.unwrap()); } // edit',
        'if value.is_some() {} else { println!("{:?}", other.unwrap()); } // edit',
        1,
    )
    if changed == original:
        raise ValueError("the edit did not change the selected unwrap receiver")
    changed_expected = driver(folder, changed, NAMES)
    require("edited positive count", 20, sum(locations(changed_expected).values()))

    for clippy in (False, True):
        report = check(root, original, NAMES, warning_expected, clippy=clippy)
        changed_report = check(root, changed, NAMES, changed_expected, clippy=clippy)
        check(root, denied, NAMES, denied_expected, clippy=clippy)
        unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy)
        gaps = [
            gap for gap in unresolved["configuration_gaps"]
            if gap["kind"] == "unexpanded"
            and gap["path"] == "main.rs"
            and gap["name"] == LINT
            and gap["reason"] == "unresolved"
        ]
        if unresolved["outcome"] != "incomplete" or len(gaps) != 1 or gaps[0]["count"] != 1:
            raise ValueError(("unresolved format-argument evidence was not reported", gaps))
        if any(diagnostic["code"] == LINT for diagnostic in unresolved["diagnostics"]):
            raise ValueError("unresolved unwrap evidence produced a lint")
        edits(root, (original, report), (changed, changed_report), clippy=clippy)

    print("formatted panicking unwrap controls, levels, unresolved gap, and edit matched")
