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
from rule_controls import BINARY, check, driver, locations

NAMES = {"clippy::lint_groups_priority", "clippy::incompatible_msrv"}
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::incompatible_msrv)]
fn newer(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
fn older(value: Option<u8>) -> Option<u8> { value.map(|item| item + 1) }
struct User;
impl User { fn is_none_or<F>(&self, _: F) -> bool { true } }
fn custom(user: User) { let _ = user.is_none_or(|_| true); }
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
    findings = parse_whippy(result.returncode, result.stdout, profile=profile)
    return Counter({site: count for site, count in findings.items() if site.lint in NAMES}), json.loads(result.stdout)


def cargo_driver(root):
    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root.parent / "cargo-target"))
    result = subprocess.run(["cargo", "clippy", "--offline", "--message-format=json"],
                            cwd=root, capture_output=True, timeout=180, env=env)
    findings = Counter()
    for line in (result.stdout + b"\n" + result.stderr).splitlines():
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
        (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname = "version_policy"\nversion = "0.1.0"\n')
        (root / "clippy.toml").write_text('msrv = "1.70"\n')
        source.write_text(SOURCE)
        original_driver = cargo_driver(root)
        if len(original_driver) != 1:
            raise ValueError(("group conflict count", original_driver))
        msrv_driver = driver(root, SOURCE, {"clippy::incompatible_msrv"})
        msrv_sites = locations(msrv_driver)
        if sum(msrv_sites.values()) != 2 or {site.level for site in msrv_sites} != {"warning", "error"}:
            raise ValueError(("MSRV suppression and escalation", msrv_sites))
        expected = original_driver + msrv_sites
        original_reports = []
        for profile in (False, True):
            original, report = scan(root, profile)
            original_reports.append((profile, original, report))
            require(f"exact pinned findings in profile {profile}", expected, original)
            check(root, SOURCE, {"clippy::incompatible_msrv"}, msrv_driver, clippy=profile)
        original_manifest = manifest.read_text()
        edited = original_manifest.replace('all="warn"', 'all={level="warn", priority=-1}')
        manifest.write_text(edited)
        clean_driver = cargo_driver(root)
        if clean_driver:
            raise ValueError(("lower-priority group should be quiet", clean_driver))
        lower_reports = []
        for profile, _expected, old_report in original_reports:
            manifest.write_text(edited)
            changed, changed_report = scan(root, profile)
            require(f"group priority edit in profile {profile}", msrv_sites, changed)
            compare_served(BINARY, root, root.parent / f"cache-{profile}", manifest,
                           [(original_manifest, old_report), (edited, changed_report),
                            (original_manifest, old_report)], clippy=profile)
            lower_reports.append((profile, changed_report))
        manifest.write_text(edited)
        config = root / "clippy.toml"
        original_config = config.read_text()
        config.write_text('msrv = "1.83"\n')
        high_driver = driver(root, SOURCE, {"clippy::incompatible_msrv"})
        if locations(high_driver):
            raise ValueError(("higher MSRV should accept the standard item", locations(high_driver)))
        high_config = config.read_text()
        for profile, old_report in lower_reports:
            changed, changed_report = scan(root, profile)
            require(f"MSRV config edit in profile {profile}", Counter(),
                    Counter(site for site in changed if site.lint == "clippy::incompatible_msrv"))
            compare_served(BINARY, root, root.parent / f"msrv-cache-{profile}", config,
                           [(original_config, old_report), (high_config, changed_report),
                            (original_config, old_report)], clippy=profile)
        print("priority conflict, lower-priority control, written MSRV, both profiles, manifest edit and reversal")


if __name__ == "__main__":
    main()
