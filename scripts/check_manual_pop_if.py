"""Check manual_pop_if against pinned fixtures and independent Rust controls."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, edits, locations, package, require

NAME = "clippy::manual_pop_if"
FIXTURES = (
    Path("corpus/clippy/ui/manual_pop_if.rs"),
    Path("corpus/clippy/ui/manual_pop_if_unfixable.rs"),
)
HEAP_QUIET = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_pop_if)]
fn quiet(mut heap: std::collections::BinaryHeap<i32>) {
    if heap.peek().is_some_and(|value| *value > 0) { heap.pop().unwrap(); }
}
fn main() {}
'''
CONFIGURED_MSRV = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_pop_if)]
fn quiet(mut deque: std::collections::VecDeque<i32>) {
    if deque.back().is_some_and(|value| *value > 0) { deque.pop_back().unwrap(); }
}
fn main() {}
'''
MSRV_OVERRIDE = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_pop_if)]
#[clippy::msrv = "1.93"]
fn allowed(mut deque: std::collections::VecDeque<i32>) {
    if deque.back().is_some_and(|value| *value > 0) { deque.pop_back().unwrap(); }
}
fn main() {}
'''
AUTHORED = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_pop_if)]
fn authored(mut values: Vec<i32>, mut deque: std::collections::VecDeque<i32>) {
    if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap(); }
    if let Some(value) = values.last() { if *value > 0 { values.pop().expect("value"); } }
    if let Some(value) = values.last() && *value > 0 { unsafe { values.pop().unwrap_unchecked() }; }
    if deque.back().map(|value| *value > 0).unwrap_or(false) { deque.pop_back().unwrap(); }
}
fn quiet(mut values: Vec<i32>, mut other: Vec<i32>) {
    if values.last().is_some_and(|value| *value > 0) { other.pop().unwrap(); }
    if values.last().map(|value| *value > 0).unwrap_or(true) { values.pop().unwrap(); }
    if values.last().map(|value| *value + 1).unwrap_or(0) > 0 { values.pop().unwrap(); }
    let _ = if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap() } else { 0 };
}
#[clippy::msrv = "1.85"]
fn old(mut values: Vec<i32>) {
    if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap(); }
}
fn main() {}
'''


def pinned_driver(folder, source, *, double_companion_lines=()):
    path = folder / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, path], capture_output=True, timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)), cwd=folder)
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        code = message["code"]
        if code and code["code"] == NAME:
            primary = [span for span in message["spans"] if span["is_primary"]]
            first, *companions = primary
            expected = 2 if first["line_start"] in double_companion_lines else 1
            require("primary companion count at line " + str(first["line_start"]),
                    expected, len(companions))
            if any(Path(span["file_name"]) != path for span in primary):
                raise ValueError(("primary span escaped source", primary))
            site = Finding(NAME, "main.rs", first["line_start"],
                           first["column_start"], message["level"])
            key = (site, message["message"])
            findings[key] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("driver status", process.returncode))
    return findings


def changed_once(source):
    original = "vec.last().is_some_and(|x| *x > 2)"
    replacement = "vec.is_empty()"
    changed = source.replace(original, replacement, 1)
    if changed == source:
        original = "values.last().is_some_and(|value| *value > 0)"
        replacement = "values.is_empty()"
        changed = source.replace(original, replacement, 1)
    if changed == source:
        raise ValueError("expected original positive control to edit")
    return changed


def compare(root, folder, source, expected, label, double_companion_lines=()):
    for clippy in (False, True):
        report = check(root, source, [NAME], expected, messages=True, clippy=clippy)
        edited_source = changed_once(source)
        edited_expected = pinned_driver(
            folder, edited_source, double_companion_lines=double_companion_lines)
        require(f"edited site count in {label}", locations(expected).total() - 1,
                locations(edited_expected).total())
        edited_report = check(root, edited_source, [NAME], edited_expected,
                              messages=True, clippy=clippy)
        edits(root, (source, report), (edited_source, edited_report), clippy=clippy)


os.environ.setdefault("RUSTC_BOOTSTRAP", "1")
with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    for fixture in FIXTURES:
        source = fixture.read_text()
        doubles = ({78, 85, 92, 99, 106, 113} if fixture.name == "manual_pop_if.rs"
                   else {41, 49, 56, 64})
        original = pinned_driver(base, source, double_companion_lines=doubles)
        expected_count = 28 if fixture.name == "manual_pop_if.rs" else 17
        require(f"pinned sites in {fixture.name}", expected_count, locations(original).total())
        compare(root, base, source, original, fixture.name, doubles)
        print(f"{fixture.name}: exact starts, companion spans, both profiles and served reversal")

    authored_expected = pinned_driver(base, AUTHORED, double_companion_lines={5})
    require("independent authored positives", 4, locations(authored_expected).total())
    compare(root, base, AUTHORED, authored_expected, "authored controls", {5})
    print("authored forms and quiet controls matched in both profiles")

    heap_expected = pinned_driver(base, HEAP_QUIET)
    require("heap feature disabled remains quiet", 0, locations(heap_expected).total())
    for clippy in (False, True):
        check(root, HEAP_QUIET, [NAME], heap_expected, messages=True, clippy=clippy)
    print("BinaryHeap remains quiet without the feature opt-in")

    configured = 'msrv = "1.92"\n'
    (base / "clippy.toml").write_text(configured)
    (root / "clippy.toml").write_text(configured)
    configured_expected = pinned_driver(base, CONFIGURED_MSRV)
    require("configured 1.92 suppresses VecDeque pop-if", 0,
            locations(configured_expected).total())
    for clippy in (False, True):
        check(root, CONFIGURED_MSRV, [NAME], configured_expected,
              messages=True, clippy=clippy)

    override_expected = pinned_driver(base, MSRV_OVERRIDE)
    require("local 1.93 overrides configured 1.92", 1,
            locations(override_expected).total())
    for clippy in (False, True):
        check(root, MSRV_OVERRIDE, [NAME], override_expected,
              messages=True, clippy=clippy)
    print("configured and local MSRV precedence matched in both profiles")
