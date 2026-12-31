"""Compare direct crossed field operations with pinned Clippy and both profiles."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::suspicious_operation_groupings"
SOURCE = """#![warn(clippy::suspicious_operation_groupings)]
#![allow(dead_code)]
struct S { a: i32, b: i32, c: i32, d: i32 }
fn comparison(s1: &S, s2: &S) -> bool {
    s1.a < s2.a && s1.a < s2.b
}
fn product_four(s1: &S, s2: &S) -> i32 {
    s1.a * s2.a + s1.b * s2.b + s1.c * s2.b + s1.d * s2.d
}
fn product_three(s1: &S, s2: &S) -> i32 {
    s1.a * s2.a + s1.b * s2.c + s1.c * s2.c
}
fn aligned(s1: &S, s2: &S) -> i32 {
    s1.a * s2.a + s1.b * s2.b + s1.c * s2.c
}
#[allow(clippy::suspicious_operation_groupings)]
fn locally_allowed(s1: &S, s2: &S) -> bool {
    s1.a < s2.a && s1.a < s2.b
}
#[deny(clippy::suspicious_operation_groupings)]
fn locally_denied(s1: &S, s2: &S) -> bool {
    s1.a < s2.a && s1.a < s2.b
}
fn mixed_shape(s1: &S, s2: &S) -> bool {
    s1.a < s2.a && s1.b < s2.b + s2.c
}
fn lone(s1: &S, s2: &S) -> bool {
    s1.a < s2.b
}
fn cross_product(s1: &S, s2: &S) -> (i32, i32, i32) {
    (s1.b * s2.c - s1.c * s2.b, s1.c * s2.a - s1.a * s2.c, s1.a * s2.b - s1.b * s2.a)
}
fn unique_prefix(s1: &S, s2: &S) -> i32 {
    s1.a * s2.a + s1.b * s2.c + s1.c * s2.d
}
fn right_associated(s1: &S, s2: &S) -> i32 {
    s1.a * s2.a + (s1.d * s2.b + s1.c * s2.c)
}
fn ambiguous(s1: &S, s2: &S) -> i32 {
    s1.b * s2.c + s1.c * s2.d + s1.a * s2.a
}
fn main() {}
"""


def verify(folder, root, text, expected_count, *, clippy):
    expected = driver(folder, text, {LINT})
    actual_sites = locations(expected)
    require("original controls, repair and deny", expected_count, actual_sites.total())
    if expected_count == 6:
        controls = Counter({
            Finding(LINT, "main.rs", 5, 20, "warning"): 1,
            Finding(LINT, "main.rs", 8, 33, "warning"): 1,
            Finding(LINT, "main.rs", 11, 19, "warning"): 1,
            Finding(LINT, "main.rs", 22, 20, "error"): 1,
            Finding(LINT, "main.rs", 34, 19, "warning"): 1,
            Finding(LINT, "main.rs", 37, 20, "warning"): 1,
        })
        require("pinned original primary starts and levels", controls, actual_sites)
    else:
        controls = Counter({
            Finding(LINT, "main.rs", 8, 33, "warning"): 1,
            Finding(LINT, "main.rs", 11, 19, "warning"): 1,
            Finding(LINT, "main.rs", 22, 20, "error"): 1,
            Finding(LINT, "main.rs", 34, 19, "warning"): 1,
            Finding(LINT, "main.rs", 37, 20, "warning"): 1,
        })
        require("repaired primary starts and levels", controls, actual_sites)
    report = check(root, text, {LINT}, expected, clippy=clippy)
    observed = Counter(
        Finding(row["code"], row["path"], row["line"], row["column"], row["severity"])
        for row in report["diagnostics"] if row["code"] == LINT
    )
    require("locations and levels", actual_sites, observed)
    return report


def main():
    corrected = SOURCE.replace("s1.a < s2.a && s1.a < s2.b", "s1.a < s2.a && s1.b < s2.b", 1)
    require("same-length repair", len(SOURCE), len(corrected))
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder, edition=2024)
        path = root / "main.rs"
        for clippy in (False, True):
            revisions = ((SOURCE, 6), (corrected, 5), (SOURCE, 6))
            reports = [verify(folder, root, text, count, clippy=clippy)
                       for text, count in revisions]
            compare_served(BINARY, root, folder / ("cache-clippy" if clippy else "cache-native"),
                           path, list(zip((text for text, _ in revisions), reports)), clippy=clippy)
        if (root / "target").exists():
            raise ValueError("unexpected inspected package build output")


if __name__ == "__main__":
    main()
