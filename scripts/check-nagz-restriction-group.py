"""Verify Nagz restriction group selection against the pinned release."""
import argparse
import os
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

PATH = "src/lib.rs"
GROUP = "clippy::restriction"
WHIPPY_ONLY = "clippy::min_ident_chars"


def whippy_scan(binary, root, profile, env, *flags):
    profile_flags = [] if profile == "native" else [f"--compat={profile}"]
    process = subprocess.run(
        [binary, ".", *profile_flags, *flags, "--message-format=json"], cwd=root,
        env=env, capture_output=True, timeout=90,
    )
    return process.returncode, parse_whippy(process.returncode, process.stdout,
                                             profile=profile != "native")


def reference_scan(binary, root, env, *flags):
    process = subprocess.run([binary, "--threads", "1", *flags], cwd=root,
                             env=env, text=True, capture_output=True, timeout=90)
    return process.returncode, parse_nagz(process.returncode, process.stdout, process.stderr)


def sites_for(findings, lint):
    return Counter({site: count for site, count in findings.items() if site.lint == lint})


def observe(nagz, scanner):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        (root / "src").mkdir()
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="restriction-control"\nversion="0.1.0"\nedition="2024"\n'
        )
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="restriction-control"\nversion="0.1.0"\n'
        )
        (root / "clippy.toml").write_text('disallowed-methods = ["std::env::var"]\n')
        source = root / PATH
        source.write_bytes(Path("corpus/black-box/shared.rs").read_bytes())
        for selector, severity in (("W", "warning"), ("D", "error"), ("F", "error")):
            flag = f"-{selector}{GROUP}"
            status, expected = reference_scan(nagz, root, env, flag)
            required = (
                Finding("clippy::print_stdout", PATH, 7, 22, severity),
                Finding("clippy::unwrap_used", PATH, 11, 40, severity),
                Finding("clippy::blanket_clippy_restriction_lints", PATH, 1, 1, "warning"),
            )
            if expected.total() != 39 or any(expected[site] != 1 for site in required):
                raise ValueError(("pinned restriction controls changed", selector, expected))
            actual_status, actual = whippy_scan(scanner, root, "nagz", env, flag)
            require(("restriction shared", selector), expected, actual)
            if actual_status != status:
                raise ValueError(("restriction shared status", selector, status, actual_status))

        flag = f"-W{GROUP}"
        _, native = whippy_scan(scanner, root, "native", env, flag)
        named = sites_for(native, WHIPPY_ONLY)
        if named.total() != 19 or named[Finding(WHIPPY_ONLY, PATH, 14, 13, "warning")] != 1:
            raise ValueError(("native restriction control changed", named))
        _, clippy = whippy_scan(scanner, root, "clippy", env, flag)
        require("Clippy restriction membership", named, sites_for(clippy, WHIPPY_ONLY))
        _, explicit = whippy_scan(scanner, root, "nagz", env, flag, f"-W{WHIPPY_ONLY}")
        require("explicit Whippy override", named, sites_for(explicit, WHIPPY_ONLY))

        source.write_text("")
        quiet_flags = (flag, "-Aclippy::blanket_clippy_restriction_lints")
        expected = reference_scan(nagz, root, env, *quiet_flags)
        actual = whippy_scan(scanner, root, "nagz", env, *quiet_flags)
        if expected != (0, Counter()) or actual != expected:
            raise ValueError(("quiet scoped restriction", expected, actual))
        if (root / "target").exists():
            raise ValueError("inspected original controls produced build output")
    print("Pinned Nagz restriction membership and explicit Whippy overrides match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    observe(args.nagz.resolve(), args.whippy.resolve())
