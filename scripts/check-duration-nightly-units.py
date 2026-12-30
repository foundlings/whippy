"""Compare crate-owned Duration constructor features with pinned Clippy."""
from collections import Counter
import os
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::duration_suboptimal_units"
ROOT = """#![warn(clippy::duration_suboptimal_units)]
#![allow(dead_code)]
mod shared;
fn main() {}
"""
ENABLED = '#![feature(duration_constructors)]\n' + ROOT
SHARED = """use std::time::Duration;
fn written() {
    let _ = Duration::from_hours(24 * 7);
    let _ = Duration::from_hours(24_000);
    let _ = Duration::from_hours(24);
    let _ = Duration::from_hours(25);
}
"""
DAYS = """
use std::time::Duration;
fn nightly() {
    let _ = Duration::from_days(7 * 4);
}
"""


def pinned(reference):
    os.environ["RUSTC_BOOTSTRAP"] = "1"
    try:
        (reference / "shared.rs").write_text(SHARED)
        enabled = driver(reference, ENABLED + DAYS, {LINT}, modules=("shared.rs",))
        disabled = driver(reference, ROOT, {LINT}, modules=("shared.rs",))
    finally:
        del os.environ["RUSTC_BOOTSTRAP"]
    actual = Counter((site.path, site.line, site.column) for site in locations(enabled))
    require("pinned feature locations", Counter({
        ("shared.rs", 3, 13): 1, ("shared.rs", 4, 13): 1, ("main.rs", 9, 13): 1,
    }), actual)
    require("pinned disabled feature", Counter(), locations(disabled))
    return enabled, disabled


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        enabled_expected, disabled_expected = pinned(reference)
        (root / "shared.rs").write_text(SHARED)
        (root / "plain.rs").write_text(ROOT)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text() + '[[bin]]\nname="plain"\npath="plain.rs"\ntest=false\n')
        initial = check(root, ENABLED + DAYS, {LINT}, enabled_expected, messages=True, clippy=True)
        changed = check(root, ROOT, {LINT}, disabled_expected, messages=True, clippy=True)
        targets = {finding["target"] for finding in initial["diagnostics"] if finding["code"] == LINT}
        require("feature diagnostics belong to the owning target", {"control"}, targets)
        edits(root, (ENABLED + DAYS, initial), (ROOT, changed), clippy=True)
    print("Pinned nightly Duration units and per-target served reversal matched.")


if __name__ == "__main__":
    main()
