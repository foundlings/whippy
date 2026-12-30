"""Compare cast precedence, temporary borrows and written assertion operands."""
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
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::unnecessary_cast"
SOURCE = """#![warn(clippy::unnecessary_cast)]
use std::convert::identity;
struct Offset;
impl std::ops::Add<i32> for Offset {
    type Output = f64;
    fn add(self, value: i32) -> f64 { f64::from(value) }
}
fn sample(count: &usize, data: &[u8]) {
    let _ = true as bool; // hit
    let _ = true as u8;
    let local = 12i32;
    let _ = &(local as i32); // hit
    let _ = &(local as i64);
    let _: i32 = -(12) as i32; // hit
    let _: i64 = -(12) as i64; // hit
    let _ = -(12i32) as i64;
    let _ = (*count as usize).pow(3); // hit
    let _ = (*count as u128).pow(3);
    let width = 8usize;
    assert_eq!(data.len(), width as usize); // hit
    assert_eq!(8u128, width as u128);
    let _ = ((Offset + 3) as f64).abs(); // hit
    let _ = ((Offset + 3) as f32).abs();
    assert!(0 != (!0 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!0_u64 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!0_u32 as u64).overflowing_shr(2).0);
    assert!(0 != (!0 as u64 + 0).overflowing_shr(2).0); // hit
    assert!(0 != (!(0 as u64 + 0)).overflowing_shr(2).0); // hit
    assert!(0 != identity(!0 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!identity(0 as u64)).overflowing_shr(2).0); // hit
    assert!(0 != identity(!0 as u64 + 0).overflowing_shr(2).0); // hit
}
fn main() {}
"""
EDITED = SOURCE.replace("true as bool; // hit", "true as i16;")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", locations(expected), Counter(s for s, _ in fixes.elements()))
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("cast ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 14)
        changed = reference(folder, EDITED, 13)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PATH = "ui/unnecessary_cast.rs"
PATHS = (PATH, "ui/unnecessary_cast_unfixable.rs")
CHANGES = {60, 227, 234, 237, 269, 277, 637, 662, 664, 667, 669, 672, 675, 677}


def pinned(report, level):
    for path, count in zip(PATHS, (72, 2), strict=True):
        fixture = CACHE / path
        expected = Counter((int(line), int(col), level, message) for message, line, col in re.findall(
            r"^error: (casting .*)\n +--> tests/ui/[^:]+:(\d+):(\d+)",
            fixture.with_suffix(".stderr").read_text(), re.M))
        rows = [d for d in report["diagnostics"] if d["code"] == LINT and d["path"] == path]
        require("reference count", count, expected.total())
        require(path, expected, Counter((d["line"], d["column"], d["severity"], d["message"]) for d in rows))
        if path != PATH:
            continue
        original = fixture.read_text().splitlines()
        fixed = fixture.with_suffix(".fixed").read_text().splitlines()
        for line in sorted(CHANGES):
            row, = (d for d in rows if d["line"] == line)
            marker = f"error: {row['message']}\n  --> tests/{path}:{line}:{row['column']}\n"
            if marker not in fixture.with_suffix(".stderr").read_text():
                raise ValueError(marker)
            group, = scan_groups(row, lambda name: name)
            (file, begin, end, replacement, applicability), = group
            require("edit location", (path, (line, row["column"]), line, "MachineApplicable"),
                    (file, begin, end[0], applicability))
            text = original[line-1]
            applied = text[:begin[1]-1] + replacement + text[end[1]-1:]
            require(f"fixed source {line}", fixed[line-1], applied)


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, list(PATHS))
        for flags in ([], ["--compat=clippy"], ["--compat=clippy", "-Dwarnings"]):
            process = subprocess.run([BINARY, root, *flags, "--message-format=json"],
                capture_output=True, timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="",
                CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "metadata")))
            report = json.loads(process.stdout)
            require_worker(report)
            parse_whippy(process.returncode, process.stdout, profile="--compat=clippy" in flags)
            pinned(report, "error" if "-Dwarnings" in flags else "warning")


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        profiles()
    else:
        main()
