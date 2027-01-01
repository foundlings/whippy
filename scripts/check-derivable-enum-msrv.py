"""Compare enum Default derivation across manifest and configured MSRV edits."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding
from rule_controls import BINARY, check, package

LINT = "clippy::derivable_impls"
SOURCE = """#![warn(clippy::derivable_impls)]
pub enum Plain { Value }
impl Default for Plain {
    fn default() -> Self { Self::Value }
}
pub enum ScopedNew { Value }
#[clippy::msrv = "1.62"]
impl Default for ScopedNew {
    fn default() -> Self { Self::Value }
}
pub enum ScopedOld { Value }
#[clippy::msrv = "1.61"]
impl Default for ScopedOld {
    fn default() -> Self { Self::Value }
}
pub struct Record { member: i32 }
impl Default for Record {
    fn default() -> Self { Self { member: 0 } }
}

fn main() {}
"""


with TemporaryDirectory(dir="scratch", prefix="derive-msrv.") as temp:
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
    for rust_version, configured in (("1.61", None), ("1.62", None),
                                     ("1.62", "1.61"), ("1.61", "1.62")):
        manifest = original.replace('edition="2021"',
                                    f'edition="2021"\nrust-version="{rust_version}"')
        config = f'msrv="{configured}"\n' if configured else ""
        for root in (oracle, inspected):
            (root / "Cargo.toml").write_text(manifest)
            (root / "clippy.toml").write_text(config)
        driver = subprocess.run(["cargo", "clippy", "--offline", "--locked", "--message-format=json"],
                                cwd=oracle, capture_output=True, text=True, check=True, timeout=120)
        found = []
        for record in map(json.loads, driver.stdout.splitlines()):
            message = record.get("message", {})
            if (message.get("code") or {}).get("code") != LINT:
                continue
            primary, = (span for span in message["spans"] if span["is_primary"])
            found.append((primary["line_start"], primary["column_start"]))
        expected = [(8, 1), (17, 1)]
        if (configured or rust_version) == "1.62":
            expected.insert(0, (3, 1))
        assert found == expected, (rust_version, configured, found, expected)
        locations = Counter((Finding(LINT, "main.rs", line, column, "warning"), "")
                            for line, column in expected)
        reports = {clippy: check(inspected, SOURCE, {LINT}, locations, clippy=clippy)
                   for clippy in (False, True)}
        configurations[rust_version, configured] = (manifest, config, reports)
        print(rust_version, configured, "matched in both profiles", expected, flush=True)

    for edited, states in (
        ("Cargo.toml", (("1.61", None), ("1.62", None), ("1.61", None))),
        ("clippy.toml", (("1.61", None), ("1.61", "1.62"), ("1.61", None))),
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
