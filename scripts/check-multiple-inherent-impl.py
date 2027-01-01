"""Compare written multiple inherent impl diagnostics with pinned Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require

LINT = "clippy::multiple_inherent_impl"
BINARY = Path("target/release/whippy").resolve()
REFERENCE = Path("scratch/clippy-f000020be5b8b2c7531889d6ddf3d0807440dff1/ui")
FIXTURES = (("impl.rs", [], 10), ("multiple_inherent_impl_cfg.rs", [], 2),
            ("multiple_inherent_impl_cfg.rs", ["--cfg", "test"], 5))


def driver(folder, name, source, options):
    path = folder / name
    path.write_text(source)
    run = subprocess.run(
        ["clippy-driver", *options, "--edition=2024", "--emit=metadata",
         "--error-format=json", "--out-dir", folder, path],
        capture_output=True, timeout=180, env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)))
    found = Counter()
    messages = Counter()
    ordered = []
    for raw in run.stderr.splitlines():
        message = json.loads(raw)
        code = (message.get("code") or {}).get("code")
        if code != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primaries = [span for span in message["spans"] if span["is_primary"]]
        primary, = primaries
        site = Finding(LINT, name, primary["line_start"], primary["column_start"], message["level"])
        found[site] += 1
        messages[message["message"]] += 1
        ordered.append((site, primary["line_end"], primary["column_end"], message["message"],
                        bool(message.get("children"))))
    expected_count = 10 if name == "impl.rs" else (5 if options else 2)
    if len(ordered) != expected_count:
        raise ValueError((name, options, ordered))
    if any(span.get("suggested_replacement") is not None for raw in run.stderr.splitlines()
           for span in json.loads(raw).get("spans", [])):
        raise ValueError(("unexpected machine edit", ordered))
    return found, messages, ordered


def scan(root, name, source, expected, *, clippy=True):
    path = root / name
    path.write_text(source)
    command = [BINARY, root, "--message-format=json"]
    if clippy:
        command.append("--compat=clippy")
    run = subprocess.run(command, capture_output=True, timeout=180,
                         env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    parsed = parse_whippy(run.returncode, run.stdout, profile=clippy)
    require("Whippy diagnostics", expected, Counter(site for site in parsed if site.lint == LINT))
    return json.loads(run.stdout)


def verify(folder):
    clippy_impl = REFERENCE / "impl.rs"
    clippy_cfg = REFERENCE / "multiple_inherent_impl_cfg.rs"
    observations = []
    for filename, options, expected_count in FIXTURES:
        source_path = clippy_impl if filename == "impl.rs" else clippy_cfg
        source = source_path.read_text()
        observed, messages, ordered = driver(folder, filename, source, options)
        if len(observed) != expected_count or messages != Counter({"multiple implementations of this structure": expected_count}):
            raise ValueError((filename, options, observed, messages))
        observations.append((filename, source, options, observed, ordered))

    root = folder / "sample"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="multipleimpl"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="multipleimpl"\npath="main.rs"\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname="multipleimpl"\nversion="0.1.0"\n')
    for filename, source, options, expected, pinned_order in observations:
        if filename != "impl.rs" and not options:
            continue
        report = scan(root, "main.rs", source, expected)
        actual_order = [
            (row["line"], row["column"], row["primary_spans"][0]["end_line"],
             row["primary_spans"][0]["end_column"], row["severity"], row["message"])
            for row in report["diagnostics"] if row["code"] == LINT
        ]
        expected_order = [
            (site.line, site.column, end_line, end_column, site.level, message)
            for site, end_line, end_column, message, _ in pinned_order
        ]
        require("ordered full primary spans, levels and messages", expected_order, actual_order)
        if any(row.get("suggestions") for row in report["diagnostics"] if row["code"] == LINT):
            raise ValueError("Whippy exposed a fix for multiple_inherent_impl")
        if filename == "impl.rs":
            original = (source, report)
    source, clean = original
    edited = source.replace("fn first() {}", "fn first() { let _ = 1; }", 1)
    edited_expected, _, _ = driver(folder, "impl.rs", edited, [])
    edited_report = scan(root, "main.rs", edited, edited_expected)
    compare_served(BINARY, root, folder / "served-cache", root / "main.rs",
                   [(source, clean), (edited, edited_report), (source, clean)], profile="clippy")
    print("Pinned impl and cfg controls, exact messages and served reversal matched.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        verify(Path(directory).resolve())
