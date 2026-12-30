"""Compare equal assertion operands and reject side-effecting lookalikes."""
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
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::eq_op"
MACROS = ("assert_eq", "assert_ne", "debug_assert_eq", "debug_assert_ne")
SOURCE = """#![warn(clippy::eq_op)]
macro_rules! unused { () => { assert_eq!(3, 3); }; }
macro_rules! verify_local {
    () => {
        let inner = 23u32;
""" + "".join(f"        {name}!(inner, inner); // hit\n" for name in MACROS) + """
    };
}
fn main() {
    verify_local!();
    let left = 4u32;
    let right = 7u32;
""" + "".join(f"""    {name}!(left, left); // hit
    {name}!(left + 2, left + 2); // hit
    {name}!(left, right);
    {name}!(left + 2, right + 2);
""" for name in MACROS) + """
    let mut iter = 1..5;
    assert_ne!(iter.next(), iter.next());
    macro_rules! assert_eq { ($a:expr, $b:expr) => { () }; }
    assert_eq!(left, left);
}
"""
EDITED = SOURCE.replace("assert_eq!(left, left); // hit", "assert_eq!(left, right);", 1)


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", Counter(), fixes)
    return expected


def no_edits(rows):
    for row in rows:
        if row["code"] == LINT and list(scan_groups(row, lambda name: name)):
            raise ValueError(row)


def verify(root, text, expected, clippy):
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    no_edits(report["diagnostics"])
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 12)
        changed = reference(folder, EDITED, 11)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PATH = "ui/eq_op_macros.rs"
PATHS = (PATH,)
CHANGES = {PATH: {8, 10, 12, 14, 27, 30, 39, 42, 51, 54, 63, 66}}


def pinned(report, level):
    anchors = re.findall(r"^error: (identical args .*)\n +--> tests/ui/eq_op_macros.rs:(\d+):(\d+)",
                         (CACHE / PATH).with_suffix(".stderr").read_text(), re.M)
    expected = Counter((int(line), int(col), level, msg) for msg, line, col in anchors)
    require("pinned lines", Counter(CHANGES[PATH]), Counter(int(line) for _, line, _ in anchors))
    rows = [d for d in report["diagnostics"] if d["path"] == PATH and d["code"] == LINT]
    require(PATH, expected, Counter((d["line"], d["column"], d["severity"], d["message"]) for d in rows))
    no_edits(rows)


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
