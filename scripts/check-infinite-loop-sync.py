"""Compare written synchronous infinite loops with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::infinite_loop"
SOURCE = """#![warn(clippy::infinite_loop)]
#![allow(dead_code, unreachable_code, unused_labels, clippy::never_loop)]

fn tick() {}

fn written() {
    loop { // warn
        tick();
        let _callback = || { return; };
        fn separate() -> ! { std::process::abort() }
    }
}

fn labeled(flag: bool) {
    'cycle: loop { // warn
        loop {
            if flag { break; }
            continue 'cycle;
        }
    }
}

fn transfers(flag: bool) {
    'outside: loop {
        loop {
            if flag { return; }
            break 'outside;
        }
    }
}

fn declared_never() -> ! {
    loop {
        tick();
    }
}

struct Halt;
impl Halt {
    fn stop(&self) -> ! { std::process::abort() }
}

fn calls(flag: bool, halt: Halt) {
    loop {
        if flag { halt.stop(); }
    }
    loop {
        if flag { declared_never(); }
    }
}

fn callbacks(flag: bool) {
    let _inferred = || {
        loop { // warn
            if flag { tick(); }
        }
    };
    let _explicit = || -> ! {
        loop { tick(); }
    };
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
        "loop { // warn\n        tick();",
        "loop {\n        if std::thread::panicking() { break; }\n        tick();",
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
    print("Pinned written infinite loops and served reversal matched.")


if __name__ == "__main__":
    main()
