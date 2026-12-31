"""Compare written public async trait methods with pinned rustc and Whippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from nagz_differential import Finding, parse_whippy, require

SOURCE = Path("corpus/typed/async_fn_in_trait.rs")
BINARY = Path("target/release/whippy").resolve()
LINT = "async_fn_in_trait"


def expected(source, level):
    findings = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if "// expect" not in line:
            continue
        column = line.index("async") + 1
        findings[Finding(LINT, "main.rs", line_number, column, level)] += 1
    return findings


def rustc(directory, text):
    path = directory / "main.rs"
    path.write_text(text)
    with tempfile.TemporaryDirectory(dir="scratch") as output:
        run = subprocess.run(
            ["rustc", "--edition=2024", "--crate-type=lib", "--emit=metadata",
             "--error-format=json", "--out-dir", output, path],
            capture_output=True, text=True, timeout=180,
        )
    if run.returncode not in (0, 1):
        raise ValueError(run.stderr)
    observed = Counter()
    for raw in run.stderr.splitlines():
        message = json.loads(raw)
        code = (message.get("code") or {}).get("code")
        if message["level"] in ("warning", "error") and code != LINT:
            if not code and (message["message"].startswith("aborting due to ") or message["message"].endswith("warnings emitted")):
                continue
            raise ValueError(message["message"])
        if code != LINT:
            continue
        span, = (entry for entry in message["spans"] if entry["is_primary"])
        observed[Finding(LINT, "main.rs", span["line_start"], span["column_start"],
                         message["level"])] += 1
    return observed


def scan(root, text, findings, *, clippy=False):
    (root / "main.rs").write_text(text)
    command = [BINARY, root, "--message-format=json"]
    if clippy:
        command.append("--compat=clippy")
    run = subprocess.run(
        command, capture_output=True, timeout=180,
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
    )
    require("Whippy Clippy profile" if clippy else "Whippy native profile", findings,
            parse_whippy(run.returncode, run.stdout, profile=clippy))
    return json.loads(run.stdout)


def verify(directory):
    root = directory / "sample"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="asynctrait"\nversion="0.1.0"\nedition="2024"\n'
        '[lib]\npath="main.rs"\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname="asynctrait"\nversion="0.1.0"\n')
    original = SOURCE.read_text()
    warnings = expected(original, "warning")
    pinned = Counter(Finding(site.lint, "main.rs", site.line, site.column, level)
                     for site, level in reference_levels(SOURCE, compiler_only=True))
    require("pinned rustc original sites", warnings, pinned)
    require("pinned rustc warn control", warnings, rustc(directory, original))
    clean = scan(root, original, warnings)
    clean_clippy = scan(root, original, warnings, clippy=True)

    denied = original.replace("#![warn(async_fn_in_trait)]", "#![deny(async_fn_in_trait)]")
    errors = expected(denied, "error")
    require("pinned rustc deny control", errors, rustc(directory, denied))
    scan(root, denied, errors)
    scan(root, denied, errors, clippy=True)

    edited = original.replace("async fn provided(&self) {} // expect", "fn provided(&self) {}", 1)
    edited_findings = expected(edited, "warning")
    require("pinned rustc edited control", edited_findings, rustc(directory, edited))
    edited_report = scan(root, edited, edited_findings)
    edited_clippy = scan(root, edited, edited_findings, clippy=True)
    compare_served(BINARY, root, directory / "cache", root / "main.rs",
                   [(original, clean), (edited, edited_report), (original, clean)])
    compare_served(BINARY, root, directory / "clippy-cache", root / "main.rs",
                   [(original, clean_clippy), (edited, edited_clippy), (original, clean_clippy)],
                   profile="clippy")
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts in inspected fixture")
    print("public async trait controls matched pinned rustc, deny, and served reversal")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        verify(Path(folder).resolve())
