"""Compare ASCII range rewrites and edit applicability with Clippy."""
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

LINT = "clippy::manual_is_ascii_check"
SOURCE = """#![allow(unused)]
struct Custom;
impl Custom { fn contains(&self, _: &char) -> bool { true } }
fn run(c: char, b: u8, mut chars: Vec<char>) {
    assert!(matches!(c, 'a'..='z')); // hit
    let _ = matches!(b, b'a'..=b'z' | b'A'..=b'Z'); // hit
    let _ = matches!(c, 'A'..='F' | '0'..='9' | 'a'..='f'); // hit
    let _ = ('0'..='9').contains(&&c); // hit
    let _ = (b'A'..=b'Z').contains(&b); // hit
    let _ = chars.iter().take_while(|v| ('0'..='9').contains(v)).count(); // hit
    let _ = chars.iter_mut().take_while(|v| matches!(v, 'a'..='z')).count(); // hit
    let _ = matches!(c, 'a'..='y');
    let _ = matches!(c, 'a'..='z' | 'A'..='Z' | '_');
    let _ = ('0'..'9').contains(&c);
    let _ = ('b'..='m').contains(&c);
    let _ = Custom.contains(&c);
}
#[clippy::msrv = "1.46"]
const OLD: bool = matches!('7', '0'..='9');
#[clippy::msrv = "1.47"]
const NEW: bool = matches!('7', '0'..='9'); // hit
#[clippy::msrv = "1.23"]
fn old(c: char) { let _ = matches!(c, 'a'..='z'); }
mod shadow {
    macro_rules! matches { ($v:expr, $p:pat) => { true }; }
    fn run(c: char) { let _ = matches!(c, 'a'..='z'); }
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("ASCII edits", locations(expected), Counter(site for site, group in fixes.elements()
            if group and all(e[-1] == "MachineApplicable" for e in group)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("ASCII edits", fixes, actual)
    return source, report


PATH = "ui/manual_is_ascii_check.rs"


def pinned(report, level):
    fixture = CACHE / PATH
    text = fixture.with_suffix(".stderr").read_text()
    expected = Counter()
    for msg, line, col, carets in re.findall(
            r"^error: (manual check for common ascii range)\n +--> tests/ui/manual_is_ascii_check.rs:(\d+):(\d+)\n"
            r"[^\n]*\n[^\n]*\n +\| +(\^+)", text, re.M):
        expected[(int(line), int(col), int(col) + len(carets), msg, level)] += 1
    if expected.total() != 31:
        raise ValueError(expected)
    source = fixture.read_text().splitlines(keepends=True)
    actual = Counter()
    for row in report["diagnostics"]:
        if row["code"] == LINT and row["path"] == PATH:
            group, = scan_groups(row, lambda name: name)
            for path, (line, start), (end_line, end), replacement, app in sorted(group, reverse=True):
                if path != PATH or line != end_line or app != "MachineApplicable":
                    raise ValueError(group)
                if (line, start) == (row["line"], row["column"]):
                    actual[(line, start, end, row["message"], row["severity"])] += 1
                original = source[line - 1]
                source[line - 1] = original[:start - 1] + replacement + original[end - 1:]
    require(PATH, expected, actual)
    if "".join(source) != fixture.with_suffix(".fixed").read_text():
        raise ValueError("applied ASCII suggestions differ from pinned fixed source")


def pinned_profiles():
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
        changed = SOURCE.replace("assert!(matches!(c, 'a'..='z')); // hit", "assert!(matches!(c, 'a'..='w'));")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
