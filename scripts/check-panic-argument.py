"""Compare call argument diagnostics at their user-written macro invocations."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, edits, package, require

LINT = "clippy::diverging_sub_expression"
SOURCE = """#![deny(clippy::diverging_sub_expression)]
fn consume(_: u8) {}
fn other(_: &str) {}
fn a() { consume(panic!()); }
fn b() { other(panic!("stop")); }
fn c() { consume(todo!()); }
fn d() { consume(1); }
fn e() { let _later = || panic!(); }
fn deferred() { let _later = || Some(panic!()); }
fn initializer() { let _value = Some(panic!()); }
fn tail() -> Option<u8> { Some(panic!()) }
fn shadowed() {
    macro_rules! panic { () => { 7u8 } }
    consume(panic!());
}
fn main() {}
"""


def reference(folder, text):
    source = folder / "main.rs"
    source.write_text(text)
    result = subprocess.run(["clippy-driver", "--edition=2024", "--emit=metadata",
                             "--error-format=json", "--out-dir", folder, source],
                            capture_output=True, timeout=180)
    expected, spans = Counter(), Counter()
    for row in map(json.loads, result.stderr.splitlines()):
        if (row.get("code") or {}).get("code") != LINT:
            if row["level"] == "error" and row["spans"]:
                raise ValueError(row["message"])
            continue
        require("no driver suggestions", [], [
            s for child in row["children"] for s in child["spans"]
            if s.get("suggested_replacement") is not None
        ])
        span, = (s for s in row["spans"] if s["is_primary"])
        while span.get("expansion"):
            span = span["expansion"]["span"]
        require("written invocation", str(source), span["file_name"])
        site = Finding(LINT, "main.rs", span["line_start"], span["column_start"], row["level"])
        expected[site, row["message"]] += 1
        spans[site.line, site.column, span["line_end"], span["column_end"]] += 1
    require("driver status", 1 if expected else 0, result.returncode)
    return expected, spans


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for text, lines in [(SOURCE, (4, 5, 10)), (SOURCE.replace("deny(", "allow("), ())]:
            expected, spans = reference(folder, text)
            require("panic arguments", Counter(lines), Counter(s.line for s, _ in expected.elements()))
            report = check(root, text, {LINT}, expected, messages=True, clippy=True)
            rows = [r for r in report["diagnostics"] if r["code"] == LINT]
            require("primary spans", spans, Counter(
                (p["line"], p["column"], p["end_line"], p["end_column"])
                for row in rows for p in row["primary_spans"]))
            require("no suggestions", [], [s for r in rows for s in r.get("suggestions", [])])
            reports.append((text, report))
        edits(root, *reports, clippy=True)
