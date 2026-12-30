"""Compare grouped borrow edits and competing receiver methods."""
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

LINT = "clippy::needless_borrow"
SOURCE = """#![warn(clippy::needless_borrow)]
enum Either<'a> { Left(&'a u8), Right(&'a u8) }
fn take(_: &u8) {}
fn double(_: &&u8) {}
fn param(&ref n: &&u8) { take(*n); } // hit
fn keep(&ref n: &&u8) { double(n); }
fn cases(input: Option<&u8>, pair: Either<'_>, value: &u8) {
    match input { Some(ref n) => take(n), None => () } // hit
    match input { Some(ref n) => double(n), None => () }
    match input { Some(ref n) => take(*n), None => () } // hit
    match input { Some(ref n) => { take(*n); double(n); }, None => () }
    let (ref item,) = (value,); // hit
    take(*item);
    let item = &value;
    double(item);
    let (ref kept,) = (value,);
    double(kept);
    match pair { Either::Left(ref n) | Either::Right(ref n) => take(*n) } // hit
    match pair { Either::Left(ref n) | Either::Right(ref n) => double(n) }
    let _ = |&ref n: &&u8| take(n); // hit
    let _ = |&ref n: &&u8| double(n);
}
trait Read { fn read(&self) {} }
trait Move { fn read(self, byte: u8); }
struct Simple;
struct Named;
struct Other;
impl Read for Simple {}
impl Read for Named {}
impl Read for Other {}
impl Named { fn read(self, _: u8) {} }
impl Move for Other { fn read(self, _: u8) {} }
fn main() {
    (&Simple).read(); // hit
    (&Named).read();
    (&Other).read();
}
"""
EDITED = SOURCE.replace("take(n), None => () } // hit", "double(n), None => () }")


def reference(folder, text, count):
    fixes = Counter()
    companions = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes,
                      paired_primary=(LINT, companions), companion_count={0, 1})
    require("or-pattern companion", Counter((i, line.rindex("ref n") + 1)
            for i, line in enumerate(text.splitlines(), 1)
            if "Either::Right" in line and line.endswith("// hit")), companions)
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
    require("borrow ranges, replacements and applicability", fixes, actual)
    return text, report


def generated_deref(root):
    # The star is part of the template. There is no written use to rewrite.
    text = """macro_rules! read { ($e:expr) => { take(*$e) }; }
fn take(_: &u8) {}
fn main() {
    let n = &1u8;
    let (ref x,) = (n,);
    read!(x);
}
"""
    baseline = check(root, text.replace("let (ref x,) = (n,);", "let x = &n;"), {LINT}, Counter())
    report = check(root, text, {LINT}, Counter())
    if baseline["configuration_gaps"] != report["configuration_gaps"]:
        raise ValueError(("generated dereference", baseline["configuration_gaps"], report["configuration_gaps"]))


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 7)
        changed = reference(folder, EDITED, 6)
        root = package(folder)
        generated_deref(root)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


PAT = "ui/needless_borrow_pat.rs"
METHOD = "ui/needless_borrow_false_positive_16200.rs"
PATHS = (PAT, METHOD, "ui/needless_borrow.rs")
CHANGES = {PAT: {57, 64, 71, 83, 89, 96, 108, 119, 126, 136, 145, 155}, METHOD: {36}}


def pinned(report, level):
    for path, count in zip(PATHS, (12, 4, 28), strict=True):
        fixture = CACHE / path
        anchors = re.findall(r"^error: (this .*)\n +--> tests/ui/[^:]+:(\d+):(\d+)",
                             fixture.with_suffix(".stderr").read_text(), re.M)
        expected = Counter((int(line), int(col), level) for _, line, col in anchors)
        require("pinned count", count, expected.total())
        rows = [d for d in report["diagnostics"] if d["path"] == path and d["code"] == LINT]
        require(path, expected, Counter((d["line"], d["column"], d["severity"]) for d in rows))
        if path not in CHANGES:
            continue
        original = fixture.read_text().splitlines()
        fixed = fixture.with_suffix(".fixed").read_text().splitlines()
        for line in CHANGES[path]:
            row, = (d for d in rows if d["line"] == line)
            message, = (m for m, n, _ in anchors if int(n) == line)
            require("message", message, row["message"])
            group, = scan_groups(row, lambda name: name)
            affected = {line, *{71: [75], 96: [99], 136: [140], 155: [158]}.get(line, [])}
            applied = original.copy()
            for file, begin, end, replacement, applicability in sorted(group, reverse=True):
                require("edit", (path, begin[0], "MachineApplicable"), (file, end[0], applicability))
                index = begin[0] - 1
                text = applied[index]
                applied[index] = text[:begin[1]-1] + replacement + text[end[1]-1:]
            require(f"fixed source {line}", [fixed[i] if i+1 in affected else text
                    for i, text in enumerate(original)], applied)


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
