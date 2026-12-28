"""Check direct debug operands and a declarative error macro with the pinned driver."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
import time

from nagz_differential import Finding, require
from rule_controls import check, edits, locations, package
from ui_workspace import check_output

NAME = "clippy::unnecessary_debug_formatting"
SOURCE = """#![allow(dead_code, unused_variables)]
#![warn(clippy::unnecessary_debug_formatting)]
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
fn ordinary(path: &Path, owned: PathBuf, os: OsString) {
    println!("{path:?}");
    let _ = format!("{:?}", owned);
    eprintln!("name {os:?}");
    let _ = anyhow::anyhow!("bad name {os:?}");
    println!("{:?}", 42);
    println!("{}", path.display());
}
#[clippy::msrv = "1.86"]
fn earlier(name: &OsStr) { println!("{name:?}"); }
#[clippy::msrv = "1.87"]
#[deny(clippy::unnecessary_debug_formatting)]
fn supported(name: &OsStr) { println!("{name:?}"); }
struct Show(PathBuf);
impl std::fmt::Debug for Show {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}", self.0)
    }
}
#[test]
fn in_test() { let name = OsString::new(); eprintln!("{name:?}"); }
fn generic<T: std::fmt::Debug>(item: &T) { println!("{item:?}"); }
#[allow(clippy::unnecessary_debug_formatting)]
fn suppressed(item: &Path) { eprintln!("{item:?}"); }
mod local {
    #[derive(Debug)]
    struct OsString;
    macro_rules! anyhow { ($message:literal) => { 7 }; }
    fn custom(value: OsString, path: &std::path::Path) {
        println!("{value:?}");
        let _ = anyhow!("{path:?}");
    }
}
"""
EDITED = (SOURCE.replace('println!("{path:?}")', 'println!("{}", path.display())')
          .replace('format!("{:?}", owned)', 'format!("{}", owned.display())')
          .replace('eprintln!("name {os:?}")', 'eprintln!("name {}", os.display())')
          .replace('anyhow::anyhow!("bad name {os:?}")',
                   'anyhow::anyhow!("bad name {}", os.display())')
          .replace('fn supported(name: &OsStr) { println!("{name:?}"); }',
                   'fn supported(name: &OsStr) { println!("{}", name.display()); }'))


def oracle(root, text):
    (root / "main.rs").write_text(text)
    result = subprocess.run(
        ["cargo", "clippy", "--locked", "--offline", "--tests", "--message-format=json"],
        cwd=root, timeout=180, capture_output=True,
        env=dict(os.environ, CARGO_TARGET_DIR=str(root.parent / "reference-target"),
                 CARGO_BUILD_JOBS="4", CARGO_NET_OFFLINE="true"))
    messages = Counter()
    for event in map(json.loads, result.stdout.splitlines()):
        if event["reason"] != "compiler-message":
            continue
        diagnostic = event["message"]
        if (diagnostic.get("code") or {}).get("code") == NAME:
            primary, = [s for s in diagnostic["spans"] if s["is_primary"]]
            site = Finding(NAME, primary["file_name"], primary["line_start"],
                           primary["column_start"], diagnostic["level"])
            messages[site, diagnostic["message"]] += 1
        elif diagnostic["level"] == "error":
            raise ValueError(diagnostic)
    if result.returncode != (101 if any(s.level == "error" for s, _ in messages) else 0):
        raise ValueError(("driver status", result.returncode, result.stderr))
    return messages


with TemporaryDirectory(prefix="whippy-debug-") as directory:
    base = Path(directory)
    root = package(base)
    reference = base / "reference"
    reference.mkdir()
    manifest = root / "Cargo.toml"
    content = manifest.read_text().replace("[[bin]]", "[[test]]").replace("test=false", "")
    content += '\n[dependencies]\nanyhow = "=1.0.105"\n'
    manifest.write_text(content)
    (reference / "Cargo.toml").write_text(content)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=reference,
                   timeout=180, capture_output=True, check=True)
    shutil.copyfile(reference / "Cargo.lock", root / "Cargo.lock")
    initial = oracle(reference, SOURCE)
    changed = oracle(reference, EDITED)
    expected = Counter(Finding(NAME, "main.rs", line, column, level)
                       for line, column, level in [(6, 16, "warning"), (7, 29, "warning"),
                                                   (8, 22, "warning"), (9, 40, "warning"),
                                                   (17, 41, "error")])
    require("captured and explicit operands", expected, locations(initial))
    require("switch to Display", Counter(), locations(changed))
    # Cargo metadata can restore cached dependency artifacts. Keep these
    # separate from both the compiler control and the inspected checkout.
    output = base / "metadata"
    os.environ["CARGO_TARGET_DIR"] = str(output)
    started = time.time_ns()
    for compat in (False, True):
        first = check(root, SOURCE, {NAME}, initial, messages=True, clippy=compat)
        second = check(root, EDITED, {NAME}, changed, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
    check_output(root, output, started)
    for marker in output.rglob("invoked.timestamp"):
        if marker.stat().st_mtime_ns >= started:
            raise ValueError(("unexpected build script execution", marker))
    print("Five path and OS string diagnostics matched across versions, forwarding and reversal.")
