"""Compare dynamic format count borrows with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::useless_borrows_in_formatting"
NAMES = {LINT}
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::useless_borrows_in_formatting)]
fn controls(value: f64, width: usize, precision: usize) {
    println!("{0:1$.2$}", &value, &width, &precision); // sites: value width precision
    println!("{0:1$.2$?}", &value, &width, &precision); // sites: value width precision
    println!("{0:1$.2$}", value, &width, precision); // sites: width
    println!("{0:1$.2$}", value, width, &precision); // sites: precision
    println!("{:.*}", &precision, &value); // sites: precision value
    println!("{0:1$.2$}", &value, width, precision); // sites: value
    println!("{:p}", &&value);
    let bytes: &[u8] = &[1, 2];
    println!("{:?}", &bytes[..]);
}
#[allow(clippy::useless_borrows_in_formatting)]
fn allowed(value: usize, width: usize) { println!("{0:1$}", value, &width); }
#[expect(clippy::useless_borrows_in_formatting)]
fn expected(value: usize, width: usize) { println!("{0:1$}", value, &width); }
#[deny(clippy::useless_borrows_in_formatting)]
fn denied(value: usize, width: usize) { println!("{0:1$}", value, &width); } // sites: deny-width
mod shadowed {
    macro_rules! println { ($($tokens:tt)*) => {}; }
    pub fn quiet(value: usize, width: usize) { println!("{0:1$}", value, &width); }
}
fn main() {}
'''
EDITED = SOURCE.replace("&width, &precision); // sites: value width precision",
                        "width, &precision); // sites: value precision", 1)


def expected_sites(source):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if "// sites:" not in line:
            continue
        names = line.partition("// sites:")[2].split()
        level = "error" if "deny-width" in names else "warning"
        for name in names:
            if name == "deny-width":
                name = "width"
            column = line.index(f"&{name}") + 1
            expected[Finding(LINT, "main.rs", line_number, column, level)] += 1
    return expected


def verify(root, folder, source, edition):
    original = driver(folder, source, NAMES, edition=edition)
    require("independent width and precision sites", expected_sites(source),
            locations(original))
    reports = []
    for profile in (False, True):
        reports.append((profile, check(root, source, NAMES, original, clippy=profile)))
    return original, reports


def main():
    for edition in (2021, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder, edition=edition)
            original, reports = verify(root, folder, SOURCE, edition)
            changed, edited_reports = verify(root, folder, EDITED, edition)
            require("preserved original control locations", expected_sites(SOURCE),
                    locations(original))
            for (profile, report), (_, edited_report) in zip(reports, edited_reports):
                edits(root, (SOURCE, report), (EDITED, edited_report), clippy=profile)


if __name__ == "__main__":
    main()
