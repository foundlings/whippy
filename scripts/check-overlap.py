"""Exercise integer interval ordering, multiplicity, levels and cached bounds."""
from collections import Counter
from itertools import product
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from nagz_differential import Finding, parse_whippy, require

BINARY = Path("target/release/whippy").resolve()
LINT = "clippy::match_overlapping_arm"
SOURCE = Path("corpus/overlap/main.rs")
EXPECTED = Counter(Finding(LINT, "main.rs", line, column, "warning" if line != 16 else "error")
                   for line, column in ((7, 9), (16, 9), (26, 9), (32, 40)))


def generated():
    patterns = ["-3", "0", "1", "-3..0", "-3..=0", "0..=0", "0..2", "0..=2",
                "1..=2", "1..4", "1..=5", "3..=5", "..0", "..=1", "1..", "2.."]
    cases = list(product(patterns, repeat=2))
    cases.extend(product(["0", "0..4", "0..=2", "-1..=2"], repeat=3))
    cases.extend([("1 if guard", "1"), ("1", "1 if guard"), ("2..=4 if guard", "2..=5"),
                  ("1 | 2", "2"), ("4..=7", "5..=9", "0..=2", "1..=3")])
    rows = ["#![allow(dead_code, unused_variables, unreachable_patterns, overlapping_range_endpoints)]"]
    for index, arms in enumerate(cases):
        body = ", ".join(f"{pat} => {i}" for i, pat in enumerate(arms))
        rows.append(f"fn case{index}(x:i32,guard:bool) -> i32 {{ match x {{ {body}, _ => -1 }} }}")
    rows.append("fn main() {}")
    return len(cases), "\n".join(rows) + "\n"


NAMED = """#![allow(unreachable_patterns, dead_code, unused_variables, overlapping_range_endpoints)]
const N:i64=2;
const LO:i64= -3;
const HI:i64= 5;
fn singleton(x:i64){match x {N=>(),2=>(),_=>()}}
fn catch_all(x:i64){match x {1=>(),1=>(),other=>()}}
fn interval(x:i64){match x {LO..=2=>(),1..=HI=>(),_=>()}}
fn signed(x:i64){match x {-8..=0=>(),LO..=1=>(),_=>()}}
fn catch_all_interval(x:i64){match x {0..=4=>(),2..=HI=>(),other=>()}}
fn shared_endpoint(x:i64){match x {0..=N=>(),2..=HI=>(),_=>()}}
fn main(){}
"""


def oracle(directory, text):
    # Compile only the original, generated control outside the inspected workspace.
    source = directory / "main.rs"
    source.write_text(text)
    result = subprocess.run(["clippy-driver", "--edition=2024", "--emit=metadata",
                             "--error-format=json", "--out-dir", directory, source],
                            capture_output=True, text=True, timeout=180,
                            env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
    found = Counter()
    for item in map(json.loads, result.stderr.splitlines()):
        if item.get("code") and item["code"]["code"] == LINT:
            primary, = [span for span in item["spans"] if span["is_primary"]]
            if Path(primary["file_name"]) != source:
                raise ValueError(primary)
            found[Finding(LINT, "main.rs", primary["line_start"], primary["column_start"],
                          item["level"])] += 1
        elif item["level"] == "error" and not item["message"].startswith("aborting due to "):
            raise ValueError(item)
    if result.returncode != int(any(site.level == "error" for site in found)):
        raise ValueError(("driver status", result.returncode))
    return found


def scan(root, expected):
    run = subprocess.run([BINARY, root, "--message-format=json"], timeout=180, capture_output=True,
                         env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    sites = parse_whippy(run.returncode, run.stdout)
    require("overlap", expected, Counter({k: n for k, n in sites.items() if k.lint == LINT}))
    return json.loads(run.stdout)


def verify(directory):
    root = directory / "project"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="intervals"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="intervals"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="intervals"\nversion="0.1.0"\n')
    source = root / "main.rs"
    original = SOURCE.read_text()
    require("original", EXPECTED, Counter(Finding(s.lint, s.path, s.line, s.column, level)
                                          for s, level in reference_levels(SOURCE)))
    edited = original.replace("LIMIT: i32 = 3", "LIMIT: i32 = 6")
    changed = EXPECTED.copy()
    del changed[Finding(LINT, "main.rs", 7, 9, "warning")]
    require("changed", changed, oracle(directory, edited))
    n, matrix = generated()
    reference = oracle(directory, matrix)
    if n != 325 or reference.total() != 148:
        raise ValueError(("missing generated controls", n, reference.total()))
    print(n, "interval combinations,", reference.total(), "driver findings", flush=True)
    source.write_text(original)
    cold = scan(root, EXPECTED)
    if any(g["kind"] == "unchecked_expectation" for g in cold["configuration_gaps"]):
        raise ValueError("unfulfilled overlap expectation")
    source.write_text(edited)
    fresh = scan(root, changed)
    compare_served(BINARY, root, directory / "cache", source,
                   [(original, cold), (edited, fresh), (original, cold)])
    source.write_text(matrix)
    scan(root, reference)
    named = oracle(directory, NAMED)
    if named.total() != 6 or {s.line for s in named} != set(range(5, 11)):
        raise ValueError(("lost named-bound controls", named))
    source.write_text(NAMED)
    scan(root, named)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")
    print("all sites, levels, checked expectations and served edits matched")


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
