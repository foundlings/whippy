"""Compare inline trait bounds with pinned Clippy spans, edits and reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::inline_trait_bounds"
NAMES = {LINT}
SOURCE = """#![warn(clippy::inline_trait_bounds)]
#![allow(dead_code, unused_variables, invalid_type_param_default)]

fn before_return<T: Copy + Clone, const N: usize>(value: T) -> T { value }
fn two_bounds<'a: 'b, 'b, T: Clone = i32>(value: &'a T) -> &'b T { value }
#[allow(clippy::multiple_bound_locations)]
fn combined<T: Copy, U: Clone>(value: U) where T: std::fmt::Debug {}
trait Screen {
    fn display<V: Copy>(&self, value: V);
    fn default_format<V: Clone>(&self, value: V) {}
}
struct Local;
impl Screen for Local {
    fn display<V: Copy>(&self, value: V) {}
}
impl Local {
    fn optional<V: Default>(&self) -> Option<V> { None }
}
#[automatically_derived]
mod generated { pub fn hidden<V: Copy>() {} }
struct BoundsOnType<V: Copy>(V);
fn where_only<V>() where V: Copy {}
#[allow(clippy::inline_trait_bounds)]
fn allowed<V: Copy>() {}
fn main() {}
"""


def run():
    source = SOURCE
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        suggestions = Counter()
        ranges = Counter()
        original = driver(folder, source, NAMES, suggestions=suggestions, primary_ranges=ranges)
        require("pinned locations", 7, locations(original).total())
        baseline = check(root, source, NAMES, original, clippy=True)
        require("primary ranges", ranges, primary_ranges(baseline, NAMES))
        original_groups = Counter(
            group for (_, group), count in suggestions.items() for _ in range(count)
        )
        reported_groups = Counter(
            group for row in baseline["diagnostics"] if row["code"] == LINT
            for group in scan_groups(row, lambda name: name)
        )
        require("machine edits", original_groups, reported_groups)
        if any(edit[4] != "MachineApplicable" for group in reported_groups for edit in group):
            raise ValueError("inline-bound edits are not machine applicable")

        for level in ("deny", "allow"):
            changed_level = source.replace("#![warn(", f"#![{level}(", 1)
            pinned = driver(folder, changed_level, NAMES)
            require(f"pinned {level} count", 7 if level == "deny" else 0, locations(pinned).total())
            check(root, changed_level, NAMES, pinned, clippy=True)

        transformed = apply(source, reported_groups)
        clean_pinned = driver(folder, transformed, NAMES)
        require("applied edits clear pinned findings", Counter(), locations(clean_pinned))
        clean = check(root, transformed, NAMES, clean_pinned, clippy=True)
        edits(root, (source, baseline), (transformed, clean), clippy=True)


def apply(source, groups):
    offsets = [0]
    for line in source.splitlines(keepends=True):
        offsets.append(offsets[-1] + len(line))
    changes = [edit for group in groups for edit in group]
    for _, (line, start), (end_line, end), replacement, applicability in sorted(changes, reverse=True):
        if applicability != "MachineApplicable":
            raise ValueError("unexpected edit applicability")
        beginning = offsets[line - 1] + start - 1
        ending = offsets[end_line - 1] + end - 1
        source = source[:beginning] + replacement + source[ending:]
    return source


if __name__ == "__main__":
    run()
