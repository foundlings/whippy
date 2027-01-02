"""Check inclusive range edits at independent argument positions."""
import json
import subprocess
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, driver, edits, package, require

LINT = "clippy::range_plus_one"
SOURCE = """#![warn(clippy::range_plus_one)]
fn consume<T: Iterator<Item = u32>>(_: T) {}
fn paired<T: Iterator<Item = u32>>(_: T, _: T) {}
fn fixed(_: std::ops::Range<u32>) {}
struct Buffer;
impl Buffer { fn drain(&mut self, _: std::ops::Range<usize>) {} }
fn direct() {
    consume(2..7 + 1);
    consume({ 3..8 + 1 });
}
#[deny(clippy::range_plus_one)]
fn edit(mut data: Vec<u8>) {
    data.drain(1..4 + 1);
}
fn quiet(mut custom: Buffer, flag: bool) {
    custom.drain(0..5 + 1);
    paired(2..7 + 1, 0..9);
    fixed(1..3 + 1);
    consume(if flag { 1..7 } else { 1..6 + 1 });
    #[allow(clippy::range_plus_one)]
    consume(1..2 + 1);
}
mod other {
    trait Iterator { type Item; }
    impl Iterator for std::ops::Range<u32> { type Item = u32; }
    fn local<T: Iterator<Item = u32>>(_: T) {}
    fn example() { local(1..5 + 1); }
}
fn main() {}
"""
# Clippy 1.100 suggests inclusive values even when the concrete parameter
# requires Range. Preserve this difference until an edit can type-check.
EXPLICIT = """#![warn(clippy::range_plus_one)]
fn consume<T: Iterator<Item = u32>>(_: T) {}
fn main() {
    consume::<std::ops::Range<u32>>(1..5 + 1);
    let mut v = vec![0; 8];
    v.drain::<std::ops::Range<usize>>(1..5 + 1);
}
"""
EDITED = SOURCE.replace("2..7 + 1", "2..=7", 1)
REPAIRED = EDITED.replace("3..8 + 1", "3..=8", 1)
REPAIRED = REPAIRED.replace("1..4 + 1", "1..=4", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        explicit_edits = Counter()
        explicit = driver(folder, EXPLICIT, {LINT}, suggestions=explicit_edits)
        require("explicit argument divergence", Counter([4, 6]),
                Counter(site.line for site, _ in explicit.elements()))
        require("pinned explicit edits", Counter({("1..=5", "MachineApplicable"): 2}),
                Counter((text, applicability) for _, group in explicit_edits.elements()
                        for _, _, _, text, applicability in group))
        # The synthetic control has two fixed type arguments. Both
        # must reject the suggested RangeInclusive in metadata checking.
        fixed = folder / "fixed.rs"
        fixed.write_text(EXPLICIT.replace("1..5 + 1", "1..=5"))
        process = subprocess.run(["rustc", "--edition=2024", "--emit=metadata",
                                  "--error-format=json", "--out-dir", folder, fixed],
                                 capture_output=True, timeout=60)
        errors = [json.loads(line) for line in process.stderr.splitlines()]
        require("fixed type mismatches", Counter({("E0308", 4): 1, ("E0308", 6): 1}),
                Counter((row["code"]["code"], span["line_start"]) for row in errors
                        if row["level"] == "error" and row.get("code")
                        for span in row["spans"] if span["is_primary"]))
        if process.returncode != 1:
            raise ValueError("expected rustc to reject concrete Range substitutions")
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (8, 9, 13), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (9, 13), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
            fixture = Path(__file__).with_name("fixtures") / "range_call_arguments.rs"
            compare(folder, root, LINT, fixture.read_text(), (8, 10, 12), companions=0,
                    applicability="MachineApplicable", clippy=profile)
            check(root, EXPLICIT, {LINT}, Counter(), clippy=profile)
