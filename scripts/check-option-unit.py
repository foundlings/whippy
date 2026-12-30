"""Compare discarded Option maps and their statement edits."""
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

LINT = "clippy::option_map_unit_fn"
SOURCE = """#![warn(clippy::option_map_unit_fn)]
struct Fields { value: Option<i32> }
struct Custom;
impl Custom { fn map(self, _: fn(i32)) {} }
fn log(_: i32) {}
fn stop(_: i32) -> ! { loop {} }
fn plus(i: i32) -> i32 { i + 1 }
fn cases(x: Fields, local: Option<i32>) {
    x.value.map(log); // hit
    x.value.map(stop); // hit
    local.map(log); // hit
    Some(3).map(stop); // hit
    x.value.map(|n| stop(n)); // hit
    local.map(|n| { { stop(n); } }); // hit
    local.map(plus);
    let _ = local.map(stop);
    Custom.map(log);
    #[allow(clippy::option_map_unit_fn)]
    local.map(log);
}
fn main() {}
"""
EDITED = SOURCE.replace("local.map(log); // hit", "let _ = local.map(log);")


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
    require("map ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 6)
        changed = reference(folder, EDITED, 5)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PATHS = ("ui/option_map_unit_fn_fixable.rs", "ui/option_map_unit_fn_unfixable.rs")
CHANGES = {PATHS[0]: {36, 39, 42, 69, 72, 75, 78, 97}, PATHS[1]: {40, 42, 44, 49}}


def pinned(report, level):
    for path, count in zip(PATHS, (21, 8), strict=True):
        fixture = CACHE / path
        blocks = fixture.with_suffix(".stderr").read_text().split("error: ")
        anchors = {}
        for block in blocks:
            match = re.match(r"(called .*?)\n +--> tests/ui/[^:]+:(\d+):(\d+)", block)
            if match:
                message, line, col = match.groups()
                replacement, = re.findall(r"LL \+ +(.+)", block)
                anchors[int(line)] = (int(col), message, replacement)
        require("reference count", count, len(anchors))
        rows = [d for d in report["diagnostics"] if d["path"] == path and d["code"] == LINT]
        require(path, Counter((line, col, level) for line, (col, _, _) in anchors.items()),
                Counter((d["line"], d["column"], d["severity"]) for d in rows))
        source = fixture.read_text().splitlines()
        for row in rows:
            line = row["line"]
            if line not in CHANGES[path]:
                continue
            col, message, text = anchors[line]
            require("message", message, row["message"])
            group, = scan_groups(row, lambda name: name)
            (file, begin, end, replacement, applicability), = group
            require("edit", (path, (line, col), text), (file, begin, replacement))
            if path == PATHS[0]:
                applied = source[line-1][:col-1] + replacement + source[end[0]-1][end[1]-1:]
                if applied not in fixture.with_suffix(".fixed").read_text().splitlines():
                    raise ValueError(applied)


def driver_edits(folder):
    expected = Counter()
    for path in PATHS:
        fixes = Counter()
        driver(folder, (CACHE / path).read_text(), {LINT}, suggestions=fixes,
               options=["--crate-type=lib"])
        for site, group in fixes.elements():
            if site.line in CHANGES[path]:
                expected[(path, site.line, tuple(edit[1:] for edit in group))] += 1
    require("new driver edits", 12, expected.total())
    return expected


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        with TemporaryDirectory(dir="scratch") as directory:
            expected = driver_edits(Path(directory).resolve())
        prepare(CACHE, root, list(PATHS))
        for flags in ([], ["--compat=clippy"], ["--compat=clippy", "-Dwarnings"]):
            process = subprocess.run([BINARY, root, *flags, "--message-format=json"],
                capture_output=True, timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="",
                CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "metadata")))
            report = json.loads(process.stdout)
            require_worker(report)
            parse_whippy(process.returncode, process.stdout, profile="--compat=clippy" in flags)
            actual = Counter((d["path"], d["line"], tuple(edit[1:] for edit in group))
                             for d in report["diagnostics"] if d["code"] == LINT
                             and d["line"] in CHANGES.get(d["path"], set())
                             for group in scan_groups(d, lambda name: name))
            require("pinned ranges and applicability", expected, actual)
            pinned(report, "error" if "-Dwarnings" in flags else "warning")


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        profiles()
    else:
        main()
