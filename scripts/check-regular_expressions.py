#!/usr/bin/env python3
"""Compare regex checks with fresh original Clippy controls."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from dependency_controls import metadata_only
from rule_controls import check, edits, locations, package, require
from nagz_differential import Finding

NAMES = {"clippy::invalid_regex", "clippy::regex_creation_in_loops"}
SOURCE = '''#![warn(clippy::invalid_regex, clippy::regex_creation_in_loops)]
#![allow(clippy::never_loop)] use regex::Regex;
fn direct() {
    let _bad = Regex::new("(");
    let _good = Regex::new("a+");
    let _dynamic = Regex::new(std::env::var("PATTERN").as_deref().unwrap_or("a"));
}
fn loops() {
    loop {
        let _once = Regex::new("c+");
        break;
    }
    while false {
        let _never = Regex::new("d+");
    }
    for value in 0..2 {
        let _literal = Regex::new("b+");
        let _dependent = Regex::new(&value.to_string());
    }
}
struct Custom;
impl Custom { fn new(_: &str) -> Self { Self } }
fn custom() { for _ in 0..2 { let _ = Custom::new("b+"); } }
fn main() {}
'''


def driver(root, source, expected=None):
    (root / "main.rs").write_text(source)
    process = subprocess.run(
        ["cargo", "+1.100.0", "clippy", "--locked", "--offline", "--message-format=json"],
        cwd=root, capture_output=True, timeout=180,
        env=dict(os.environ, CARGO_TARGET_DIR=str(root.parent / "oracle-target")),
    )
    found = Counter()
    for line in process.stdout.splitlines():
        message = json.loads(line).get("message")
        if message and message["level"] == "error" and message.get("code") and message["code"]["code"] not in NAMES:
            raise ValueError(message["message"])
        if not message or not message.get("code") or message["code"]["code"] not in NAMES:
            continue
        primary, = [span for span in message["spans"] if span["is_primary"]]
        site = Finding(message["code"]["code"], "main.rs", primary["line_start"],
                       primary["column_start"], message["level"])
        found[site] += 1
    original = Counter({
        Finding("clippy::invalid_regex", "main.rs", 4, 28, "warning"): 1,
        Finding("clippy::regex_creation_in_loops", "main.rs", 14, 22, "warning"): 1,
        Finding("clippy::regex_creation_in_loops", "main.rs", 17, 24, "warning"): 1,
    })
    expected_findings = expected if expected is not None else original
    require("original primary starts, levels and multiplicity", expected_findings, found)
    require("synthetic driver status", bool(any(site.level == "error" for site in found)),
            process.returncode != 0)
    return found


def messages(sites):
    return Counter({(site, ""): count for site, count in sites.items()})


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text() + '\n[dependencies]\nregex = "=1.13.2"\n')
        subprocess.run(["cargo", "+1.100.0", "generate-lockfile", "--offline"], cwd=root,
                       check=True, timeout=180)
        oracle_root = root.parent / "oracle"
        oracle_root.mkdir()
        (oracle_root / "Cargo.toml").write_text(manifest.read_text())
        (oracle_root / "Cargo.lock").write_text((root / "Cargo.lock").read_text())
        oracle = driver(oracle_root, SOURCE)
        with metadata_only(root):
            report = check(root, SOURCE, NAMES, messages(oracle))
            suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
            require("full suppression", Counter(), driver(oracle_root, suppressed, Counter()))
            check(root, suppressed, NAMES, Counter())
            check(root, suppressed, NAMES, Counter(), clippy=True)
            denied = SOURCE.replace("#![warn(", "#![deny(", 1)
            denied_sites = Counter({
                Finding("clippy::invalid_regex", "main.rs", 4, 28, "error"): 1,
                Finding("clippy::regex_creation_in_loops", "main.rs", 14, 22, "error"): 1,
                Finding("clippy::regex_creation_in_loops", "main.rs", 17, 24, "error"): 1,
            })
            require("deny escalation", denied_sites, driver(oracle_root, denied, denied_sites))
            check(root, denied, NAMES, messages(denied_sites))
            check(root, denied, NAMES, messages(denied_sites), clippy=True)
            clippy_report = check(root, SOURCE, NAMES, messages(oracle), clippy=True)
            changed = SOURCE.replace('Regex::new("a+")', 'Regex::new("(")', 1)
            changed_expected = oracle.copy()
            changed_expected[Finding("clippy::invalid_regex", "main.rs", 5, 29, "warning")] += 1
            changed_oracle = driver(oracle_root, changed, changed_expected)
            changed_report = check(root, changed, NAMES, messages(changed_oracle))
            changed_clippy = check(root, changed, NAMES, messages(changed_oracle), clippy=True)
            edits(root, (SOURCE, report), (changed, changed_report))
            edits(root, (SOURCE, clippy_report), (changed, changed_clippy), clippy=True)
            print("pinned originals, exact findings and served edit reversal in both profiles")


if __name__ == "__main__":
    main()
