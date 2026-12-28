"""Count actual type-path queries with direct, renamed and unrelated keys."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, driver, locations, package

NAME = "clippy::mutable_key_type"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::mutable_key_type)]
use std::collections::{HashMap, HashMap as Index};
use std::cell::{Cell, Cell as Slot};
fn direct(_: HashMap<Cell<u8>, u8>) {}
fn renamed(_: Index<Slot<u16>, u8>) {}
fn plain(_: Option<u8>, _: HashMap<u8, Cell<u8>>, _: Result<bool, u32>) {}
fn main() {}
"""
EXPECTED = Counter([
    Finding(NAME, "main.rs", 5, 14, "warning"),
    Finding(NAME, "main.rs", 6, 15, "warning"),
])
PATHS = Counter(["HashMap<Cell<u8>, u8>", "Cell<u8>", "Index<Slot<u16>, u8>", "Slot<u16>"])

with TemporaryDirectory(prefix="whippy-map-keys-") as directory:
    reference = Path(directory)
    root = package(reference)
    require("key controls", EXPECTED, locations(driver(reference, SOURCE, {NAME})))
    (root / "main.rs").write_text(SOURCE)
    for compat in (False, True):
        result = subprocess.run(
            [BINARY, root, "--message-format=json", "--evidence",
             *(["--compat=clippy"] if compat else [])],
            env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
            capture_output=True, timeout=180)
        findings = parse_whippy(result.returncode, result.stdout, profile=compat)
        require("resolved key sites", EXPECTED,
                Counter({site: n for site, n in findings.items() if site.lint == NAME}))
        evidence = json.loads(result.stdout)["evidence"]
        paths = Counter()
        for fact in evidence["main.rs"]:
            if fact["ask"]["want"] == "builtin_type_path":
                span = fact["ask"]["span"]
                paths[SOURCE[span["start"]:span["end"]]] += 1
        require("exact mutable key path demands", PATHS, paths)
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    print("Four path queries for two verified map keys and none for unrelated types.")
