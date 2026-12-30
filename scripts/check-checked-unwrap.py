"""Compare projected, formatted and template unwraps against the pinned driver."""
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
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::unnecessary_unwrap"
SOURCE = """#![warn(clippy::unnecessary_unwrap)]
#![allow(dead_code, unused_must_use)]
macro_rules! guarded {
    ($v:expr) => {
        if $v.is_some() { $v.unwrap(); } // hit
    }
}
macro_rules! unrelated {
    ($x:expr, $y:expr) => { if $x.is_some() { $y.unwrap(); } }
}
struct Pair { value: Option<u8>, flag: bool }
struct Custom;
impl Custom {
    fn is_some(&self) -> bool { true }
    fn unwrap(&self) -> u8 { 3 }
}
fn see<T>(_: &T) {}
fn exercise(a: Option<u8>, b: Option<u8>, r: Result<u8, ()>,
            mut p: Pair, mut t: (Option<u8>, bool), custom: Custom) {
    guarded!(a);
    unrelated!(a, b);
    if a.is_some() {
        println!("{}", a.unwrap()); // hit
    }
    if a.is_some() { println!("{}", b.unwrap()); }
    if a.is_none() || b.is_none() {} else {
        println!("{}", a.unwrap()); // hit
    }
    if a.is_none() && b.is_none() {} else { println!("{}", a.unwrap()); }
    if r.is_ok() {
        _ = r.as_ref().unwrap(); // hit
    }
    if a.is_some() { _ = b.as_ref().unwrap(); }
    if p.value.is_some() {
        p.flag = true;
        p.value.unwrap(); // hit
    }
    if p.value.is_some() { p.value = b; p.value.unwrap(); }
    if t.0.is_some() {
        t.1 = false;
        t.0.unwrap(); // hit
    }
    if t.0.is_some() { t.0 = b; t.0.unwrap(); }
    if t.0.is_some() {
        see(&t);
        t.0.as_ref().unwrap(); // hit
    }
    if a.is_some() { let a = b; println!("{}", a.unwrap()); }
    if custom.is_some() { println!("{}", custom.unwrap()); }
}
fn main() {}
"""
EDITED = SOURCE.replace("p.flag = true;", "p.value = b;").replace(
    "p.value.unwrap(); // hit", "p.value.unwrap();")


def oracle(folder, source, count):
    expected = driver(folder, source, [LINT])
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("control count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = oracle(folder, SOURCE, 7)
        edited = oracle(folder, EDITED, 6)
        root = package(folder)
        for clippy in (False, True):
            first = check(root, SOURCE, [LINT], initial, messages=True, clippy=clippy)
            second = check(root, EDITED, [LINT], edited, messages=True, clippy=clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [(SOURCE, first), (EDITED, second), (SOURCE, first)], clippy=clippy)


PATHS = tuple(f"ui/checked_unwrap/{name}.rs" for name in (
    "simple_conditionals", "complex_conditionals", "complex_conditionals_nested", "if_let_chains"))
CHANGES = {PATHS[0]: {13, 234, 259, 269, 305, 330, 367, 415, 425, 465, 471}, PATHS[3]: {9, 20}}


def pinned(report, level):
    for path, count in zip(PATHS, (31, 10, 1, 2), strict=True):
        fixture = CACHE / path
        source = fixture.read_text().splitlines()
        references = {}
        for message, line, col in re.findall(
                r"^error: (called .*?)\n +--> tests/ui/[^:]+:(\d+):(\d+)",
                fixture.with_suffix(".stderr").read_text(), re.M):
            if "unnecessary_unwrap" in source[int(line)]:
                references[int(line), int(col), level] = message
        require(path + " reference sites", count, len(references))
        rows = [d for d in report["diagnostics"] if d["code"] == LINT and d["path"] == path]
        key = lambda d: (d["line"], d["column"], d["severity"])
        require(path, Counter(references.keys()), Counter(map(key, rows)))
        for row in rows:
            if row["line"] in CHANGES.get(path, set()):
                require("checked message", references[key(row)], row["message"])
                if row.get("suggestions"):
                    raise ValueError(row)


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
