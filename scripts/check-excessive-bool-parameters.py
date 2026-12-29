"""Measure original free-function Boolean thresholds against the pinned drivers."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import check_binary, parse_nagz

LINT = "clippy::fn_params_excessive_bools"
SOURCE = """#![allow(dead_code, unused_variables)]
#![warn(clippy::fn_params_excessive_bools)]

type Flag = bool;
struct BoolLike;

fn boundary(a: bool, b: bool, c: bool) {}
fn direct(a: bool, b: bool, c: bool, d: bool) {}
fn alias(a: bool, b: bool, c: bool, d: Flag) {}
fn nominal(a: bool, b: bool, c: bool, d: BoolLike) {}
fn referenced(a: bool, b: bool, c: bool, d: &bool) {}

#[deny(clippy::fn_params_excessive_bools)]
fn denied(a: bool, b: bool, c: bool, d: bool, e: bool) {}

#[allow(clippy::fn_params_excessive_bools)]
fn suppressed(a: bool, b: bool, c: bool, d: bool, e: bool) {}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", nargs="?", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    binary = args.whippy.resolve()
    nagz = args.nagz.resolve() if args.nagz else None
    if nagz is not None:
        check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        (root / "src").mkdir()
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
            '[lints.clippy]\nfn_params_excessive_bools="warn"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
        edits = []
        changed = SOURCE.replace("d: bool) {}", "d: &bool) {}")
        for setting, source in (
            (None, SOURCE), (4, SOURCE), (0, SOURCE),
            (None, changed),
        ):
            (root / "src/lib.rs").write_text(source)
            config = root / "clippy.toml"
            if setting is None:
                config.unlink(missing_ok=True)
            else:
                config.write_text(f"max-fn-params-bools = {setting}\n")
            cargo = subprocess.run(
                ["cargo", "clippy", "--offline", "--locked", "--lib", "--message-format=json"],
                cwd=root, env=env, text=True, capture_output=True, timeout=90)
            found = []
            for record in map(json.loads, cargo.stdout.splitlines()):
                message = record.get("message") if record["reason"] == "compiler-message" else None
                if message and (message["code"] or {}).get("code") == LINT:
                    found.extend((span["line_start"], span["column_start"], message["level"], message["message"])
                                 for span in message["spans"] if span["is_primary"])
            original = source == SOURCE
            warning_lines = {0: (7, 8, 9, 10, 11), 4: (), None: (8,)}
            wanted = [(line, 1, "warning", 1) for line in warning_lines[setting] if original]
            wanted.append((14, 1, "error", 1))
            cargo_locations = sorted((line, column, level, 1) for line, column, level, _ in found)
            if cargo.returncode != 101 or sorted(wanted) != cargo_locations:
                raise ValueError((setting, original, wanted, cargo_locations))
            if nagz is not None:
                alternate = subprocess.run([nagz, "--threads", "1"], cwd=root, env=env,
                                           text=True, capture_output=True, timeout=90)
                nagz_found = sorted((site.line, site.column, site.level, count)
                                    for site, count in parse_nagz(alternate.returncode, alternate.stdout,
                                                                  alternate.stderr).items()
                                    if site.lint == LINT)
                if alternate.returncode != 1 or sorted(wanted) != nagz_found:
                    raise ValueError((setting, original, wanted, nagz_found))
            threshold = 3 if setting is None else setting
            expected = sorted((line, column, level, f"more than {threshold} bools in function parameters")
                              for line, column, level, _ in wanted)
            if sorted(found) != expected:
                raise ValueError((setting, expected, found))
            profiles = ("clippy", "nagz") if nagz else ("clippy",)
            for profile in profiles:
                checked = subprocess.run(
                    [binary, root, f"--compat={profile}", "--message-format=json"], cwd=root,
                    env=dict(env, WHIPPY_CACHE_DIR=""), capture_output=True, timeout=90)
                report = json.loads(checked.stdout)
                actual = sorted((d["line"], d["column"], d["severity"], d["message"])
                                for d in report["diagnostics"] if d["code"] == LINT)
                if actual != expected or checked.returncode != 1:
                    raise ValueError((setting, original, profile, expected, actual, checked.returncode))
                if setting is None and profile == "clippy":
                    edits.append((source, report))
        compare_served(binary, root, root / "served-cache", root / "src/lib.rs",
                       [*edits, edits[0]], clippy=True)
    print("Boolean parameter thresholds, lint levels and served reversal matched.")



if __name__ == "__main__":
    main()
