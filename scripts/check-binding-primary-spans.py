"""Compare full primary ranges for written single-character binding groups."""

from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from rule_controls import BINARY, package, require

LINT = "clippy::many_single_char_names"
SOURCE = """#![warn(clippy::many_single_char_names)]
#![allow(unused_variables, dead_code)]
fn flat(a: u8, b: u8, c: u8, d: u8, e: u8) {}
fn nested(a: u8, b: u8, c: u8, d: u8) {
    {
        let a = 1_u8;
        let e = 2_u8;
    }
}
fn quiet(a: u8, b: u8, c: u8, d: u8) {
    let a = 1_u8;
}
fn main() {}
"""


def oracle(folder, text):
    source = folder / "main.rs"
    source.write_text(text)
    process = subprocess.run(["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
                              "--out-dir", folder, source], capture_output=True, timeout=180, check=True)
    return Counter(
        tuple((Path(span["file_name"]).name, span["line_start"], span["column_start"],
               span["line_end"], span["column_end"])
              for span in row["spans"] if span["is_primary"])
        for row in map(json.loads, process.stderr.splitlines())
        if (row.get("code") or {}).get("code") == LINT and row["level"] == "warning"
    )


def scan(root):
    result = subprocess.run([BINARY, root, "--compat=clippy", "--message-format=json"],
                            env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR=""),
                            capture_output=True, timeout=180, check=True)
    return json.loads(result.stdout)


def sequences(findings):
    return Counter(tuple((span["path"], span["line"], span["column"], span["end_line"],
                          span["end_column"]) for span in row.get("primary_spans", ()))
                   for row in findings)


def warnings(report):
    return [row for row in report["diagnostics"] if row["code"] == LINT]


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    expected = oracle(folder, SOURCE)
    require("flat and shadowed scope span counts", Counter({(3, 5): 1, (4, 5): 1}),
            Counter((group[0][1], len(group)) for group in expected.elements()))
    root = package(folder)
    source = root / "main.rs"
    source.write_text(SOURCE)
    original = scan(root)
    findings = warnings(original)
    require("first primary locations",
            Counter((group[0][1], group[0][2], "warning", "control", "normal")
                    for group in expected.elements()),
            Counter((row["line"], row["column"], row["severity"], row["target"], row["mode"])
                    for row in findings))
    require("exact ordered primary span sequences", expected, sequences(findings))
    edited = SOURCE.replace("let e = 2_u8;", "let another = 2_u8;")
    source.write_text(edited)
    edited_report = scan(root)
    expected_edited = oracle(folder, edited)
    require("edited primary span sequences", expected_edited, sequences(warnings(edited_report)))
    require("only flat group after edit", 1, expected_edited.total())
    compare_served(BINARY, root, folder / "served-cache", source,
                   [(SOURCE, original), (edited, edited_report), (SOURCE, original)], clippy=True)
    if (root / "target").exists():
        raise ValueError("unexpected inspected build output")
    print("Exact binding primary sequences and served edit reversal match.")
