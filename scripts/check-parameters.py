"""Check simple parameters against both drivers and compare live edits with clean scans."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from nagz_differential import Finding, parse_whippy, require

SOURCE = Path("corpus/parameters/main.rs")
BINARY = Path("target/release/whippy").resolve()
PARAM = "unused_variables"
EXPECT = "unfulfilled_lint_expectations"
EXPECTED = Counter(
    Finding(PARAM, "main.rs", line, col, "warning" if line < 19 else "error")
    for line, col in [(3, 11), (4, 8), (5, 16), (6, 10), (7, 11), (19, 11), (21, 14)]
)
EXPECTED[Finding(EXPECT, "main.rs", 24, 10, "warning")] += 1


def check_oracles():
    for compiler in (True, False):
        observed = Counter(Finding(s.lint, s.path, s.line, s.column, level)
                           for s, level in reference_levels(SOURCE, compiler_only=compiler))
        require("rustc" if compiler else "clippy-driver", EXPECTED, observed)


def run(root, expected, binary=BINARY):
    result = subprocess.run([binary, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    actual = parse_whippy(result.returncode, result.stdout)
    require("parameters", expected, Counter({s: n for s, n in actual.items()
                                            if s.lint in (PARAM, EXPECT)}))
    return json.loads(result.stdout)


def verify(directory):
    root = directory / "scan"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="parameters"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="parameters"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="parameters"\nversion="0.1.0"\n')
    source = root / "main.rs"
    original = SOURCE.read_text()
    source.write_text(original)
    cold = run(root, EXPECTED)
    if any(g["kind"] == "unchecked_expectation" for g in cold["configuration_gaps"]):
        raise ValueError("expected both parameter expectations to be checked")
    edited = original.replace("{ right }", "{ left  }")
    if edited == original or len(edited) != len(original):
        raise ValueError("missing equal-length mutation")
    source.write_text(edited)
    changed = EXPECTED.copy()
    del changed[Finding(PARAM, "main.rs", 6, 10, "warning")]
    changed[Finding(PARAM, "main.rs", 6, 20, "warning")] += 1
    fresh = run(root, changed)
    compare_served(BINARY, root, directory / "cache", source,
                   [(original, cold), (original, cold), (edited, fresh), (original, cold)])

    # Without a worker no name may be assumed to bind a local.
    standalone = Path(shutil.copy2(BINARY, directory / "whippy"))
    missing = run(root, Counter(), standalone)
    gaps = {g["kind"] for g in missing["configuration_gaps"]}
    if not {"worker_missing", "unchecked_expectation"} <= gaps:
        raise ValueError(("missing evidence", gaps))
    source.write_text('fn opaque(value: u8) { unknown!(); }\nfn main() {}\n')
    opaque = run(root, Counter())
    if not any(g["kind"] == "unanswered" for g in opaque["configuration_gaps"]):
        raise ValueError(("missing macro gap", opaque["configuration_gaps"]))
    if (root / "target").exists():
        raise ValueError("inspected package was built")
    print("parameters matched both drivers, four served requests, missing worker and unknown macro")


check_oracles()
with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
