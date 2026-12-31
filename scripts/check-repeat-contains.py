"""Compare repeated String::contains conditions with pinned Clippy controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::ifs_same_cond"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code, unused_variables, clippy::all)]
#![warn(clippy::ifs_same_cond)]
fn positives() {
    let text = String::from("needle");
    if text.contains("needle") {}
    else if text.contains("needle") {}

    let second = String::from("other");
    if second.contains("other") {}
    else if second.contains("other") {}

    if true {}
    else if true {}
}
fn parameters(text: String) {
    if text.contains("needle") {}
    else if text.contains("needle") {}
}
fn mutable_receiver() {
    let mut text = String::from("needle");
    if text.contains("needle") {}
    else if text.contains("needle") {}
}
fn different_arguments() {
    let text = String::from("needle");
    if text.contains("needle") {}
    else if text.contains("other") {}
}
mod shadowed_custom {
    struct String(std::cell::Cell<bool>);
    impl String { fn from(_: &str) -> Self { Self(std::cell::Cell::new(true)) } fn contains(&self, _: &str) -> bool { self.0.replace(false) } }
    fn check() {
        let text = String::from("needle");
        if text.contains("needle") {}
        else if text.contains("needle") {}
    }
}
fn separate_chains() {
    let text = std::string::String::from("needle");
    if text.contains("needle") {}
    if text.contains("needle") {}
}
fn main() {}
'''
EDITED = SOURCE.replace('    else if second.contains("other") {}',
                        '    else if second.contains("different") {}', 1)


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        cases = []
        for text, lines, level in (
            (SOURCE, (5, 9, 12), "warning"),
            (EDITED, (5, 12), "warning"),
            (SOURCE.replace("#![warn(", "#![deny("), (5, 9, 12), "error"),
            (SOURCE.replace("fn positives()", "#[allow(clippy::ifs_same_cond)]\nfn positives()"), (), "warning"),
        ):
            companions = Counter()
            observed = driver(directory, text, NAMES, paired_primary=(LINT, companions))
            require("paired repeated-condition companions",
                    Counter((line + 1, 13) for line in lines), companions)
            require("pinned repeated-condition primary locations and levels",
                    Counter(Finding(LINT, "main.rs", line, 8, level) for line in lines),
                    locations(observed))
            cases.append((text, observed))
        for profile in (False, True):
            original, changed, _, _ = [
                (text, check(root, text, NAMES, observed, clippy=profile))
                for text, observed in cases
            ]
            edits(root, original, changed, clippy=profile)


if __name__ == "__main__":
    main()
