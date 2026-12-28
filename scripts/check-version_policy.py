#!/usr/bin/env python3
"""Compare Cargo lint priorities and written MSRV cases with pinned Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY

NAMES = {"clippy::lint_groups_priority", "clippy::incompatible_msrv"}
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::incompatible_msrv)]
fn newer(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
fn older(value: Option<u8>) -> Option<u8> { value.map(|item| item + 1) }
#[allow(clippy::incompatible_msrv)]
fn suppressed(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
#[deny(clippy::incompatible_msrv)]
fn escalated(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
fn main() {}
'''


def scan(root, profile=False):
    args = [str(BINARY), str(root), "--message-format=json"]
    if profile:
        args.append("--compat=clippy")
    result = subprocess.run(args, capture_output=True, timeout=180,
                            env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    return parse_whippy(result.returncode, result.stdout, profile=profile), json.loads(result.stdout)


def cargo_driver(root):
    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "target"))
    result = subprocess.run(["cargo", "clippy", "--offline", "--message-format=json"],
                            cwd=root, capture_output=True, timeout=180, env=env)
    findings = Counter()
    for line in result.stderr.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        code = message.get("code") or {}
        if code.get("code") != "clippy::lint_groups_priority":
            continue
        span, = (span for span in message["spans"] if span["is_primary"])
        findings[Finding(code["code"], "Cargo.toml", span["line_start"],
                         span["column_start"], message["level"])] += 1
    if not findings:
        raise ValueError("Cargo driver produced no lint_groups_priority control")
    return findings


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        root = Path(temporary).resolve() / "sample"
        root.mkdir()
        manifest = root / "Cargo.toml"
        source = root / "main.rs"
        manifest.write_text('''[package]\nname="version_policy"\nversion="0.1.0"\nedition="2024"\n\n[[bin]]\npath="main.rs"\ntest=false\n\n[lints.clippy]\nall="warn"\nneedless_return="allow"\n''')
        (root / "clippy.toml").write_text('msrv = "1.70"\n')
        source.write_text(SOURCE)
        original_driver = cargo_driver(root)
        if len(original_driver) != 1:
            raise ValueError(("group conflict count", original_driver))
        original_reports = []
        for profile in (False, True):
            original, report = scan(root, profile)
            original_reports.append((profile, original, report))
            if not any(site.lint == "clippy::incompatible_msrv" for site in original):
                raise ValueError(("MSRV positive missing", profile, original))
        edited = manifest.read_text().replace('all="warn"', 'all={level="warn", priority=-1}')
        manifest.write_text(edited)
        clean_driver = cargo_driver(root)
        if clean_driver:
            raise ValueError(("lower-priority group should be quiet", clean_driver))
        for profile, expected, old_report in original_reports:
            changed, changed_report = scan(root, profile)
            if Counter(site for site in changed if site.lint == "clippy::lint_groups_priority"):
                raise ValueError(("manifest-only priority edit stayed stale", profile, changed))
            compare_served(BINARY, root, root.parent / f"cache-{profile}", manifest,
                           [old_report, changed_report, old_report], clippy=profile)
        print("priority conflict, lower-priority control, written MSRV, both profiles, manifest edit and reversal")


if __name__ == "__main__":
    main()
