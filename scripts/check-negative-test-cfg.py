"""Check active cfg negation, scope and occurrence counts against Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::cfg_not_test"
SOURCE = """#![warn(clippy::cfg_not_test)]
#[cfg(not(test))] // warn
fn written() {}
#[cfg(any(not(test), not(test)))] // warn
fn duplicate() {}
#[cfg(not(not(not(test))))] // warn
fn triple() {}
#[cfg(not(not(test)))]
fn even() {}
#[cfg(test)]
fn positive() {}
#[cfg(not(windows))]
fn unrelated() {}
#[cfg(any())]
mod inactive {
    #[cfg(not(test))]
    fn hidden() {}
}
#[allow(clippy::cfg_not_test)]
#[cfg(not(test))]
fn quiet() {}
#[deny(clippy::cfg_not_test)]
fn main() {
    #[cfg(all(not(test), all()))] // deny
    let _ = 1;
    #[cfg(not(any(test, any())))] // deny
    drop(());
}
"""
EDIT = SOURCE.replace("#[cfg(not(test))] // warn", "#[cfg(test)]", 1)
DEFAULT = "#[cfg(not(test))] fn main() {}\n"


def reference(directory, text):
    result = driver(directory, text, {LINT})
    expected = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        _, _, mark = line.partition("// ")
        if mark in {"warn", "deny"}:
            level = "error" if mark == "deny" else "warning"
            expected[Finding(LINT, "main.rs", number, line.index("#") + 1, level)] += 1
    require("active negated test predicates", expected, locations(result))
    return result


def main():
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        controls = [(text, reference(folder, text)) for text in (SOURCE, EDIT, DEFAULT)]
        for profile in (False, True):
            original, changed, _ = [
                (text, check(root, text, {LINT}, expected, messages=True, clippy=profile))
                for text, expected in controls
            ]
            edits(root, original, changed, clippy=profile)
    print("Negated test predicates and served polarity reversal matched in both profiles")


if __name__ == "__main__":
    main()
