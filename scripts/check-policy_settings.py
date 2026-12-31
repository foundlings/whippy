"""Compare configured policy checks and configuration-only served edits."""
from collections import Counter
import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, check, driver, locations, package, require

NAMES = {
    "clippy::missing_enforced_import_renames",
    "clippy::disallowed_fields",
    "clippy::await_holding_invalid_type",
    "clippy::excessive_nesting",
}
SOURCE = r'''#![allow(dead_code)]
use std::ops::Range;
use std::string::String;
async fn pause() {}
async fn guarded() { let guard = std::string::String::new(); pause().await; let _ = &guard; }
async fn dropped() { let guard = std::string::String::new(); drop(guard); pause().await; }
async fn shadowed() { let guard = std::string::String::new(); pause().await; { let guard = std::string::String::new(); let _ = &guard; } }
fn fields(range: Range<u8>) -> u8 { range.start }
fn nested() { if true { if true { if true { let _ = 1; } } } }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::ops::Range as Span;
use std::string::String as Text;
async fn pause() {}
async fn guarded() { let guard = std::string::String::new(); pause().await; let _ = &guard; }
async fn dropped() { let guard = std::string::String::new(); drop(guard); pause().await; }
async fn shadowed() { let guard = std::string::String::new(); pause().await; { let guard = std::string::String::new(); let _ = &guard; } }
fn fields(range: Span<u8>) -> u8 { range.start }
fn nested() { if true { if true { if true { let _ = 1; } } } }
fn main() {}
'''

with TemporaryDirectory(dir="scratch") as temporary:
    root = package(Path(temporary).resolve())
    configuration = root / "clippy.toml"
    configuration.write_text(
        'enforced-import-renames = [{ path = "std::string::String", rename = "Text" }]\n'
        'disallowed-fields = ["std::ops::Range::start"]\n'
        'await-holding-invalid-types = ["std::string::String"]\n'
        'excessive-nesting-threshold = 2\n'
    )
    initial = configuration.read_text()
    changed = (
        'enforced-import-renames = [{ path = "std::string::String", rename = "Text" }]\n'
        'disallowed-fields = ["std::ops::Range::end"]\n'
        'await-holding-invalid-types = ["std::net::Ipv4Addr"]\n'
        'excessive-nesting-threshold = 4\n'
    )
    configurations = [initial, changed, initial]
    policies = {
        "enforced-import-renames": ("clippy::missing_enforced_import_renames", "[{ path = 'bad::Value' }]"),
        "disallowed-fields": ("clippy::disallowed_fields", "[42]"),
        "await-holding-invalid-types": ("clippy::await_holding_invalid_type", "[false]"),
        "excessive-nesting-threshold": ("clippy::excessive_nesting", "-1"),
    }
    omitted = {}
    for key, (lint, _) in policies.items():
        text = "".join(line for line in initial.splitlines(True) if not line.startswith(key + " ="))
        omitted[text] = lint
        configurations.extend([text, initial])
    # A combined mutation can mask stale results if just one setting invalidates the cache.
    isolated = Counter()
    baseline = set(initial.splitlines())
    for before, current, after in zip(configurations, configurations[1:], configurations[2:]):
        if before == after == initial and len(baseline - set(current.splitlines())) == 1:
            isolated.update(baseline - set(current.splitlines()))
    require("one isolated reversal per policy", Counter(baseline), isolated)
    reference_config = root.parent / "clippy.toml"
    reference_config.write_text(initial)
    baseline_sites = locations(driver(root.parent, SOURCE, NAMES))
    require("all requested names have pinned positives", NAMES, {s.lint for s in baseline_sites})
    reports = {False: [], True: []}
    for text in configurations:
        configuration.write_text(text)
        reference_config.write_text(text)
        oracle = driver(root.parent, SOURCE, NAMES)
        retained = NAMES - {omitted.get(text)}
        if text == changed:
            retained = {"clippy::missing_enforced_import_renames"}
        require("only edited policies change", Counter(s for s in baseline_sites.elements()
                                                        if s.lint in retained), locations(oracle))
        for compat, sequence in reports.items():
            sequence.append((text, check(root, SOURCE, NAMES, oracle, clippy=compat)))
    for compat, sequence in reports.items():
        compare_served(BINARY, root, root.parent / "cache", configuration, sequence, clippy=compat)

    for level in ("allow", "deny"):
        source = SOURCE.replace("allow(dead_code)", f"{level}({', '.join(sorted(NAMES))})")
        oracle = driver(root.parent, source, NAMES)
        expected = Counter()
        if level == "deny":
            expected.update(s._replace(level="error") for s in baseline_sites.elements())
        require(level, expected, locations(oracle))
        for compat in reports:
            check(root, source, NAMES, oracle, clippy=compat)

    configuration.write_text("")
    reference_config.write_text("")
    disabled_driver = driver(root.parent, SOURCE, NAMES)
    require("disabled configuration stays quiet", Counter(), locations(disabled_driver))
    for compat in reports:
        check(root, SOURCE, NAMES, disabled_driver, clippy=compat)

    for key, (_, invalid) in policies.items():
        configuration.write_text(f"{key} = {invalid}\n")
        for flags in ([], ["--compat=clippy"]):
            malformed = subprocess.run([BINARY, root, "--message-format=json", *flags],
                                       capture_output=True, env=dict(os.environ, WHIPPY_CACHE_DIR=""),
                                       timeout=180)
            require(f"{key} setup failure", 2, malformed.returncode)
            diagnostics = json.loads(malformed.stdout)["diagnostics"]
            require(f"{key} parse diagnostic", ["clippy_config_parse"], [d["code"] for d in diagnostics])
    print("Both profiles matched 11 served states, allow, deny, disabled and four parse failures")
