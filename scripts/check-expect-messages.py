"""Compare eager expect messages and lazy panic edits."""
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

LINT = "clippy::expect_fun_call"
PATH = "ui/expect_fun_call.rs"
PATHS = (PATH,)
SOURCE = """#![warn(clippy::expect_fun_call)]
#![allow(unused, deprecated)]
struct Custom;
impl Custom { fn expect(self, _: &str) {} }
fn owned() -> String { String::new() }
const fn label() -> &'static str { "empty" }
fn sample(x: Option<u8>, y: Result<u8, ()>, n: usize) {
    x.expect(&format!("missing {n}")); // hit
    y.expect(format!("bad {}", n).as_str()); // hit
    x.expect(owned().as_ref()); // hit
    y.expect(&owned()[..]); // hit
    x.expect({ label() }); // hit
    y.expect(if n > 0 { label() } else { "other" }); // hit
    x.expect(&format!("{n}")[..]); // hit
    x.expect(if n > 0 { label() } else { return });
    x.expect(const { label() });
    const { Some(1).expect(label()); }
    Custom.expect(label());
    macro_rules! format { () => { "shadow" } }
    x.expect(format!());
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
    require("driver suggestions", Counter(s for (s, m) in expected.elements()), Counter(s for s, g in fixes.elements()
            if len(g) == 1 and all(e[-1] == "MachineApplicable" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("expect edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (function call inside of `expect`)\n +--> tests/ui/expect_fun_call.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 18:
        raise ValueError(expected)
    require("pinned expect sites", expected, actual)
    fixes = groups(report, PATH)
    require("one group per primary", Counter((line, col) for line, col, _, _ in expected.elements()),
            Counter((site.line, site.column) for site, _ in fixes.elements()))
    lines = fixture.read_text().splitlines(keepends=True)
    offsets = [0]
    for line in lines:
        offsets.append(offsets[-1] + len(line))
    text = "".join(lines)
    boundary = len(text)
    for path, (line, col), (end_line, end_col), replacement, app in sorted(
            (edit for _, group in fixes.elements() for edit in group), reverse=True):
        start = offsets[line - 1] + col - 1
        end = offsets[end_line - 1] + end_col - 1
        if path != PATH or app != "MachineApplicable" or not 0 <= start <= end <= boundary:
            raise ValueError((path, start, end, app))
        text = text[:start] + replacement + text[end:]
        boundary = start
    if text != fixture.with_suffix(".fixed").read_text():
        raise ValueError("applied expect edits differ from pinned fixed source")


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
        changed = SOURCE.replace('x.expect(&format!("missing {n}")); // hit', 'x.expect("missing");')
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
