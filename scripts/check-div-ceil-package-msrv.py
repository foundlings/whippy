"""Reproduce the manifest and package config MSRV gap on original source."""
from pathlib import Path
import json
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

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


def locations(records):
    return [(row["line"], row["column"]) for row in records if row["code"] == LINT]


with TemporaryDirectory(dir="scratch", prefix="ceil-msrv.") as temp:
    folder = Path(temp).resolve()
    reference = folder / "reference"
    scan_copy = folder / "whippy"
    reference.mkdir()
    scan_copy.mkdir()
    oracle = package(reference)
    inspected = package(scan_copy)
    for root in (oracle, inspected):
        (root / "main.rs").write_text(SOURCE)
    original = (oracle / "Cargo.toml").read_text().replace('edition="2024"', 'edition="2021"')
    for rust_version, configured in (("1.72", None), ("1.73", None),
                                     ("1.73", "1.72"), ("1.72", "1.73")):
        for root in (oracle, inspected):
            (root / "Cargo.toml").write_text(original.replace('edition="2021"',
                f'edition="2021"\nrust-version="{rust_version}"'))
            (root / "clippy.toml").write_text(f'msrv="{configured}"\n' if configured else "")
        driver = subprocess.run(["cargo", "clippy", "--offline", "--locked", "--message-format=json"],
                                cwd=oracle, capture_output=True, text=True, check=True)
        found = []
        for record in map(json.loads, driver.stdout.splitlines()):
            message = record.get("message", {})
            if (message.get("code") or {}).get("code") != LINT:
                continue
            primary, = (span for span in message["spans"] if span["is_primary"])
            found.append((primary["line_start"], primary["column_start"]))
        run = subprocess.run([BINARY, inspected, "--message-format=json", "--compat=clippy"],
                             capture_output=True, text=True, timeout=90)
        result = json.loads(run.stdout)
        assert result["outcome"] != "failed"
        print(rust_version, configured, "clippy", found, "whippy", locations(result["diagnostics"]),
              flush=True)
