"""Reachability, lint levels and Cargo declarations for cfg name diagnostics."""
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

BINARY = Path("target/release/whippy").resolve()
SOURCE = Path("corpus/cfg-names/main.rs")
LINT = "unexpected_cfgs"
DECLARED = "cfg(configured,declared_too)"
EXPECTED = Counter(
    Finding(LINT, "main.rs", line, col, "warning") for line, col in [
        (2, 7), (4, 12), (6, 15), (6, 27), (10, 7), (14, 11), (17, 7),
        (41, 11), (43, 16), (43, 29), (49, 7),
    ]
)
EXPECTED[Finding(LINT, "main.rs", 36, 11, "error")] += 1


def oracles(declaration, expected):
    flags = (declaration, 'cfg(feature, values("enabled"))', "cfg(test)")
    for compiler in (True, False):
        actual = reference_levels(SOURCE, compiler_only=compiler, check_cfg=flags)
        require("rustc" if compiler else "clippy-driver", expected,
                Counter(Finding(s.lint, s.path, s.line, s.column, level) for s, level in actual))


def scan(root, expected):
    result = subprocess.run([BINARY, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    require("cfg", expected, parse_whippy(result.returncode, result.stdout))
    return json.loads(result.stdout)


def verify(directory):
    root = directory / "scan"
    root.mkdir()
    shutil.copyfile(SOURCE, root / "main.rs")
    manifest = root / "Cargo.toml"
    original = (
        '[workspace]\n[workspace.lints.rust]\nunexpected_cfgs={level="warn",'
        f'check-cfg=["{DECLARED}"]}}\n[package]\nname="cfgs"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="cfgs"\npath="main.rs"\n[features]\nenabled=[]\n[lints]\nworkspace=true\n'
    )
    manifest.write_text(original)
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="cfgs"\nversion="0.1.0"\n')
    oracles(DECLARED, EXPECTED)
    declaration = "cfg(configured,declared_too,typo)"
    edited = original.replace(DECLARED, declaration)
    changed = EXPECTED.copy()
    del changed[Finding(LINT, "main.rs", 2, 7, "warning")]
    oracles(declaration, changed)
    cold = scan(root, EXPECTED)
    manifest.write_text(edited)
    fresh = scan(root, changed)
    compare_served(BINARY, root, directory / "cache", manifest,
                   [(original, cold), (edited, fresh), (original, cold)])
    manifest.write_text(original.replace(DECLARED, "opaque"))
    unsupported = scan(root, Counter())
    if not any(g["kind"] == "cfg_declaration" for g in unsupported["configuration_gaps"]):
        raise ValueError("unrecognized check-cfg declaration silently ignored")
    manifest.write_text(original)
    (root / "build.rs").write_text(
        'fn main() -> std::io::Result<()> { std::fs::write("ran", b"unexpected") }\n')
    dynamic = scan(root, Counter())
    if not any(g["kind"] == "cfg_build_script" for g in dynamic["configuration_gaps"]):
        raise ValueError("missing build script gap")
    if (root / "target").exists() or (root / "ran").exists():
        raise ValueError("an inspected target was built or run")
    print("cfg names matched both drivers at 12 and 11 sites, served edits and both gaps")


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
