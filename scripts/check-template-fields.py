"""Compare expanded record shorthand with Clippy and check cached arm changes."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from live import reference_levels

source = Path("corpus/typed/template_fields.rs")
lint = "clippy::redundant_field_names"
driver = Counter((s.line, s.column, level)
                 for s, level in reference_levels(source, invocation_sites=False) if s.lint == lint)
original = Counter({(10, 28, "warning"): 2, (11, 30, "error"): 1})
if driver != original:
    raise ValueError(("Clippy template field controls changed", driver))


def scan(root, cache, expected, *, warm=False):
    result = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                            capture_output=True, timeout=150,
                            env=dict(os.environ, WHIPPY_CACHE_DIR=str(cache),
                                     CARGO_NET_OFFLINE="true", WHIPPY_TRACE="1"))
    report = json.loads(result.stdout)
    observed = Counter((d["line"], d["column"], d["severity"]) for d in report["diagnostics"]
                       if d["code"] in (lint, "unfulfilled_lint_expectations"))
    if observed != expected:
        raise ValueError(("missing", expected - observed, "extra", observed - expected))
    status = {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]
    if result.returncode != status or (b"semantic cache hit" in result.stderr) != warm:
        raise ValueError((result.returncode, status, warm, result.stderr[-350:]))
    return report


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory).resolve()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="record_probe"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="record_probe"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname = "record_probe"\nversion = "0.1.0"\n')
    cache = root / "cache"
    path = root / "main.rs"
    path.write_text(source.read_text())
    cold = scan(root, cache, driver)
    if cold != scan(root, cache, driver, warm=True):
        raise ValueError("warm observations changed")
    if cold["expansion"]["cannot_reach_a_rule"] < 1:
        raise ValueError(("unrelated macro was expanded", cold["expansion"]))
    path.write_text(path.read_text().replace("create!(plain)", "create!(raw)", 1))
    edited = Counter({(10, 28, "warning"): 1, (11, 30, "warning"): 1, (11, 30, "error"): 1})
    if scan(root, cache, edited) != scan(root, "", edited):
        raise ValueError("editing the selected macro arm reused stale evidence")
    for program in [
        "#![allow(clippy::redundant_field_names)]\n" + source.read_text().replace(
            "#![warn(clippy::redundant_field_names)]", "").replace(
            "#[deny(clippy::redundant_field_names)]", ""),
        "macro_rules! sum { ($e:expr) => { $e + 1 } } fn main() { let _ = sum!(3); }",
    ]:
        path.write_text(program)
        report = scan(root, "", Counter())
        if any(report["expansion"].values()):
            raise ValueError(("unexpected expansion requests", report["expansion"]))
    print("template field names", driver.total(), "matched, pruning and edited cache checked")
