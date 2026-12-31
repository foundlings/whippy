"""Compare resolved primitive NaN comparisons with rustc and clippy-driver."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "invalid_nan_comparisons"
SOURCE = Path("corpus/typed/invalid_nan_comparisons.rs")


def marked_lines(text, marker):
    return [
        (number, line.partition("//")[0])
        for number, line in enumerate(text.splitlines(), 1)
        if line.partition("//")[2].strip() == marker
    ]


def expected_sites(text, level):
    expected = Counter()
    for line_number, code in marked_lines(text, "hit"):
        column = len(code) - len(code.lstrip()) + 1
        expected[Finding(LINT, "main.rs", line_number, column, level)] += 1
    return expected


def rustc_driver(directory, text, edition):
    source = directory / "main.rs"
    source.write_text(text)
    process = subprocess.run(
        [
            "rustc",
            f"--edition={edition}",
            "--crate-type=lib",
            "--emit=metadata",
            "--error-format=json",
            "--out-dir",
            str(directory),
            str(source),
        ],
        capture_output=True,
        timeout=180,
        env=dict(os.environ),
    )
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        code = message.get("code")
        if not code or code.get("code") != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        site = Finding(
            LINT,
            Path(primary["file_name"]).name,
            primary["line_start"],
            primary["column_start"],
            message["level"],
        )
        findings[(site, message["message"])] += 1
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("rustc status", process.returncode, findings))
    return findings


def reference(directory, text, level, edition, positives=14, quiet=6):
    expected = expected_sites(text, level)
    require("positive marker count", positives, len(marked_lines(text, "hit")))
    require("quiet marker count", quiet, len(marked_lines(text, "quiet")))
    rustc = rustc_driver(directory, text, edition)
    clippy = driver(directory, text, {LINT}, edition=edition)
    require("rustc comparison starts", expected, locations(rustc))
    require("clippy-driver comparison starts", expected, locations(clippy))
    return clippy


def with_level(text, level):
    return text.replace(
        "#![allow(dead_code)]",
        f"#![allow(dead_code)]\n#![{level}(invalid_nan_comparisons)]",
        1,
    )


def main():
    source = SOURCE.read_text()
    repaired = source.replace(
        "left_f32 == f32::NAN; // hit",
        "left_f32 == f32::INFINITY; // quiet",
        1,
    )
    if repaired == source:
        raise ValueError("missing served NaN comparison edit")
    require("edited hit count", 13, len(marked_lines(repaired, "hit")))
    require("edited quiet count", 7, len(marked_lines(repaired, "quiet")))
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        for edition in (2021, 2024):
            for clippy in (False, True):
                for level in ("warn", "deny"):
                    configured = with_level(source, level)
                    edited = with_level(repaired, level)
                    severity = "warning" if level == "warn" else "error"
                    driver_directory = directory / f"drivers-{edition}-{clippy}-{level}"
                    driver_directory.mkdir()
                    expected = reference(driver_directory, configured, severity, edition)
                    edited_expected = reference(
                        driver_directory,
                        edited,
                        severity,
                        edition,
                        positives=13,
                        quiet=7,
                    )
                    package_directory = directory / f"package-{edition}-{clippy}-{level}"
                    package_directory.mkdir()
                    root = package(package_directory, edition=edition)
                    before = check(root, configured, {LINT}, expected, clippy=clippy)
                    after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
                    compare_served(
                        BINARY,
                        root,
                        directory / f"cache-{edition}-{clippy}-{level}",
                        root / "main.rs",
                        [(configured, before), (edited, after), (configured, before)],
                        clippy=clippy,
                    )
    print("Rustc and clippy-driver NaN starts, controls and served reversal matched.")


if __name__ == "__main__":
    main()
