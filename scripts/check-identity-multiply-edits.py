"""Compare named-constant multiplication edits with pinned Clippy and served scans."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::identity_op"
SOURCE = """#![allow(dead_code)]
const FREE: i32 = 7;
struct Assoc;
impl Assoc { const VALUE: i32 = 11; }
trait Bound { const VALUE: i32; }
impl Bound for Assoc { const VALUE: i32 = 13; }

fn free_left() -> i32 {
    1 * FREE
}
fn free_right() -> i32 {
    FREE * 1
}
fn associated_left() -> i32 {
    1 * Assoc::VALUE
}
fn associated_right() -> i32 {
    Assoc::VALUE * 1
}
fn qualified_left() -> i32 {
    1 * <Assoc as Bound>::VALUE
}
fn qualified_right() -> i32 {
    <Assoc as Bound>::VALUE * 1
}
fn generic<V: Bound>() -> i32 {
    1 * V::VALUE
}

fn main() {}
"""

NEGATIVE = """#![allow(dead_code)]
const FREE: i32 = 7;
struct Custom;
impl std::ops::Mul<i32> for Custom {
    type Output = i32;
    fn mul(self, _: i32) -> i32 { 7 }
}
fn custom(value: Custom) { let _ = value * 1; }
fn other_factor() { let _ = FREE * 2; }
fn unsupported_path() { let _ = FREE.abs() * 1; }
fn comment_loss() { let _ = 1 /* keep this */ * FREE; }
fn other_operator() { let _ = FREE / 1; }
fn main() {}
"""


def expected_edits(reference):
    return Counter({
        (site, (("main.rs", (site.line, 5),
                (site.line, len(SOURCE.splitlines()[site.line - 1]) + 1),
                replacement, "MachineApplicable"),)): 1
        for site, replacement in (
            (Finding(LINT, "main.rs", 9, 5, "warning"), "FREE"),
            (Finding(LINT, "main.rs", 12, 5, "warning"), "FREE"),
            (Finding(LINT, "main.rs", 15, 5, "warning"), "Assoc::VALUE"),
            (Finding(LINT, "main.rs", 18, 5, "warning"), "Assoc::VALUE"),
            (Finding(LINT, "main.rs", 21, 5, "warning"), "<Assoc as Bound>::VALUE"),
            (Finding(LINT, "main.rs", 24, 5, "warning"), "<Assoc as Bound>::VALUE"),
            (Finding(LINT, "main.rs", 27, 5, "warning"), "V::VALUE"),
        )
    })


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        pinned_edits = Counter()
        reference = driver(directory, SOURCE, {LINT}, suggestions=pinned_edits)
        expected = expected_edits(reference)
        require("pinned multiplication diagnostics", Counter({
            Finding(LINT, "main.rs", line, 5, "warning"): 1
            for line in (9, 12, 15, 18, 21, 24, 27)
        }), locations(reference))
        require("pinned exact replacements", expected, pinned_edits)

        before = check(root, SOURCE, {LINT}, reference, messages=True, clippy=True)
        observed_edits = Counter(
            (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
            for row in before["diagnostics"] if row["code"] == LINT
            for group in scan_groups(row, lambda path: path)
        )
        require("served exact replacements", expected, observed_edits)

        changed = SOURCE
        for old, new in (
            ("1 * FREE", "FREE"), ("FREE * 1", "FREE"),
            ("1 * Assoc::VALUE", "Assoc::VALUE"),
            ("Assoc::VALUE * 1", "Assoc::VALUE"),
            ("1 * <Assoc as Bound>::VALUE", "<Assoc as Bound>::VALUE"),
            ("<Assoc as Bound>::VALUE * 1", "<Assoc as Bound>::VALUE"),
            ("1 * V::VALUE", "V::VALUE"),
        ):
            changed = changed.replace(old, new)
        after_expected = driver(directory, changed, {LINT})
        after = check(root, changed, {LINT}, after_expected, messages=True, clippy=True)
        require("applied edit removed findings", Counter(), locations(after_expected))
        check(root, NEGATIVE, {LINT}, driver(directory, NEGATIVE, {LINT}),
              messages=True, clippy=True)
        if any(row.get("suggestions") for row in check(
                root, NEGATIVE, {LINT}, driver(directory, NEGATIVE, {LINT}),
                messages=True, clippy=True)["diagnostics"] if row["code"] == LINT):
            raise ValueError("unsupported multiplication shape received an edit")
        from edit_observations import compare_served
        compare_served(BINARY, root, directory / "cache", root / "main.rs",
                       [(SOURCE, before), (changed, after), (SOURCE, before)], profile="clippy")
    print("Pinned constant multiplications match exact edits, exclusions, and served reversal.")


if __name__ == "__main__":
    main()
