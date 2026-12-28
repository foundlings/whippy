"""Check written while conditions and empty statements against both drivers."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from rule_controls import driver, locations
from nagz_differential import Finding, parse_whippy, require

SOURCE = Path("corpus/statements/main.rs")
BINARY = Path("target/release/whippy").resolve()
EXPECTED = Counter()
for lint, sites in (
    ("while_true", [(5, 5), (6, 5), (7, 5), (7, 33), (31, 16), (34, 15)]),
    ("redundant_semicolons", [(12, 16), (13, 18), (14, 7), (17, 20), (31, 39)]),
):
    for line, column in sites:
        level = "error" if (line, column) in {(34, 15), (31, 39)} else "warning"
        EXPECTED[Finding(lint, SOURCE.name, line, column, level)] += 1


def check_drivers():
    for compiler in (True, False):
        actual = Counter(Finding(s.lint, s.path, s.line, s.column, level)
                         for s, level in reference_levels(SOURCE, compiler_only=compiler))
        require("rustc" if compiler else "clippy-driver", EXPECTED, actual)


def scan(root, text, expected):
    (root / SOURCE.name).write_text(text)
    run = subprocess.run([BINARY, root, "--message-format=json"], timeout=180, capture_output=True,
                         env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    require("statements", expected, parse_whippy(run.returncode, run.stdout))
    report = json.loads(run.stdout)
    if any(g["kind"] == "unchecked_expectation" for g in report["configuration_gaps"]):
        raise ValueError("failed to check fulfilled expectations")
    return report


def verify(directory):
    root = directory / "sample"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="statements"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="statements"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="statements"\nversion="0.1.0"\n')
    original = SOURCE.read_text()
    cold = scan(root, original, EXPECTED)
    edited = original.replace("while true", "while 1==2", 1).replace("42;;;", "42;  ")
    if edited == original or len(edited) != len(original):
        raise ValueError("expected an equal length edit")
    remaining = Counter({k: n for k, n in EXPECTED.items() if k.line not in (5, 12)})
    changed = scan(root, edited, remaining)
    repaired = "fn main() { loop { break; } let _ = 2; if false {}; }\n"
    quiet = "fn main() { let _ = 2; if false {}; }\n"
    names = ["clippy::never_loop", "while_true", "redundant_semicolons"]
    once = Counter([Finding("clippy::never_loop", SOURCE.name, 1, 13, "error")])
    require("single iteration", once, locations(driver(directory, repaired, names)))
    require("quiet repair", Counter(), locations(driver(directory, quiet, names)))
    one_pass = scan(root, repaired, once)
    fixed = scan(root, quiet, Counter())
    compare_served(BINARY, root, directory / "cache", root / SOURCE.name,
                   [(original, cold), (edited, changed), (repaired, one_pass),
                    (quiet, fixed), (original, cold)])
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")
    print("statements matched 11 built-in sites, one loop error and five clean reports")


check_drivers()
with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
