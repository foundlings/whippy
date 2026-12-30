"""Compare written infinite loops with declarative macros with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::infinite_loop"
SOURCE = """#![warn(clippy::infinite_loop)]
#![allow(dead_code, unreachable_code, clippy::never_loop)]

macro_rules! local_step {
    () => { std::hint::spin_loop() };
}
macro_rules! exit_now {
    () => { return };
}
macro_rules! leave {
    () => { break };
}

fn preserve(value: Option<u8>) {
    loop { // warn
        if let Some(value) = value {
            println!("value {value}");
        }
    }
}

fn inspect(value: Option<u8>) {
    loop { // warn
        let _ = matches!(value, Some(number) if number != 0);
        let _callback = || { return; };
        local_step!();
    }
}

fn early(flag: bool) {
    loop {
        if flag { exit_now!(); }
    }
    loop {
        if flag { leave!(); }
    }
}

fn standard(flag: bool) {
    loop {
        if flag { panic!("stop"); }
    }
    loop {
        assert!(flag);
    }
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, len(line) - len(line.lstrip()) + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned infinite loop locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "() => { std::hint::spin_loop() };",
        "() => { if std::thread::panicking() { return; } };",
    ).replace(
        "loop { // warn\n        let _ = matches!",
        "loop {\n        let _ = matches!",
        1,
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned declarative loop bodies and served reversal matched.")


if __name__ == "__main__":
    main()
