from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from rule_controls import Finding, check, edits, locations, package, require

NAMES = ["unreachable_code", "unused_mut", "irrefutable_let_patterns", "unused_comparisons", "for_loops_over_fallibles"]
SOURCE = r'''#![allow(dead_code, clippy::all)]
#![warn(unreachable_code, unused_mut, irrefutable_let_patterns, unused_comparisons, for_loops_over_fallibles)]
fn positives(x: u8, maybe: Option<u8>, values: Vec<u8>) {
    return;
    let _after_exit = ();
}
fn mutation() { let mut value = 1; let _ = value; }
fn irrefutable(value: u8) { if let bound = value { let _ = bound; } }
fn comparison(value: u8) { let _ = value >= 0; }
fn fallible() { let maybe = Some(1); for value in maybe { let _ = value; } }
fn negatives(x: u8, maybe: Option<u8>, values: Vec<u8>) {
    let mut changed = 1;
    changed += 1;
    if let Some(value) = maybe { let _ = value; }
    let _ = x < 10;
    for value in values { let _ = value; }
}
#[allow(unused_mut)] fn allowed() { let mut value = 1; let _ = value; }
#[deny(unused_mut)] fn denied() { let mut value = 1; let _ = value; }
#[allow(unreachable_code)] fn allowed_unreachable() { return; let _ = (); }
#[deny(unreachable_code)] fn denied_unreachable() { return; let _ = (); }
#[allow(irrefutable_let_patterns)] fn allowed_pattern(value: u8) { if let bound = value { let _ = bound; } }
#[deny(irrefutable_let_patterns)] fn denied_pattern(value: u8) { if let bound = value { let _ = bound; } }
#[allow(unused_comparisons)] fn allowed_comparison(value: u8) { let _ = value >= 0; }
#[deny(unused_comparisons)] fn denied_comparison(value: u8) { let _ = value >= 0; }
#[allow(for_loops_over_fallibles)] fn allowed_loop(value: Option<u8>) { for item in value { let _ = item; } }
#[deny(for_loops_over_fallibles)] fn denied_loop(value: Option<u8>) { for item in value { let _ = item; } }
fn main() {}
'''


def driver(directory, text, command):
    source = directory / "main.rs"
    source.write_text(text)
    process = subprocess.run(
        [command, "--edition=2024", "--emit=metadata", "--error-format=json", "--out-dir", str(directory), str(source)],
        capture_output=True, timeout=180, env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        code = message.get("code")
        if code and code.get("code") in NAMES:
            primary = [span for span in message["spans"] if span["is_primary"]]
            if len(primary) != 1:
                raise ValueError((command, message))
            span = primary[0]
            findings[(Finding(code["code"], "main.rs", span["line_start"], span["column_start"], message["level"]), message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError((command, message))
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError((command, "exit", process.returncode, findings))
    return findings

with tempfile.TemporaryDirectory(dir="scratch") as temp:
    directory = Path(temp).resolve()
    changed = SOURCE.replace("    return;\n    let _after_exit = ();", "    let _after_exit = ();")
    changed = changed.replace("let mut value = 1; let _ = value;", "let value = 1; let _ = value;", 1)
    changed = changed.replace("fn irrefutable(value: u8) { if let bound = value { let _ = bound; } }", "fn irrefutable(value: u8) { let _ = value; }")
    changed = changed.replace("value >= 0", "value < 10")
    changed = changed.replace("for value in maybe", "if let Some(value) = maybe")
    controls = []
    for text in (SOURCE, changed):
        rustc_result = driver(directory, text, "rustc")
        clippy_result = driver(directory, text, "clippy-driver")
        require("rustc and clippy-driver original controls", rustc_result, clippy_result)
        controls.append((text, rustc_result))
    root = package(directory)
    reports = [(text, check(root, text, NAMES, want)) for text, want in controls]
    edits(root, reports[0], reports[1])
    print("five built-ins matched in both drivers, including a denied unused_mut control and a quiet edited negative")
