"""Only move identical bodies past an arm with disjoint literal values."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::match_same_arms"
CASES = [("u8", "0x1", "1"), ("u16", "0b1100", "12u16"), ("u32", "0o20", "1_6"),
         ("i32", "0x0_3i32", "3"), ("i16", "-0x2", "-2"), ("i8", "-0", "0"), ("u8", "b'A'", "65u8"),
         ("u128", "0xffff_ffff_ffff_ffff_ffff_ffff_ffff_ffff", str(2**128 - 1))]


def generate(changed):
    lines = ["#![warn(clippy::match_same_arms)]", "#![allow(dead_code)]"]
    starts, seconds = Counter(), Counter()
    for number, (ty, first, overlap) in enumerate(CASES):
        middle = "7" if changed else overlap
        lines += [f"fn compare_{number}(value: ({ty}, u8, u8)) -> u8 {{",
                  "    match value {",
                  f"        ({first}, 2, _) => 10,",
                  f"        ({middle}, _, 5) => 20,",
                  "        (_, 3, 5) => 10,",
                  "        _ => 30,",
                  "    }", "}"]
        # The pinned pass treats a negated literal as an unknown overlap.
        if changed and not first.startswith("-"):
            starts[Finding(LINT, "main.rs", len(lines) - 5, 9, "warning")] += 1
            seconds[len(lines) - 3, 9] += 1
    lines += ["fn adjacent(value: u8) -> u8 {", "    match value {", "        1 => 10,",
              "        2 => 10,", "        _ => 30,", "    }", "}", "fn main() {}"]
    starts[Finding(LINT, "main.rs", len(lines) - 5, 9, "warning")] += 1
    seconds[len(lines) - 4, 9] += 1
    return "\n".join(lines) + "\n", starts, seconds


def verify(folder):
    root = package(folder)
    observations = []
    for changed in (False, True):
        text, starts, companions = generate(changed)
        paired = Counter()
        expected = driver(folder, text, [LINT], paired_primary=(LINT, paired))
        require("driver first spans", starts, locations(expected))
        require("driver other spans", companions, paired)
        print("driver pairs", starts.total(), flush=True)
        observations.append((text, expected))
    scans = [(text, check(root, text, [LINT], expected)) for text, expected in observations]
    edits(root, *scans)
    print("integer overlap, disjoint edit and reversal matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
