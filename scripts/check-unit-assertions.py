"""Compare unit comparisons in standard assertions with pinned Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from tempfile import TemporaryDirectory

from clippy_tree import CACHE
from edit_observations import compare_served
from nagz_differential import parse_whippy
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::unit_cmp"
MACROS = ("assert_eq", "assert_ne", "debug_assert_eq", "debug_assert_ne")
SOURCE = r'''#![allow(dead_code, unused_macros, clippy::eq_op)]
#![warn(clippy::unit_cmp)]
fn unit() {}
fn diverge() -> ! { panic!() }
#[derive(Debug)]
struct Custom;
impl PartialEq<()> for Custom {
    fn eq(&self, _: &()) -> bool { true }
}
fn custom() -> Custom { Custom }
fn cases() {
    assert_eq!({ 1; }, { 2; }); // hit
    debug_assert_eq!({ 1; }, { 2; }); // hit
    assert_ne!({ 1; }, { 2; }); // hit
    debug_assert_ne!({ 1; }, { 2; }); // hit
    assert_eq!({ 1; }, unit()); // hit
    assert_eq!(unit(), unit()); // hit
    assert_eq!(1, 1);
    assert_eq!(unit(), ());
    assert_ne!((), unit());
    assert_eq!(diverge(), diverge());
    assert_eq!(custom(), unit());
    #[allow(clippy::unit_cmp)]
    {
        assert_eq!(unit(), unit());
    }
}
fn shadowed() {
    macro_rules! assert_eq { ($left:expr, $right:expr) => { () }; }
    assert_eq!(unit(), unit());
}
fn main() {}
'''
EDITED = SOURCE.replace("assert_eq!(unit(), unit()); // hit", "assert_eq!(1, 1);", 1)


def reference(folder, text, count):
    expected = driver(folder, text, {LINT})
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked unit assertions", count, marked.total())
    require("pinned assertion anchors", marked,
            Counter(site.line for site in locations(expected).elements()))
    return expected


def verify(root, text, expected, clippy):
    return text, check(root, text, {LINT}, expected, clippy=clippy)


def compare_controls():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, reference(folder, SOURCE, 6), clippy)
            second = verify(root, EDITED, reference(folder, EDITED, 5), clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PATH = "ui/unit_cmp.rs"
CHANGES = {28, 37, 47, 56, 69, 76}


def pinned(report, level):
    stderr = (CACHE / PATH).with_suffix(".stderr").read_text()
    anchors = Counter((int(line), int(column)) for line, column in
                      re.findall(r"--> tests/ui/unit_cmp.rs:(\d+):(\d+)", stderr))
    if not CHANGES.issubset({line for line, _ in anchors}):
        raise ValueError(("missing pinned assertion anchors", CHANGES - {line for line, _ in anchors}))
    rows = [row for row in report["diagnostics"] if row["path"] == PATH and row["code"] == LINT]
    require("pinned unit assertion sites",
            Counter((line, column, level) for (line, column), count in anchors.items()
                    for _ in range(count)),
            Counter((row["line"], row["column"], row["severity"]) for row in rows))


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, [PATH])
        for flags in ([], ["--compat=clippy"], ["--compat=clippy", "-Dwarnings"]):
            process = subprocess.run(
                [BINARY, root, *flags, "--message-format=json"], capture_output=True,
                timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true",
                                      CARGO_TARGET_DIR=str(root / "metadata")))
            report = json.loads(process.stdout)
            require_worker(report)
            parse_whippy(process.returncode, process.stdout, profile="--compat=clippy" in flags)
            pinned(report, "error" if "-Dwarnings" in flags else "warning")


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        profiles()
    else:
        compare_controls()
