"""Compare written diverging else controls and served edits with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::redundant_else"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_else)]
fn work() {}
fn direct(flag: bool) {
    if flag { panic!("direct"); } else { work(); }
}
fn nested(flag: bool) {
    if flag { { panic!("nested") } } else { work(); }
}
fn matched(flag: bool, value: u8) {
    if flag { match value { 0 => return, _ => panic!("arm") } } else { work(); }
}
fn complete_if(flag: bool, inner: bool) {
    if flag { if inner { panic!() } else { return; } } else { work(); }
}
fn chain(first: bool, second: bool) {
    if first { panic!() } else if second { return; } else { work(); }
}
fn explicit(flag: bool) {
    if flag { return; } else { work(); }
}
mod shadowed {
    macro_rules! panic { ($message:literal) => {{}} }
    fn local(flag: bool) { if flag { panic!("shadowed"); } else { super::work(); } }
}
fn excluded(flag: bool, inner: bool, value: u8) {
    if flag { match value { 0 if inner => return, _ => work() } } else { work(); }
    if flag { match value { 0 => return, _ => work() } } else { work(); }
    let _ = if flag { panic!() } else { 1 };
}
fn main() {}
'''
EDITED = SOURCE.replace("else { work(); }", "work();", 6).replace("else { return; }", "return;")


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        ranges, suggestions = Counter(), Counter()
        original_driver = driver(
            driver_folder, SOURCE, NAMES, primary_ranges=ranges, suggestions=suggestions
        )
        require("seven authored diverging else warnings", 7, locations(original_driver).total())
        require("seven simple statement suggestions", 7, suggestions.total())
        edited_driver = driver(driver_folder, EDITED, NAMES)
        require("cleaned source has no redundant else", Counter(), locations(edited_driver))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, original_driver, messages=True, clippy=clippy)
            require("complete primary spans", ranges, primary_ranges(original, NAMES))
            actual_edits = Counter(
                (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                for row in original["diagnostics"] if row["code"] == LINT
                for group in scan_groups(row, lambda path: path)
            )
            require("replacement text and applicability", suggestions, actual_edits)
            changed = check(root, EDITED, NAMES, edited_driver, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), (SOURCE, original), clippy=clippy)
    print("Diverging else diagnostics, spans, edits and served reversal matched Clippy.")


if __name__ == "__main__":
    main()
