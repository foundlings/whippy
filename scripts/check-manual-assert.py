"""Check the written manual_assert subset against pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::manual_assert"
MESSAGE = "only a `panic!` in `if`-then statement"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::manual_assert)]
fn positive(flag: bool) {
    if flag { // positive
        panic!("failed");
    }
    if !flag { // positive
        panic!("failed again");
    }
}
fn excluded(flag: bool) {
    if flag { // else
        panic!("no");
    } else { () }
    if flag { // extra
        let _value = 1;
        panic!("no");
    }
    if flag &&
        !flag { // multiline
        panic!("no");
    }
    if flag { // other macro
        todo!("no");
    }
}
fn main() {}
'''


def expected(text, *, driver_only=False):
    result = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        marker = line.partition("// ")[2]
        if marker == "positive":
            site = Finding(LINT, "main.rs", number, line.index("if") + 1, "warning")
            result[site, MESSAGE] += 1
    return result


def main():
    changed = SOURCE.replace('panic!("failed");', 'panic!("changed");')
    changed = changed.replace('    if !flag { // positive\n        panic!("failed again");\n    }\n', '')
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        require("pinned manual_assert", expected(SOURCE, driver_only=True),
                driver(directory, SOURCE, {LINT}))
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, expected(SOURCE), messages=True, clippy=clippy)
            edited = check(root, changed, {LINT}, expected(changed), messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)
    print("Written manual_assert locations, levels and served reversal matched.")


if __name__ == "__main__":
    main()
