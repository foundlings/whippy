"""Compare delayed iterator clones, predicate rewrites and flatten guards."""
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

LINT = "clippy::iter_overeager_cloned"
SOURCE = """#![warn(clippy::iter_overeager_cloned)]
struct Custom;
impl Custom {
    fn cloned(self) -> Self { self }
    fn last(self) {}
}
fn sample(words: &[String], groups: &[Option<String>], pairs: &[(u8, String)]) {
    let _ = words.iter().cloned().last(); // hit
    let _ = words.iter().chain(words.iter()).cloned().next(); // hit
    let _ = words.iter().cloned().nth(4); // hit
    let _ = groups.iter().cloned().flatten(); // hit
    let _ = words.iter().cloned().filter(|s| s.is_empty()); // hit
    let _ = words.iter().cloned().find(|s| s.is_empty()); // hit
    let short = |s: &String| s.len() < 3;
    let _ = words.iter().cloned().filter(short); // hit
    let _ = pairs.iter().cloned().find(move |&(id, ref s)| id > 1 && s.is_empty()); // hit
    let _ = words.iter().last().cloned();
    Custom.cloned().last();
    let _ = [3u16, 5].iter().cloned().next();
    let _ = words.iter().cloned().rev();
}
fn main() {}
"""
EDITED = SOURCE.replace("cloned().last(); // hit", "last().cloned();", 1)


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
    require("clone ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 8)
        changed = reference(folder, EDITED, 7)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PATH = "ui/iter_overeager_cloned.rs"
PATHS = (PATH,)
CHANGES = {PATH: {9, 12, 24, 27, 33, 36, 41, 43, 50, 52, 60, 72}}


def pinned(report, level):
    fixture = CACHE / PATH
    message = "unnecessarily eager cloning of iterator items"
    anchors = re.findall(r"^error: " + message + r"\n +--> tests/ui/iter_overeager_cloned.rs:(\d+):(\d+)",
                         fixture.with_suffix(".stderr").read_text(), re.M)
    expected = Counter((int(line), int(col), level, message) for line, col in anchors)
    require("pinned count", 14, expected.total())
    rows = [d for d in report["diagnostics"] if d["path"] == PATH and d["code"] == LINT]
    require(PATH, expected, Counter((d["line"], d["column"], d["severity"], d["message"]) for d in rows))
    original = fixture.read_text().splitlines()
    fixed = fixture.with_suffix(".fixed").read_text().splitlines()
    for row in rows:
        line = row["line"]
        if line not in CHANGES[PATH]:
            continue
        group, = scan_groups(row, lambda name: name)
        (file, begin, end, replacement, applicability), = group
        require("edit", (PATH, "MachineApplicable"), (file, applicability))
        first, last = (29, 31) if line == 27 else (line, line)
        require("edit lines", (first, last), (begin[0], end[0]))
        applied = original[first-1][:begin[1]-1] + replacement + original[last-1][end[1]-1:]
        require("fixed expression", "\n".join(fixed[first-1-int(line > 27):last-int(line >= 27)]), applied)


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
