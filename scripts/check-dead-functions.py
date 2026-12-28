"""Single-file private functions, callbacks and conservative reachability."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels
from nagz_differential import Finding, parse_whippy, require

BINARY = Path("target/release/whippy").resolve()
SOURCE = Path("corpus/dead-functions/main.rs")
LINT = "dead_code"
EXPECTED = Counter(
    Finding(LINT, "main.rs", line, col, "warning")
    for line, col in [(2, 4), (3, 11), (6, 4), (7, 23), (8, 4)]
)
EXPECTED[Finding(LINT, "main.rs", 14, 4, "error")] += 1


def scan(root, expected):
    result = subprocess.run([BINARY, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    require("functions", expected, parse_whippy(result.returncode, result.stdout))
    return json.loads(result.stdout)


def verify(directory):
    for compiler in (True, False):
        actual = reference_levels(SOURCE, compiler_only=compiler)
        require("rustc" if compiler else "clippy-driver", EXPECTED,
                Counter(Finding(s.lint, s.path, s.line, s.column, level) for s, level in actual))
    root = directory / "scan"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="functions"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="functions"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="functions"\nversion="0.1.0"\n')
    source = root / "main.rs"
    original = SOURCE.read_text()
    source.write_text(original)
    cold = scan(root, EXPECTED)
    if any(g["kind"] == "unchecked_expectation" for g in cold["configuration_gaps"]):
        raise ValueError("dead_code expectation not checked")
    edited = original.replace("    called();", "    hidden();")
    if original == edited or len(original) != len(edited):
        raise ValueError("missing equal-length edit")
    source.write_text(edited)
    changed = EXPECTED.copy()
    del changed[Finding(LINT, "main.rs", 2, 4, "warning")]
    changed[Finding(LINT, "main.rs", 4, 4, "warning")] += 1
    fresh = scan(root, changed)
    compare_served(BINARY, root, directory / "cache", source,
                   [(original, cold), (edited, fresh), (original, cold)])

    # A name absent from this source can still be called in another module.
    (root / "child.rs").write_text("pub fn invoke() { super::hidden(); }\n")
    source.write_text("mod child; fn hidden() {} fn main() { child::invoke(); }\n")
    scan(root, Counter())
    for invocation in ["unknown!()", "include!(\"commands.in\")"]:
        source.write_text(f"fn hidden() {{}} fn main() {{ {invocation}; }}\n")
        scan(root, Counter())
    source.write_text('macro_rules! println { () => { hidden() } }\n'
                      'fn hidden() {} fn main() { println!(); }\n')
    scan(root, Counter())
    if (root / "target").exists():
        raise ValueError("inspected package was built")
    print("six private function sites matched both drivers, served edits and four boundary cases")


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
