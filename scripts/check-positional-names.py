"""Compare named positional format arguments with both pinned drivers."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

LINT = "named_arguments_used_positionally"
NAMES = {LINT}
SOURCE = '''#![allow(unused)]
#![warn(named_arguments_used_positionally)]
fn controls() {
    println!("{}", month = 5); // site: month
    print!("{0}", year = 2026); // site: year
    let _ = format!("{0}", place = "north"); // site: place
    let _ = format_args!("{}", city = "south"); // site: city
    println!("{quantity}", quantity = 8);
    println!("{0} {amount}", 4, amount = 2);
    println!("{0} {0}", repeated = 1);
    println!("{0:1$}", value = 1, width = 2);
    println!("{value:1$}", value = 1, width = 2);
    println!("{}", missing = 1);
    macro_rules! println { ($($token:tt)*) => {} }
    println!("{0}", fake = "unused");
}
#[allow(named_arguments_used_positionally)]
fn allowed() { println!("{}", ignored = 5); }
#[expect(named_arguments_used_positionally)]
fn expected() { println!("{}", ignored = 5); }
fn inner_allow() { #![allow(named_arguments_used_positionally)] println!("{}", nested = 5); } // site: nested
fn main() {}
'''
EDITED = SOURCE.replace('println!("{}", month = 5); // site: month',
                        'println!("{month}", month = 5); // site: month', 1)


def expected_starts(source):
    return Counter((line_number, line.index(name + " =") + 1)
                   for line_number, line in enumerate(source.splitlines(), 1)
                   if "// site:" in line
                   for name in (line.partition("// site:")[2].strip(),))


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        parent = Path(temporary).resolve()
        for edition in (2021, 2024):
            folder = parent / str(edition)
            folder.mkdir()
            root = package(folder, edition=edition)
            for level in ("warn", "deny"):
                original_source = SOURCE.replace("#![warn(", f"#![{level}(")
                original = driver(folder, original_source, NAMES, edition=edition)
                starts = Counter((site.line, site.column) for site in locations(original).elements())
                require("pinned argument starts", expected_starts(original_source), starts)
                reports = [check(root, original_source, NAMES, original, clippy=clippy)
                           for clippy in (False, True)]
                changed_source = EDITED.replace("#![warn(", f"#![{level}(")
                changed = driver(folder, changed_source, NAMES, edition=edition)
                for clippy, report in zip((False, True), reports):
                    changed_report = check(root, changed_source, NAMES, changed, clippy=clippy)
                    edits(root, (original_source, report), (changed_source, changed_report),
                          clippy=clippy)
            for level in ("allow", "expect"):
                source = SOURCE.replace("#![warn(", f"#![{level}(")
                original = driver(folder, source, NAMES, edition=edition)
                require(f"pinned {level} silence", Counter(), locations(original))
                for clippy in (False, True):
                    check(root, source, NAMES, original, clippy=clippy)


if __name__ == "__main__":
    main()
