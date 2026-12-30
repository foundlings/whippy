"""Check group and individual forbid precedence against pinned Nagz."""
import argparse
import os
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import check_binary, parse_nagz, parse_whippy, require

PACKAGE = '[workspace]\n[package]\nname="forbid-control"\nversion="0.1.0"\nedition="2024"\n'
AGGREGATE = """#[allow(clippy::approx_constant, reason = "quiet function")]
pub fn quiet() -> f32 { 3.14159 }
pub fn loud() -> f32 { 3.14159 }
"""
RESTRICTION = """#[allow(clippy::print_stdout, reason = "quiet function")]
pub fn quiet() { println!("quiet"); }
pub fn loud() { println!("loud"); }
"""
CASES = (
    ("aggregate CLI", AGGREGATE, "", "", ("-Fclippy::all",), 1),
    ("aggregate CLI then allow", AGGREGATE, "", "",
     ("-Fclippy::all", "-Aclippy::approx_constant"), 1),
    ("aggregate then named forbid", AGGREGATE, "", "",
     ("-Fclippy::all", "-Fclippy::approx_constant"), 2),
    ("named then aggregate forbid", AGGREGATE, "", "",
     ("-Fclippy::approx_constant", "-Fclippy::all"), 1),
    ("aggregate Cargo", AGGREGATE, "[lints.clippy]\nall='forbid'\n", "", (), 1),
    ("aggregate attribute", AGGREGATE, "", "#![forbid(clippy::all)]\n", (), 1),
    ("nested group forbid", AGGREGATE, "",
     "#![forbid(clippy::approx_constant)]\n#[forbid(clippy::all)]\npub mod nested {\n", (), 1),
    ("nested named forbid", AGGREGATE, "",
     "#![forbid(clippy::all)]\n#[forbid(clippy::approx_constant)]\npub mod nested {\n", (), 2),
    ("restriction CLI", RESTRICTION, "", "", ("-Fclippy::restriction",), 1),
    ("restriction Cargo", RESTRICTION, "[lints.clippy]\nrestriction='forbid'\n", "", (), 1),
    ("restriction attribute", RESTRICTION, "", "#![forbid(clippy::restriction)]\n", (), 1),
    ("individual CLI", RESTRICTION, "", "", ("-Fclippy::print_stdout",), 2),
    ("individual Cargo", RESTRICTION, "[lints.clippy]\nprint_stdout='forbid'\n", "", (), 2),
    ("individual attribute", RESTRICTION, "", "#![forbid(clippy::print_stdout)]\n", (), 2),
)


def only_lint(findings, target):
    return Counter({finding: count for finding, count in findings.items() if finding.lint == target})


def verify(nagz, scanner):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        root = Path(folder).resolve()
        (root / "src").mkdir()
        (root / "Cargo.lock").write_text(
            'version=4\n[[package]]\nname="forbid-control"\nversion="0.1.0"\n'
        )
        for name, source, config, prefix, options, count in CASES:
            lint = "clippy::approx_constant" if source == AGGREGATE else "clippy::print_stdout"
            (root / "Cargo.toml").write_text(PACKAGE + config)
            suffix = "}\n" if prefix.endswith("{\n") else ""
            (root / "src/lib.rs").write_text(prefix + source + suffix)
            reference = subprocess.run([nagz, "--threads", "1", *options], cwd=root, env=env,
                                       capture_output=True, text=True, timeout=90)
            expected = only_lint(parse_nagz(reference.returncode, reference.stdout, reference.stderr), lint)
            if expected.total() != count or any(finding.level != "error" for finding in expected):
                raise ValueError((name, "pinned target", count, expected))
            for profile in ("nagz", "native", "clippy"):
                flags = [] if profile == "native" else [f"--compat={profile}"]
                scan = subprocess.run([scanner, ".", *flags, *options, "--message-format=json"],
                                      cwd=root, env=env, capture_output=True, timeout=90)
                observed = only_lint(parse_whippy(scan.returncode, scan.stdout, profile=bool(flags)), lint)
                if profile == "nagz":
                    require(name, expected, observed)
                    if scan.returncode != reference.returncode:
                        raise ValueError((name, "status", reference.returncode, scan.returncode))
                elif observed.total() != 2 or any(finding.level != "error" for finding in observed):
                    raise ValueError((name, profile, "existing selector behavior", observed))
        if (root / "target").exists():
            raise ValueError("inspected workspace produced build artifacts")
    print("Pinned Nagz group and individual forbid precedence matches.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    verify(args.nagz.resolve(), args.whippy.resolve())
