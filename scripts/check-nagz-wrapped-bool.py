"""Verify wrapped boolean guard starts against the pinned nagz binary."""
import argparse
from collections import Counter
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require
from rule_controls import BINARY

LINT = "clippy::needless_bool"
FIXTURE = Path("corpus/black-box/wrapped-boolean.rs")

def selected(findings):
    return Counter({site: count for site, count in findings.items() if site.lint == LINT})

def verify(nagz):
    check_binary(nagz)
    source = FIXTURE.read_text()
    with TemporaryDirectory(dir="scratch") as temporary:
        root = Path(temporary).resolve()
        (root / "src").mkdir()
        (root / "src/lib.rs").write_text(source)
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="wrapped_bool"\nversion="0.1.0"\n')
        env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
        for level, severity, status in (("warn", "warning", 0), ("deny", "error", 1)):
            (root / "Cargo.toml").write_text(
                '[workspace]\n[package]\nname="wrapped_bool"\nversion="0.1.0"\nedition="2024"\n'
                f'[lints.clippy]\nneedless_bool="{level}"\nneedless_return="allow"\n')
            expected = Counter(Finding(LINT, "src/lib.rs", line, 5, severity) for line in (3, 8, 13))
            reference = subprocess.run([nagz, "--threads", "1"], cwd=root, env=env,
                                       capture_output=True, text=True, timeout=30)
            pinned = parse_nagz(reference.returncode, reference.stdout, reference.stderr)
            require((level, "nagz"), expected, selected(pinned))
            scan = subprocess.run([BINARY, ".", "--compat=nagz", "--message-format=json"],
                                  cwd=root, env=env, capture_output=True, timeout=180)
            observed = parse_whippy(scan.returncode, scan.stdout, profile=True)
            require((level, "Whippy"), expected, selected(observed))
            if scan.returncode != status or reference.returncode != status:
                raise ValueError((level, "exit status", reference.returncode, scan.returncode))
        if (root / "target").exists():
            raise ValueError("unexpected build output")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    args = parser.parse_args()
    verify(args.nagz.resolve())
    print("The nagz profile matched all three wrapped guards at warn and deny.")
