"""Compare manual rotation rewrites and edit applicability with Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from clippy_tree import CACHE
from nagz_differential import Finding, parse_whippy
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, edits, locations, package, require

LINT = "clippy::manual_rotate"
SOURCE = """#![allow(unused)]
macro_rules! field { ($obj:expr) => { $obj.bits }; }
struct Flags { bits: u32 }
fn run(a: u8, b: u32, c: i16, d: u32, s: u32, t: u32, flags: Flags) {
    const N: u32 = 4;
    let _ = (a >> 2) | (a << 6); // hit
    let _ = (b << s) | (b >> (31 ^ s)); // hit
    let _ = (c >> N) + (c << (16 - N)); // hit
    let _ = (b as u64 >> 5) | ((b as u64) << 59); // hit
    let _ = ((b | 1) << 24) | ((b | 1) >> 8); // hit
    let _ = (b << 16) | (b >> 16); // hit
    let _ = (field!(flags) << 7) | (field!(flags) >> 25); // hit
    let _ = (flags.bits << s) | (flags.bits >> (32 - s)); // hit
    let _ = (b << 5) | (d >> 27);
    let _ = (b << 5) | (b << 27);
    let _ = (b >> 5) | (b << 26);
    let _ = (b << s) | (b >> (32 - t));
    let mut data = vec![2u32, 3];
    let _ = (data.pop().unwrap() << 4) | (data.pop().unwrap() >> 28);
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("rotation edits", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) == 1 and group[0][-1] == "MachineApplicable"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("rotation edits", fixes, actual)
    return source, report


PATH = "ui/manual_rotate.rs"


def pinned(report, level):
    fixture = CACHE / PATH
    text = fixture.with_suffix(".stderr").read_text()
    expected = Counter()
    for msg, line, col, carets, edit in re.findall(
            r"^error: (there is no need .+)\n +--> tests/ui/manual_rotate.rs:(\d+):(\d+)\n"
            r"[^\n]*\n[^\n]*\n +\| +(\^+) help: this expression can be rewritten as: `(.+)`", text, re.M):
        start = int(line), int(col)
        end = int(line), int(col) + len(carets)
        expected[(start, msg, level, ((PATH, start, end, edit, "MachineApplicable"),))] += 1
    if expected.total() != 17:
        raise ValueError(expected)
    source = fixture.read_text().splitlines(keepends=True)
    actual = Counter()
    for row in report["diagnostics"]:
        if row["code"] == LINT and row["path"] == PATH:
            group, = scan_groups(row, lambda name: name)
            ((_, (line, start), (end_line, end), replacement, _),) = group
            if line != end_line:
                raise ValueError(group)
            original = source[line - 1]
            source[line - 1] = original[:start - 1] + replacement + original[end - 1:]
            actual[((row["line"], row["column"]), row["message"], row["severity"], group)] += 1
    require(PATH, expected, actual)
    if "".join(source) != fixture.with_suffix(".fixed").read_text():
        raise ValueError("applied rotations differ from the pinned fixed source")


def pinned_profiles():
    # The selected replay does not include this ordinary UI fixture.
    from replay_binaries import require_worker
    from ui_scan import prepare

    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, [PATH])
        for flags in ([], ["--compat=clippy"], ["--compat=clippy", "-Dwarnings"]):
            process = subprocess.run(
                [BINARY, root, *flags, "--message-format=json"], capture_output=True, timeout=180,
                env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true",
                         CARGO_TARGET_DIR=str(root / "metadata")))
            report = json.loads(process.stdout)
            require_worker(report)
            parse_whippy(process.returncode, process.stdout, profile="--compat=clippy" in flags)
            pinned(report, "error" if "-Dwarnings" in flags else "warning")


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        pinned_profiles()
        sys.exit(0)
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("a: u8", "a: u16").replace("(a << 6); // hit", "(a << 6);")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
