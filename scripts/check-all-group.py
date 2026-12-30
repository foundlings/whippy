"""Compare the aggregate Clippy selector with two independently pinned drivers."""
import argparse
import json
import os
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

PATH = "src/main.rs"
SOURCE = """pub fn circle() -> f32 { 3.14159 }
pub fn remainder(input: u32) -> u32 { input % 1 }
pub fn answer() -> u32 { return 9; }
pub fn selected(input: Option<u32>) -> u32 { input.unwrap() }
fn main() {}
"""
WHIPPY_ONLY_DEFAULT = """fn update() {}
fn accept(_: ()) {}
fn main() { accept(update()); }
"""
QUIET = (SOURCE.replace("3.14159", "3.0").replace("% 1", "% 3")
         .replace("return 9;", "9").replace(".unwrap()", ".unwrap_or(0)"))
OPTIONS = (
    (), ("-Aclippy::all",), ("-Wclippy::all",), ("-Dclippy::all",), ("-Fclippy::all",),
    ("-Aclippy::all", "-Wclippy::approx_constant"),
    ("-Aclippy::all", "-Wclippy::unwrap_used"),
)


def clippy(reference, source, options):
    file = reference / "main.rs"
    file.write_text(source)
    run = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", reference, *options, file],
        capture_output=True, text=True, timeout=90,
    )
    findings = Counter()
    for line in run.stderr.splitlines():
        row = json.loads(line)
        code = row.get("code")
        if not code:
            if row["level"] == "error" and not row["message"].startswith("aborting due to"):
                raise ValueError(row)
            continue
        span, = (span for span in row["spans"] if span["is_primary"])
        if Path(span["file_name"]) != file:
            raise ValueError(span)
        findings[Finding(code["code"], PATH, span["line_start"], span["column_start"],
                         row["level"])] += 1
    return run.returncode, findings


def observe(scanner, nagz):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        base = Path(temp).resolve()
        root = base / "control"
        (root / "src").mkdir(parents=True)
        reference = base / "reference"
        reference.mkdir()
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="all-control"\nversion="0.1.0"\nedition="2024"\n'
        )
        (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="all-control"\nversion="0.1.0"\n')
        for source, cases in (
            (SOURCE, OPTIONS),
            (QUIET, (("-Dclippy::all",),)),
            (WHIPPY_ONLY_DEFAULT, (("-Wclippy::all",),)),
        ):
            (root / PATH).write_text(source)
            for options in cases:
                exit_code, expected = clippy(reference, source, options)
                pinned = subprocess.run([nagz, "--threads", "1", *options], cwd=root, env=env,
                                        capture_output=True, text=True, timeout=90)
                comparisons = (
                    ("clippy", exit_code, expected),
                    ("nagz", pinned.returncode,
                     parse_nagz(pinned.returncode, pinned.stdout, pinned.stderr)),
                )
                for profile, status, findings in comparisons:
                    run = subprocess.run(
                        [scanner, ".", f"--compat={profile}", *options, "--message-format=json"],
                        cwd=root, env=env, capture_output=True, timeout=90,
                    )
                    observed = parse_whippy(run.returncode, run.stdout, profile=True)
                    require((profile, options), findings, observed)
                    if run.returncode != status:
                        raise ValueError((profile, options, status, run.returncode))
        if (root / "target").exists():
            raise ValueError("inspected control produced build output")
    print("Pinned Clippy and nagz all-selector controls match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    observe(args.whippy.resolve(), args.nagz.resolve())
