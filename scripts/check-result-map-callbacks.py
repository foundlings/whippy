"""Compare discarded Result maps and callback return forms with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::result_map_unit_fn"
SOURCE = """#![warn(clippy::result_map_unit_fn)]
#![allow(dead_code, unused_variables)]
struct Custom;
impl Custom { fn map(self, _: fn(i32)) {} }
fn changed(_: i32) {}
fn unit(_: i32) {}
fn never(_: i32) -> ! { loop {} }
fn value(_: i32) -> i32 { 1 }
fn cases(result: Result<i32, i32>, custom: Custom) {
    result.map(changed); // hit
    result.map(unit); // hit
    result.map(never); // hit
    result.map(|n| unit(n)); // hit
    result.map(|n| never(n)); // hit
    result.map(|n| { unit(n) }); // hit
    result.map(|n| { unit(n); }); // hit
    result.map(|n| { never(n) }); // hit
    result.map(|n| { never(n); }); // hit
    result.map(value);
    let _ = result.map(unit);
    custom.map(unit);
    let callback: fn(i32) = unit;
    result.map(callback);
}
fn main() {}
"""
EDITED = SOURCE.replace("fn changed(_: i32) {}", "fn changed(_: i32) -> i32 { 1 }")


def expected(reference, source):
    wanted = Counter(
        Finding(LINT, "main.rs", line, 5, "warning")
        for line, text in enumerate(source.splitlines(), 1)
        if text.endswith("// hit") and (source == SOURCE or "map(changed)" not in text)
    )
    report = driver(reference, source, {LINT})
    require("pinned callback controls", wanted, locations(report))
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        before, after = (expected(reference, text) for text in (SOURCE, EDITED))
        for clippy in (False, True):
            first = SOURCE, check(root, SOURCE, {LINT}, before, messages=True, clippy=clippy)
            second = EDITED, check(root, EDITED, {LINT}, after, messages=True, clippy=clippy)
            edits(root, first, second, clippy=clippy)
    print("nine discarded Result callback forms, exclusions and served reversal matched")


if __name__ == "__main__":
    main()
