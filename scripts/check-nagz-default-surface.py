"""Compare pinned defaults with compatible and explicitly configured Whippy scans."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, require

SOURCE = """pub fn small(value: u32) -> bool {
    match value { 0..=9 => true, _ => false }
}
pub fn even(value: u32) -> bool {
    value % 2 == 0
}
pub fn answer() -> u8 {
    return 7;
}
pub fn constant() -> f32 {
    3.14159
}
"""
PATH = "src/lib.rs"
SHARED = Counter({
    Finding("clippy::needless_return", PATH, 8, 5, "warning"): 1,
    Finding("clippy::approx_constant", PATH, 11, 5, "error"): 1,
})
OTHER = Counter({
    Finding("clippy::match_like_matches_macro", PATH, 2, 5, "warning"): 1,
    Finding("clippy::manual_is_multiple_of", PATH, 5, 5, "warning"): 1,
})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    nagz, whippy = args.nagz.resolve(), args.whippy.resolve()
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        (root / "src").mkdir()
        (root / PATH).write_text(SOURCE)
        manifest = root / "Cargo.toml"
        package = '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
        manifest.write_text(package)
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
        run = subprocess.run([nagz, "--threads", "1"], cwd=root, env=env,
                             capture_output=True, text=True, timeout=45)
        require("pinned Nagz defaults", SHARED, parse_nagz(run.returncode, run.stdout, run.stderr))
        for profile, options, expected in (
            ("native", [], SHARED + OTHER),
            ("clippy", [], SHARED + OTHER),
            ("nagz", [], SHARED),
            ("nagz", ["-Wclippy::match_like_matches_macro", "-Wclippy::manual_is_multiple_of"],
             SHARED + OTHER),
        ):
            flags = [] if profile == "native" else [f"--compat={profile}"]
            checked = subprocess.run([whippy, root, *flags, *options, "--message-format=json"],
                                     env=env, capture_output=True, timeout=90)
            report = json.loads(checked.stdout)
            actual = Counter(Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
                             for d in report["diagnostics"])
            require((profile, options), expected, actual)


if __name__ == "__main__":
    main()
