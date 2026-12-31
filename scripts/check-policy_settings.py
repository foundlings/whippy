"""Compare configured policy checks and configuration-only served edits."""
from collections import Counter
import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import response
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
    # A combined mutation can mask stale results if just one setting invalidates the cache.
    isolated = Counter()
    baseline = set(initial.splitlines())
    for before, current, after in zip(configurations, configurations[1:], configurations[2:]):
        if before == after == initial and len(baseline - set(current.splitlines())) == 1:
            isolated.update(baseline - set(current.splitlines()))
    require("one isolated reversal per policy", Counter(baseline), isolated)
    reports = {False: [], True: []}
    for index, text in enumerate(configurations):
        configuration.write_text(text)
        (root.parent / "clippy.toml").write_text(text)
        oracle = driver(root.parent, SOURCE, NAMES)
        if index == 0:
            require("all requested names have pinned positives", NAMES,
                    {site.lint for site in locations(oracle)})
        if index == 1:
            require("changed configuration retains only import rename", {"clippy::missing_enforced_import_renames"},
                    {site.lint for site in locations(oracle)})
        reports[False].append(check(root, SOURCE, NAMES, oracle))
        reports[True].append(check(root, SOURCE, NAMES, oracle, clippy=True))
    for clippy in (False, True):
        with subprocess.Popen([BINARY, root, *( ["--compat=clippy"] if clippy else []), "--serve"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              env=dict(os.environ, WHIPPY_CACHE_DIR="")) as child:
            try:
                for text, expected in zip(configurations, reports[clippy], strict=True):
                    configuration.write_text(text)
                    child.stdin.write(b"scan\n")
                    child.stdin.flush()
                    actual = json.loads(response(child.stdout, 180))
                    require("served config-only report", expected, actual)
                child.stdin.close()
                child.wait(timeout=180)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
    configuration.write_text("")
    (root.parent / "clippy.toml").write_text("")
    disabled_driver = driver(root.parent, SOURCE, NAMES)
    require("disabled configuration stays quiet", Counter(), locations(disabled_driver))
    check(root, SOURCE, NAMES, disabled_driver)
    configuration.write_text("enforced-import-renames = [{ path = 'bad::Value' }]\n")
    malformed = subprocess.run([BINARY, root, "--message-format=json"], capture_output=True,
                               env=dict(os.environ, WHIPPY_CACHE_DIR=""), timeout=180)
    require("malformed config is setup failure", 2, malformed.returncode)
    malformed_report = json.loads(malformed.stdout)
    require("malformed settings diagnostic", {"clippy_config_parse"},
            {diagnostic["code"] for diagnostic in malformed_report["diagnostics"]})
