"""Check written redundant else blocks against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::redundant_else"
MESSAGE = "redundant else block"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::redundant_else)]
fn work() {}
fn direct(flag: bool) {
    if flag {
        return; // edited
    } else { // warning
        work();
    }
    work();
}
fn chain(first: bool, second: bool) {
    if first {
        return;
    } else if second {
        return
    } else { // warning
        work();
    }
}
#[deny(clippy::redundant_else)]
fn exits(values: &[i32]) {
    for &number in values {
        if number > 0 {
            break;
        } else if number < 0 {
            continue
        } else { // error
            work();
        }
    }
}
fn nonterminal(first: bool, second: bool) {
    if first {
        work();
    } else if second {
        return;
    } else {
        work();
    }
}
fn argument(flag: bool) -> i32 {
    std::hint::black_box(if flag { return 1 } else { 2 })
}
fn stop() -> ! { loop {} }
fn typed(flag: bool) -> i32 {
    if flag {
        stop()
    } else { // driver-only
        1
    }
}
#[allow(clippy::redundant_else)]
fn allowed(flag: bool) {
    if flag {
        return;
    } else {
        work();
    }
}
fn main() {}
"""


def expected(text, *, driver_only=False):
    result = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        marker = line.partition("// ")[2]
        if marker in ("warning", "error") or driver_only and marker == "driver-only":
            level = "error" if marker == "error" else "warning"
            site = Finding(LINT, "main.rs", number, line.index("}") + 2, level)
            result[site, MESSAGE] += 1
    return result


def main():
    changed = SOURCE.replace("return; // edited", "work(); // edited")
    changed = changed.replace("} else { // warning", "} else {", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for text in (SOURCE, changed):
            require("pinned redundant else", expected(text, driver_only=True),
                    driver(directory, text, {LINT}))
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, expected(SOURCE), messages=True, clippy=clippy)
            edited = check(root, changed, {LINT}, expected(changed), messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)
    print("Written redundant else sites, messages, levels and served reversal matched.")


if __name__ == "__main__":
    main()
