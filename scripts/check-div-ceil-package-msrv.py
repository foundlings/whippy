"""Reproduce the manifest and package config MSRV gap on original source."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding
from rule_controls import BINARY, check, package

LINT = "clippy::manual_div_ceil"
SOURCE = """#![warn(clippy::manual_div_ceil)]
fn ceil(value: u32) -> u32 {
    (value + 3) / 4
}
#[clippy::msrv = "1.72"]
fn old_scope(value: u32) -> u32 {
    (value + 3) / 4
}
#[clippy::msrv = "1.73"]
fn new_scope(value: u32) -> u32 {
    (value + 3) / 4
}
fn main() {}
"""


with TemporaryDirectory(dir="scratch", prefix="ceil-msrv.") as temp:
    folder = Path(temp).resolve()
    reference = folder / "reference"
    scan_copy = folder / "whippy"
    reference.mkdir()
    scan_copy.mkdir()
    oracle = package(reference, edition=2021)
    inspected = package(scan_copy, edition=2021)
    for root in (oracle, inspected):
        (root / "main.rs").write_text(SOURCE)
    original = (oracle / "Cargo.toml").read_text()
    configurations = {}
    for rust_version, configured in (("1.72", None), ("1.73", None),
                                     ("1.73", "1.72"), ("1.72", "1.73")):
        manifest = original.replace('edition="2021"',
                                    f'edition="2021"\nrust-version="{rust_version}"')
        config = f'msrv="{configured}"\n' if configured else ""
        for root in (oracle, inspected):
            (root / "Cargo.toml").write_text(manifest)
            (root / "clippy.toml").write_text(config)
        driver = subprocess.run(["cargo", "clippy", "--offline", "--locked", "--message-format=json"],
                                cwd=oracle, capture_output=True, text=True, check=True)
        found = []
        for record in map(json.loads, driver.stdout.splitlines()):
            message = record.get("message", {})
            if (message.get("code") or {}).get("code") != LINT:
                continue
            primary, = (span for span in message["spans"] if span["is_primary"])
            found.append((primary["line_start"], primary["column_start"]))
        expected = [(11, 5)]
        if (configured or rust_version) == "1.73":
            expected.insert(0, (3, 5))
        assert found == expected, (rust_version, configured, found, expected)
        locations = Counter((Finding(LINT, "main.rs", line, column, "warning"), "")
                            for line, column in expected)
        reports = {clippy: check(inspected, SOURCE, {LINT}, locations, clippy=clippy)
                   for clippy in (False, True)}
        configurations[rust_version, configured] = (manifest, config, reports)
        print(rust_version, configured, "matched in both profiles", expected, flush=True)

    for edited, states in (
        ("Cargo.toml", (("1.72", None), ("1.73", None), ("1.72", None))),
        ("clippy.toml", (("1.72", None), ("1.72", "1.73"), ("1.72", None))),
    ):
        index = 0 if edited == "Cargo.toml" else 1
        manifest, config, _ = configurations[states[0]]
        (inspected / "Cargo.toml").write_text(manifest)
        (inspected / "clippy.toml").write_text(config)
        for clippy in (False, True):
            sequence = [(configurations[state][index], configurations[state][2][clippy])
                        for state in states]
            compare_served(BINARY, inspected, folder / "cache", inspected / edited,
                           sequence, clippy=clippy)
        print(edited, "served edit and reversal matched in both profiles", flush=True)
