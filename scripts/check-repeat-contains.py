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
    struct String;
    impl String { fn contains(&self, _: &str) -> bool { true } }
    fn check() {
        let text = String;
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
        references = []
        for text, companion_sites, primary_sites in (
            (SOURCE, Counter({(6, 13): 1, (10, 13): 1}),
             Counter({Finding(LINT, "main.rs", line, 8, "warning"): 1 for line in (5, 9, 12)})),
            (EDITED, Counter({(6, 13): 1}),
             Counter({Finding(LINT, "main.rs", line, 8, "warning"): 1 for line in (5, 12)})),
        ):
            companions = Counter()
            observed = driver(directory, text, NAMES,
                              paired_primary=(LINT, companions))
            require("paired repeated-condition companions", companion_sites, companions)
            require("pinned repeated-condition primary locations and levels",
                    primary_sites, locations(observed))
            report = check(root, text, NAMES, observed)
            references.append((text, report))
        for directive in ("allow", "deny"):
            changed = SOURCE.replace("#![warn(", f"#![{directive}(", 1)
            companions = Counter()
            observed = driver(directory, changed, NAMES,
                              paired_primary=(LINT, companions))
            if directive == "allow":
                require("allowed repeated-condition sites", Counter(), locations(observed))
            elif any(site.level != "error" for site in locations(observed)):
                raise ValueError((directive, locations(observed)))
            check(root, changed, NAMES, observed)
        edits(root, *references)
    print("repeated literal String::contains controls matched pinned sites and reversal")


if __name__ == "__main__":
    main()
