"""Verify Nagz pedantic group selection against the pinned release."""
import argparse
import os
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

PATH = "src/lib.rs"
GROUP = "clippy::pedantic"
WHIPPY_ONLY = "clippy::must_use_candidate"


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


def observe(nagz, scanner):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        (root / "src").mkdir()
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="pedantic-control"\nversion="0.1.0"\nedition="2024"\n'
        )
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="pedantic-control"\nversion="0.1.0"\n'
        )
        (root / "clippy.toml").write_text('disallowed-methods = ["std::env::var"]\n')
        source = root / PATH
        source.write_bytes(Path("corpus/black-box/shared.rs").read_bytes())
        baseline = reference_scan(nagz, root, env)[1]
        for level in ("W", "D"):
            flag = f"-{level}{GROUP}"
            status, expected = reference_scan(nagz, root, env, flag)
            if not (expected - baseline) or any(site.lint == WHIPPY_ONLY for site in expected):
                raise ValueError("pinned control needs supported group-only findings")
            actual_status, actual = whippy_scan(scanner, root, "nagz", env, flag)
            require(("pedantic shared", level), expected, actual)
            if actual_status != status:
                raise ValueError(("pedantic shared status", level, status, actual_status))

        source.write_text("pub fn consume(_: u32) {}\n")
        left = reference_scan(nagz, root, env, f"-W{GROUP}")
        right = whippy_scan(scanner, root, "nagz", env, f"-W{GROUP}")
        if left != (0, Counter()) or right != left:
            raise ValueError(("quiet group", left, right))

        source.write_text("pub fn value() -> u32 { 17 }\n")
        for profile, flags, wanted in (
            ("nagz", [f"-W{GROUP}"], False),
            ("nagz", [f"-W{GROUP}", f"-W{WHIPPY_ONLY}"], True),
            ("native", [f"-W{GROUP}"], True),
            ("clippy", [f"-W{GROUP}"], True),
        ):
            _, actual = whippy_scan(scanner, root, profile, env, *flags)
            expected = Counter({Finding(WHIPPY_ONLY, PATH, 1, 8, "warning"): 1}) if wanted else Counter()
            require((profile, flags), expected, actual)
        if (root / "target").exists():
            raise ValueError("inspected original controls produced build output")
    print("Pinned Nagz pedantic group and explicit Whippy overrides match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    observe(args.nagz.resolve(), args.whippy.resolve())
