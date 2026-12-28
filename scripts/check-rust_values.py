"""Check forgotten and discarded standard values against both compiler drivers."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from nagz_differential import Finding, parse_whippy, require
from rule_controls import check, edits, package

SOURCE = Path("corpus/rust_values/main.rs")
BINARY = Path("target/release/whippy").resolve()
NAMES = {
    "dropping_copy_types", "dropping_references", "forgetting_copy_types",
    "forgetting_references", "unused_allocation", "unused_must_use",
}


def controls():
    rustc = Counter(Finding(site.lint, site.path, site.line, site.column, level)
                    for site, level in reference_levels(SOURCE, compiler_only=True)
                    if site.lint in NAMES)
    clippy = Counter(Finding(site.lint, site.path, site.line, site.column, level)
                     for site, level in reference_levels(SOURCE)
                     if site.lint in NAMES)
    require("rustc and clippy-driver built-in controls", rustc, clippy)
    if {site.lint for site in rustc} != NAMES:
        raise ValueError({"built-in names": {site.lint for site in rustc}})
    replay = Counter(Finding(site.lint, site.path, site.line, site.column, level)
                     for site, level in reference_levels(SOURCE, deny_warnings=True)
                     if site.lint in NAMES)
    escalated = Counter({Finding(site.lint, site.path, site.line, site.column, "error"): count
                         for site, count in rustc.items()})
    require("warning escalation preserves sites", escalated, replay)
    rustc_replay = Counter(Finding(site.lint, site.path, site.line, site.column, level)
                           for site, level in reference_levels(
                               SOURCE, compiler_only=True, deny_warnings=True
                           ) if site.lint in NAMES)
    require("rustc warning escalation preserves sites", escalated, rustc_replay)
    return rustc


def verify(directory, expected):
    root = package(directory)
    original = SOURCE.read_text()
    expected_messages = Counter({(site, ""): count for site, count in expected.items()})
    report = check(root, original, NAMES, expected_messages)
    changed = original.replace("    marked();", "    let _ = marked();", 1)
    if changed == original:
        raise ValueError("expected a must-use edit")
    marked_line = next(line_number for line_number, line in enumerate(original.splitlines(), 1)
                       if line.strip() == "marked();")
    remaining = Counter({(site, ""): count for site, count in expected.items()
                         if not (site.lint == "unused_must_use" and site.line == marked_line)})
    changed_report = check(root, changed, NAMES, remaining)
    compare_served(BINARY, root, directory / "cache", root / "main.rs",
                   [(original, report), (changed, changed_report), (original, report)])
    quiet = """#![allow(dead_code)]
struct Owned(String);
fn custom_drop(_: u32) {}
fn quiet_drop(value: Owned) { drop(value); }
fn quiet_forget(value: Owned) { std::mem::forget(value); }
fn kept() -> Box<[u8; 2]> { Box::new([1, 2]) }
fn discarded() { let _ = Ok::<(), ()>(()); }
fn main() {}
"""
    quiet_expected = Counter()
    check(root, quiet, NAMES, quiet_expected)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts in the inspected control")
    print("rust value controls matched both drivers; served edit and quiet cases passed")


expected = controls()
with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve(), expected)
