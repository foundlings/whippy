"""Compare if-then-some diagnostics, levels, spans and served reversals."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::if_then_some_else_none"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::if_then_some_else_none)]

fn direct(flag: bool, count: usize) -> Option<usize> {
    if flag { Some(count) } else { None }
}
fn side_effect(flag: bool, count: &mut usize) -> Option<usize> {
    if flag { *count += 1; Some(*count) } else { None }
}
fn chain(first: bool, second: bool) -> Option<usize> {
    if first { Some(1) } else if second { Some(2) } else { None }
}
fn early(flag: bool, possible: Option<usize>) -> Option<usize> {
    if flag { Some(possible?) } else { None }
}
fn other_branch_effect(flag: bool) -> Option<usize> {
    if flag { Some(1) } else { eprintln!("remaining"); None }
}
const fn frozen(flag: bool) -> Option<usize> {
    if flag { Some(1) } else { None }
}
mod custom {
    enum Payload { Some(u8), None }
    use Payload::{None, Some};
    fn direct(flag: bool) -> Payload {
        if flag { Some(1) } else { None }
    }
}

#[clippy::msrv = "1.49"]
fn old(flag: bool) -> Option<usize> {
    if flag { Some(1) } else { None }
}
async fn value() -> usize { 1 }
async fn pending(flag: bool) -> Option<usize> {
    if flag { Some(value().await) } else { None }
}

fn main() {}
'''
EXPECTED_SPANS = Counter({(5, 5, 5, 42, "warning"): 1,
                          (8, 5, 8, 56, "warning"): 1})


def full_spans(directory, text, level):
    source = directory / "main.rs"
    source.write_text(text.replace("#![warn(", f"#![{level}(", 1))
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, source], capture_output=True, timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
    spans = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message["code"]
        if code and code["code"] == LINT:
            primary, = [span for span in message["spans"] if span["is_primary"]]
            spans[(primary["line_start"], primary["column_start"],
                   primary["line_end"], primary["column_end"], message["level"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    return spans


with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        pinned = driver(folder, text, {LINT})
        diagnostic_level = "error" if level == "deny" else "warning"
        expected_spans = Counter({(5, 5, 5, 42, diagnostic_level): 1,
                                  (8, 5, 8, 56, diagnostic_level): 1})
        require("pinned full primary spans", expected_spans,
                full_spans(folder, SOURCE, level))
        require("pinned locations", Counter({("clippy::if_then_some_else_none", "main.rs", 5, 5, diagnostic_level): 1,
                                                ("clippy::if_then_some_else_none", "main.rs", 8, 5, diagnostic_level): 1}),
                locations(pinned))
        for clippy in (False, True):
            check(root, text, {LINT}, pinned, clippy=clippy)

    allowed = SOURCE.replace("#![warn(", "#![allow(", 1)
    suppressed = driver(folder, allowed, {LINT})
    require("allow removes diagnostics", Counter(), full_spans(folder, allowed, "allow"))
    for clippy in (False, True):
        check(root, allowed, {LINT}, suppressed, clippy=clippy)

    changed = SOURCE.replace("if flag { Some(count) } else { None }",
                             "if flag { Some(count) } else { Some(count) }")
    states = []
    for text in (SOURCE, changed, SOURCE):
        expected = driver(folder, text, {LINT})
        states.append((text, expected))
    for clippy in (False, True):
        edits(root, *states, clippy=clippy)
print("If-then-some diagnostics, spans, levels and served reversals matched.")
