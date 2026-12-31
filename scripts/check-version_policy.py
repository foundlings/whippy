#!/usr/bin/env python3
"""Compare manifest priorities and minimum Rust versions with the pinned Clippy driver."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::lint_groups_priority"
SOURCE = "#![allow(dead_code)]\nfn main() {}\n"
BASE = '''[package]
name = "priority_control"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "priority_control"
path = "main.rs"
test = false

[workspace]

[lints.clippy]
all = "warn"
needless_return = "allow"

[workspace.lints.clippy]
pedantic = "warn"
similar_names = "allow"
'''
LOWERED = BASE.replace('all = "warn"', 'all = { level = "warn", priority = -1 }').replace(
    'pedantic = "warn"', 'pedantic = { level = "warn", priority = -1 }'
)
SAME_LEVEL = '''[package]
name = "priority_control"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "priority_control"
path = "main.rs"
test = false

[workspace]

[lints.clippy]
style = "warn"
needless_borrow = "warn"
'''


def clippy_driver(inspected, options=()):
    root = inspected.parent / "oracle"
    root.mkdir(exist_ok=True)
    for filename in ("Cargo.toml", "main.rs"):
        (root / filename).write_bytes((inspected / filename).read_bytes())
    result = subprocess.run(
        ["clippy-driver", "--crate-name", "priority_control", "--edition=2024",
         "--crate-type=bin", "--emit=metadata", "--error-format=json", "--out-dir",
         str(root), *options, str(root / "main.rs")],
        cwd=root,
        capture_output=True,
        timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(root)),
    )
    findings = Counter()
    for line in (result.stdout + b"\n" + result.stderr).splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        code = message.get("code") or {}
        if code.get("code") != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(("unexpected pinned-driver error", message))
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        if Path(primary["file_name"]).name != "Cargo.toml":
            raise ValueError(("unexpected primary manifest", primary))
        findings[Finding(LINT, "Cargo.toml", primary["line_start"],
                         primary["column_start"], message["level"])] += 1
    expected_status = int(any(site.level == "error" for site in findings))
    if result.returncode != expected_status:
        raise ValueError(("pinned-driver status", expected_status, result.returncode, findings))
    return findings


def whippy(root, profile, options=()):
    args = [str(BINARY), str(root), "--message-format=json", *options]
    if profile:
        args.append("--compat=clippy")
    result = subprocess.run(
        args,
        capture_output=True,
        timeout=180,
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
    )
    found = parse_whippy(result.returncode, result.stdout, profile=profile)
    return Counter({site: count for site, count in found.items() if site.lint == LINT}), json.loads(result.stdout)


MSRV_SOURCE = '''#![allow(dead_code)]
#![warn(clippy::incompatible_msrv)]
fn newer(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
fn older(value: Option<u8>) -> Option<u8> { value.map(|item| item + 1) }
struct User;
impl User { fn is_none_or<F>(&self, _: F) -> bool { true } }
fn custom(user: User) { let _ = user.is_none_or(|_: u8| true); }
#[allow(clippy::incompatible_msrv)]
fn suppressed(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
#[deny(clippy::incompatible_msrv)]
fn escalated(value: Option<u8>) -> Option<u8> { value.is_none_or(|item| item > 0).then_some(1) }
#[clippy::msrv = "1.82"]
fn supported(value: Option<u8>) -> bool { value.is_none_or(|item| item > 0) }
fn main() {}
'''


def check_msrv():
    with TemporaryDirectory(dir="scratch") as temporary:
        root = package(Path(temporary).resolve())
        config = root / "clippy.toml"
        names = {"clippy::incompatible_msrv"}
        low = 'msrv = "1.70"\n'
        high = 'msrv = "1.82"\n'
        config.write_text(low)
        (root.parent / "clippy.toml").write_text(low)
        before = driver(root.parent, MSRV_SOURCE, names)
        levels = Counter(site.level for site in locations(before).elements())
        require("older compiler, override, shadow, allow and deny", Counter(warning=1, error=1), levels)
        config.write_text(high)
        (root.parent / "clippy.toml").write_text(high)
        after = driver(root.parent, MSRV_SOURCE, names)
        require("supported at the stabilization boundary", Counter(), after)
        for profile in (False, True):
            config.write_text(low)
            initial = check(root, MSRV_SOURCE, names, before, clippy=profile)
            config.write_text(high)
            edited = check(root, MSRV_SOURCE, names, after, clippy=profile)
            config.write_text(low)
            compare_served(
                BINARY, root, root.parent / f"msrv-cache-{profile}", config,
                [(low, initial), (high, edited), (low, initial)], clippy=profile,
            )
        print("MSRV boundaries and inherited settings match under edit and reversal")


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        root = Path(temporary).resolve() / "sample"
        root.mkdir()
        manifest = root / "Cargo.toml"
        manifest.write_text(BASE)
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname = "priority_control"\nversion = "0.1.0"\n'
        )
        (root / "main.rs").write_text(SOURCE)

        driver_base = clippy_driver(root)
        errors = Counter(Finding(LINT, "Cargo.toml", line, 1, "error") for line in (14, 18))
        warnings = Counter(Finding(LINT, "Cargo.toml", line, 1, "warning") for line in (14, 18))
        require("bare driver priority errors", errors, driver_base)
        # Cargo forwards package lint levels, but does not inherit the workspace table here.
        package_flags = ("-Wclippy::all", "-Aclippy::needless_return")
        configured = clippy_driver(root, package_flags)
        require("Cargo priority warnings", warnings, configured)
        require("explicit deny", errors, clippy_driver(root, (*package_flags, f"-D{LINT}")))
        require("explicit allow", Counter(), clippy_driver(root, (*package_flags, f"-A{LINT}")))

        reports = []
        for profile in (False, True):
            for mode, options, oracle in (
                ("manifest", (), configured),
                ("deny", (f"-D{LINT}",), driver_base),
                ("allow", (f"-A{LINT}",), Counter()),
            ):
                observed, baseline = whippy(root, profile, options)
                require(f"{mode} locations and levels in profile {profile}", oracle, observed)
                reports.append((profile, mode, options, baseline))

        manifest.write_text(LOWERED)
        driver_lowered = clippy_driver(root)
        require("lower group priorities are quiet in pinned Clippy", Counter(), driver_lowered)
        for profile, mode, options, baseline in reports:
            manifest.write_text(LOWERED)
            found, report = whippy(root, profile, options)
            require(f"lower group priorities in profile {profile}", Counter(), found)
            manifest.write_text(SAME_LEVEL)
            same_level_driver = clippy_driver(root)
            require("equal level group control is quiet in pinned Clippy", Counter(), same_level_driver)
            same_level, same_level_report = whippy(root, profile, options)
            require(f"equal level group control in profile {profile}", Counter(), same_level)
            manifest.write_text(LOWERED)
            changed, changed_report = whippy(root, profile, options)
            require(f"lower priority reversal target in profile {profile}", Counter(), changed)
            manifest.write_text(BASE)
            reversed_driver = clippy_driver(root)
            require("pinned driver restored original manifest findings", driver_base, reversed_driver)
            compare_served(
                BINARY,
                root,
                root.parent / f"priority-cache-{profile}-{mode}",
                manifest,
                [(BASE, baseline), (LOWERED, report), (SAME_LEVEL, same_level_report),
                 (LOWERED, changed_report), (BASE, baseline)],
                clippy=profile, options=options,
            )
            if changed_report != report:
                raise ValueError(("clean scan changed during manifest control", profile))

        print("pinned package and workspace manifest primary sites, equal/lower priority negatives, served reversal")


if __name__ == "__main__":
    check_msrv()
    main()
