"""Compare original written syntax controls with rustc, Clippy and Whippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from rule_controls import Finding, check, locations, package, require

NAMES = ["unused_parens", "unused_braces", "unused_labels", "unused_doc_comments", "path_statements"]
SOURCE = r'''#![allow(dead_code)]
#![warn(unused_parens, unused_braces, unused_labels, unused_doc_comments, path_statements)]
fn positive(flag: bool) {
    if (flag) {}
    if { flag } {}
    let value = { 4 };
    'unused: loop { break; }
    /// attached to a statement
    let documented = 1;
    positive;
    let _ = value + documented;
}
#[allow(unused_parens, unused_braces, unused_labels, unused_doc_comments, path_statements)]
fn suppressed(flag: bool) {
    if (flag) {}
    if { flag } {}
    let _value = { 2 };
    'quiet: loop { break; }
    /// suppressed statement
    let _doc = 2;
    positive;
}
#[deny(unused_parens)]
fn escalated(flag: bool) { if (flag) {} }
fn negative(flag: bool) {
    if flag {}
    let _ = 3;
    'used: loop { break 'used; }
    let _ = positive;
}
fn main() {}
'''


def rustc_driver(directory, source, executable):
    path = directory / "main.rs"
    path.write_text(source)
    result = subprocess.run(
        [executable, "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", str(directory), str(path)], capture_output=True, timeout=180)
    findings = Counter()
    for line in result.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code and code["code"] in NAMES:
            primary = min((span for span in message["spans"] if span["is_primary"]),
                          key=lambda span: (span["line_start"], span["column_start"]))
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    return findings


def clippy_driver(directory, source):
    path = directory / "main.rs"
    path.write_text(source)
    result = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", str(directory), str(path)], capture_output=True, timeout=180)
    findings = Counter()
    for line in result.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code and code["code"] in NAMES:
            primary = min((span for span in message["spans"] if span["is_primary"]),
                          key=lambda span: (span["line_start"], span["column_start"]))
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
    return findings


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    rustc = rustc_driver(folder, SOURCE, "rustc")
    clippy = clippy_driver(folder, SOURCE)
    require("rustc and clippy original controls", locations(rustc), locations(clippy))
    check(root, SOURCE, NAMES, clippy)
