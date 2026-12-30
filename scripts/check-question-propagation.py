"""Compare question-mark propagation sites and replacement groups."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import runpy
from unittest.mock import patch

from clippy_tree import CACHE
from nagz_differential import Finding, parse_whippy
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, edits, locations, package, require

LINT = "clippy::question_mark"
PATH = "ui/question_mark.rs"
PATHS = (PATH, "ui/manual_let_else_question_mark.rs")
SOURCE = """#![feature(try_blocks)]
#![warn(clippy::question_mark)]
#![allow(unused)]
fn input(mut value: Option<u8>, other: Option<u8>) -> Option<u8> {
    macro_rules! fetch { () => { value } }
    let _ = match fetch!() { Some(n) => n, None => return None }; // hit
    let _ = if value.is_none() { return None } else { value }; // hit
    let _ = if value.is_none() { return None } else { other };
    let _ = match value { Some(n) => { drop(n); n }, None => return None }; // hit
    let _ = match &value { Some(n) => *n + 1, None => return None }; // hit
    let _ = if let Some(ref mut n) = value { *n += 1; *n } else { return None }; // hit
    let _ = match value { Some(n) => n, None => return other };
    let _ = match value { Some(n) => n, None => return Some(1) };
    value
}
fn result(x: Result<u8, u8>, other: Result<u8, u8>) -> Result<u8, u8> {
    let _ = if let Ok(n) = x { n } else { return x }; // hit
    if x.is_err() { return x; } // hit
    if x.is_err() { return other; }
    Ok(1)
}
fn convert(x: Result<u8, &'static str>) -> Result<u8, String> {
    let _ = match x { Ok(v) => v, Err(e) => return Err(e.into()) }; // hit
    let _ = match x { Ok(v) => v, Err(e) => return Err(Into::into(e)) }; // hit
    let _ = match x { Ok(v) => v, Err(e) => return Err(<&str as Into<String>>::into(e)) }; // hit
    let _ = match x { Ok(v) => v, Err(e) => return Err(e.to_owned()) };
    Ok(1)
}
fn nested(x: Option<u8>) -> Option<u8> {
    try {
        if x.is_none() { return None; }
        fn inner(y: Option<u8>) -> Option<u8> {
            if y.is_none() { return None; } // hit
            y
        }
        3
    }
}
fn main() {}
"""


def groups(report, path):
    return Counter((Finding(LINT, path, row["line"], row["column"], row["severity"]), group)
                   for row in report["diagnostics"] if row["code"] == LINT and row["path"] == path
                   for group in scan_groups(row, lambda name: name))


def verify(folder, root, source):
    fixes = Counter()
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver suggestions", Counter(s for (s, m) in expected.elements()), Counter(s for s, g in fixes.elements()
            if len(g) == 1 and all(e[-1] == "MachineApplicable" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("propagation edits", fixes, groups(report, "main.rs"))
    return source, report


# Inclusive original and fixed line ranges in the pinned UI revision.
CHANGES = {
    69: (74, 60, 60), 176: (180, 123, 123), 187: (194, 130, 134),
    204: (204, 144, 144), 207: (210, 147, 147), 401: (406, 324, 324),
    573: (577, 470, 470), 579: (583, 472, 472), 585: (589, 474, 474),
    681: (688, 543, 547), 690: (697, 549, 553), 699: (705, 555, 560),
    707: (711, 562, 565), 718: (722, 572, 575),
}


def pinned(report, level):
    for path, count in zip(PATHS, (47, 4), strict=True):
        fixture = CACHE / path
        expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
            r"^error: (this .+?\`\?\`.*)\n +--> tests/ui/[^:]+:(\d+):(\d+)",
            fixture.with_suffix(".stderr").read_text(), re.M))
        actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                         for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path)
        if expected.total() != count:
            raise ValueError(expected)
        require(path, expected, actual)
    runpy.run_path("scripts/check-borrowed-question.py")["pinned"](report, level)
    fixture = CACHE / PATH
    original = fixture.read_text().splitlines()
    fixed = fixture.with_suffix(".fixed").read_text().splitlines()
    edits_by_line = groups(report, PATH)
    for start, (end, first, last) in CHANGES.items():
        (site, group), = ((s, g) for s, g in edits_by_line.elements() if s.line == start)
        (path, begin, finish, text, app), = group
        suffix = ";" if original[end-1].endswith(";") else ""
        if (path != PATH or begin != (start, site.column) or app != "MachineApplicable"
                or finish != (end, len(original[end-1]) + 1 - len(suffix))):
            raise ValueError((site, group))
        applied = original[start-1][:site.column-1] + text + suffix
        if applied.splitlines() != fixed[first-1:last]:
            raise ValueError((site, applied, fixed[first-1:last]))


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
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("if x.is_err() { return x; } // hit", "if x.is_err() { return other; }")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
