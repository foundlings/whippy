"""Compare empty-string comparisons in printed macro arguments with Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::comparison_to_empty"
SOURCE = r'''#![warn(clippy::comparison_to_empty)]
#![allow(dead_code)]
use std::ops::Deref;

struct Label(&'static str);
impl Deref for Label {
    type Target = str;
    fn deref(&self) -> &str { self.0 }
}
struct Caption(Label);
impl Deref for Caption {
    type Target = Label;
    fn deref(&self) -> &Label { &self.0 }
}
struct Lookalike;
impl PartialEq<&str> for Lookalike {
    fn eq(&self, _: &&str) -> bool { false }
}

fn controls(s: &str, s1: &&str, s2: &&&str, s3: &&&&str, s4: &&&&&str,
            s5: &&&&&&str, s6: &&&&&&&str, d2s: Caption,
            lookalike: Lookalike) {
    println!("{}", *s1 == ""); // warn
    println!("{}", **s2 == ""); // warn
    println!("{}", ***s3 == ""); // warn
    println!("{}", ****s4 == ""); // warn
    println!("{}", *****s5 == ""); // warn
    println!("{}", ******(s6) == ""); // warn
    println!("{}", &**d2s == ""); // warn
    println!("{}", std::borrow::Cow::Borrowed("") == ""); // warn
    println!("{} {}", s == "", s != ""); // warn-pair
    println!("{}", s == "nonempty");
    println!("{}", lookalike == "");
    println!("{}", lookalike == "");
}

fn shadowed(s: &str) {
    macro_rules! println { ($($tokens:tt)*) => { () }; }
    println!("{}", s == "");
}
fn main() {}
'''


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if line.rstrip().endswith("// warn"):
            marked[(number, line.rfind(", ", 0, line.index("==")) + 3)] += 1
        elif line.rstrip().endswith("// warn-pair"):
            if 's == ""' in line:
                marked[(number, line.rfind(", ", 0, line.index("==")) + 3)] += 1
            if 's != ""' in line:
                marked[(number, line.rfind(", ", 0, line.index("!=")) + 3)] += 1
    actual = Counter((site.line, site.column) for site, count in locations(expected).items()
                     for _ in range(count))
    require("pinned printed empty-comparison locations and multiplicities", marked, actual)
    return expected


def main():
    changed = SOURCE.replace(', s == ""', ', s == "x"', 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected = expected_at(folder, SOURCE)
        changed_expected = expected_at(folder, changed)
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=clippy)
            edited = check(root, changed, {LINT}, changed_expected,
                           messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)
    print("Pinned printed empty-comparison controls and served reversal matched.")


if __name__ == "__main__":
    main()
