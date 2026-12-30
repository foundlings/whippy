"""Compare eager conversions and both parts of their lazy rewrites."""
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

LINT = "clippy::eager_transmute"
PATH = "ui/eager_transmute.rs"
SOURCE = """#![deny(clippy::eager_transmute)]
#![allow(dead_code, unused)]
use std::mem::transmute;
use std::num::NonZeroU8;
#[repr(u8)]
enum State { Off, On }
struct Packet { bits: [u8; 2] }
mod local { pub fn transmute(x: u8) -> u8 { x } }
fn cases(x: u8, xx: u8, p: Packet) {
    let _: Option<State> = (x < 2).then_some(unsafe { transmute(x) }); // hit
    let _: Option<State> = (0..2).contains(&x).then_some(unsafe { transmute(x) }); // hit
    let _: Option<State> = (p.bits[0] < 2 && xx > 0).then_some(unsafe { transmute(p.bits[0]) }); // hit
    let _: Option<NonZeroU8> = (x != 0).then_some(unsafe { transmute(x) }); // hit
    unsafe { (x < 2).then_some(transmute::<u8, State>(x)); } // hit
    let _: Option<State> = (p.bits[0] < 2).then_some(unsafe { transmute(p.bits[1]) });
    let _: Option<NonZeroU8> = (xx != 0).then_some(unsafe { transmute(x) });
    let _: Option<State> = (0..2).contains(&xx).then_some(unsafe { transmute(x) });
    let _: Option<State> = (x < 2).then(|| unsafe { transmute(x) });
    let _: Option<i8> = (x < 2).then_some(unsafe { transmute(x) });
    (x < 2).then_some(local::transmute(x));
}
fn main() {}
"""


def groups(report, path):
    return Counter((Finding(LINT, path, row["line"], row["column"], row["severity"]), group)
                   for row in report["diagnostics"] if row["code"] == LINT and row["path"] == path
                   for group in scan_groups(row, lambda name: name))


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver suggestions", locations(expected), Counter(s for s, g in fixes.elements()
            if len(g) == 2 and all(e[-1] == "MaybeIncorrect" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("lazy edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    stderr = (CACHE / PATH).with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (this transmute .*?)\n +--> tests/ui/eager_transmute.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 17:
        raise ValueError(expected)
    require("pinned eager sites", expected, actual)
    source = (CACHE / PATH).read_text().splitlines()
    replacements = {}
    for site, group in groups(report, PATH).elements():
        line = source[site.line - 1]
        if len(group) != 2 or site.line in replacements:
            raise ValueError(group)
        for path, (start, col), (end, stop), replacement, app in sorted(group, reverse=True):
            if path != PATH or start != end or start != site.line or app != "MaybeIncorrect":
                raise ValueError(group)
            line = line[:col - 1] + replacement + line[stop - 1:]
        replacements[site.line] = line
    expected_lines = re.findall(r"^LL \+ (.*)$", stderr, re.M)
    if expected_lines != [replacements[i] for i in sorted(replacements)]:
        raise ValueError((expected_lines, replacements))


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, [PATH])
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
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("(x < 2).then_some(unsafe { transmute(x) }); // hit",
                                 "(xx < 2).then_some(unsafe { transmute(x) });")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
