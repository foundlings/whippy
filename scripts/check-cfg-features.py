"""Verify reached feature values against both drivers and manifest-only edits."""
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
SOURCE = Path("corpus/cfg-features/main.rs")
LINT = "unexpected_cfgs"
ORIGINAL = Counter(Finding(LINT, "main.rs", line, col, "warning") for line, col in (
    (4, 7), (6, 7), (8, 11), (8, 28), (10, 16), (27, 42)))
ORIGINAL[Finding(LINT, "main.rs", 24, 36, "error")] += 1
EXTENDED = Counter({s: n for s, n in ORIGINAL.items() if (s.line, s.column) not in {
    (4, 7), (8, 11), (10, 16)}})


def exercise(root, expected, *, new=False, extra=None):
    features = ["defined", "new"] if new else ["defined"]
    flags = ["cfg(test)", "cfg(feature, values(" + ",".join(map(json.dumps, features)) + "))"]
    if extra:
        flags.append(extra)
    for compiler in (True, False):
        actual = reference_levels(SOURCE, compiler_only=compiler, check_cfg=flags)
        require("rustc" if compiler else "clippy-driver", expected,
                Counter(Finding(s.lint, s.path, s.line, s.column, level) for s, level in actual))
    text = ('[workspace]\n[package]\nname="vocab"\nversion="0.1.0"\nedition="2024"\n'
            '[[bin]]\nname="vocab"\npath="main.rs"\n[features]\n'
            + ''.join(f'{feature}=[]\n' for feature in features))
    if extra:
        text += ('[lints.rust]\nunexpected_cfgs={level="warn",check-cfg=['
                 + json.dumps(extra) + ']}\n')
    (root / "Cargo.toml").write_text(text)
    run = subprocess.run([BINARY, root, "--message-format=json"], capture_output=True,
                         timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    require("Whippy", expected, parse_whippy(run.returncode, run.stdout))
    result = json.loads(run.stdout)
    if any(g["kind"] in {"cfg_declaration", "cfg_build_script"} for g in result["configuration_gaps"]):
        raise ValueError("expected a known Cargo feature vocabulary")
    return text, result


def verify(directory):
    root = directory / "scan"
    root.mkdir()
    shutil.copyfile(SOURCE, root / "main.rs")
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="vocab"\nversion="0.1.0"\n')
    base = exercise(root, ORIGINAL)
    edited = exercise(root, EXTENDED, new=True)
    extension = exercise(root, EXTENDED, extra='cfg(feature, values("new"))')
    unbounded = exercise(root, Counter(), extra="cfg(feature, values(any()))")
    bare = ORIGINAL.copy()
    del bare[Finding(LINT, "main.rs", 6, 7, "warning")]
    exercise(root, bare, extra="cfg(feature, values(none()))")
    exercise(root, bare, extra="cfg(feature)")
    exercise(root, ORIGINAL, extra="cfg(any())")
    compare_served(BINARY, root, directory / "cache", root / "Cargo.toml",
                   [base, edited, extension, unbounded, base])
    if (root / "target").exists():
        raise ValueError("inspected project was built")
    print("cfg feature values matched both drivers across seven policies and five served scans")


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    verify(Path(folder).resolve())
