"""Compare two mask checks on generated comparisons, casts and runtime values."""
from collections import Counter
from itertools import product
import operator
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

BAD = "clippy::bad_bit_mask"
INEFFECTIVE = "clippy::ineffective_bit_mask"
NAMES = (BAD, INEFFECTIVE)


def generated():
    rows = ["#![allow(dead_code, unused_comparisons, clippy::all)]",
            "#![warn(clippy::bad_bit_mask,clippy::ineffective_bit_mask)]",
            "fn example(x: u8) {"]
    cases = list(product("&|^", ["==", "!=", ">", "<=", ">=", "<"],
                         [0, 1, 2, 3, 5, 8], [0, 1, 2, 3, 4, 5, 8]))
    rows.extend(f"    let _ = x {op} {mask} {cmp} {bound};" for op, cmp, mask, bound in cases)
    rows += ["}", "fn main() {}"]
    return cases, "\n".join(rows) + "\n"


def truth_table(reference, cases):
    operations = {"&": operator.and_, "|": operator.or_, "^": operator.xor}
    comparisons = {"==": operator.eq, "!=": operator.ne, "<": operator.lt, ">": operator.gt,
                   "<=": operator.le, ">=": operator.ge}
    native = Counter()
    for (site, message), count in reference.items():
        op, cmp, mask, bound = cases[site.line - 4]
        results = {comparisons[cmp](operations[op](value, mask), bound) for value in range(256)}
        if site.lint == BAD:
            outcome, = results
            message = f"this comparison is always {str(outcome).lower()}"
        elif not all(comparisons[cmp](operations[op](value, mask), bound)
                     == comparisons[cmp](value, bound) for value in range(256)):
            raise ValueError(("mask affects comparison", site))
        native[site, message] += count
    if (native - reference).total() != 70:
        raise ValueError("review the pinned diagnostic wording differences")
    return native


def verify(directory):
    root = package(directory)
    original = Path("corpus/masks/main.rs").read_text()
    changed = original.replace("MASK:u32=3", "MASK:u32=7")
    before = driver(directory, original, NAMES)
    after = driver(directory, changed, NAMES)
    expected = {7, 8, 9, 10, 11, 12, 13, 14, 19, 20, 21, 28}
    if (before.total() != 13 or after.total() != 11
            or {s.line for s in locations(before)} != expected
            or {s.line for s in locations(after)} != expected - {7, 8}
            or {s.column for s in locations(before) if s.level == "error"} != {21, 41}):
        raise ValueError((before, after))
    cases, text = generated()
    count = len(cases)
    reference = driver(directory, text, NAMES)
    counts = Counter(s.lint for s in locations(reference).elements())
    if count != 756 or counts != {BAD: 282, INEFFECTIVE: 104}:
        raise ValueError((count, counts))
    print(count, "generated comparisons", counts, flush=True)
    cold = check(root, original, NAMES, before, messages=True)
    edited = check(root, changed, NAMES, after, messages=True)
    edits(root, (original, cold), (changed, edited))
    check(root, text, NAMES, truth_table(reference, cases), messages=True)
    check(root, text, NAMES, reference, messages=True, clippy=True)
    print("mask diagnostics, messages, edits and reversal matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
