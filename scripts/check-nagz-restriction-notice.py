"""Compare configured blanket restriction notices with pinned Nagz."""
import argparse
import os
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

LINT = "clippy::blanket_clippy_restriction_lints"
ROOT = "src/lib.rs"
GROUP = "clippy::restriction"
PACKAGE = '[workspace]\n[package]\nname="restriction-notice"\nversion="0.1.0"\nedition="2024"\n'
CASES = (
    ("quiet", "", (), "", ()),
    ("CLI warn", "", (f"-W{GROUP}",), "", ((1, "warning"),)),
    ("CLI deny with header", "", (f"-D{GROUP}",), "\n\n// header\n", ((1, "warning"),)),
    ("Cargo warn", "[lints.clippy]\nrestriction='warn'\n", (), "", ((1, "warning"),)),
    ("explicit notice deny", "", (f"-W{GROUP}", f"-D{LINT}"), "", ((1, "error"),)),
    ("explicit notice allow", "", (f"-W{GROUP}", f"-A{LINT}"), "", ()),
    ("group enabled then allowed", "", (f"-W{GROUP}", f"-A{GROUP}"), "", ((1, "warning"),)),
    ("written group", "", (), "#![warn(clippy::restriction)]\n", ((9, "warning"),)),
    ("configured and written", "", (f"-W{GROUP}",),
     "#![warn(clippy::restriction)]\n", ((1, "warning"), (9, "warning"))),
    ("source-level notice allow", "", (f"-W{GROUP}",),
     "#![allow(clippy::blanket_clippy_restriction_lints)]\n", ()),
)


def observe(nagz, scanner):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        (root / "src").mkdir()
        (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="restriction-notice"\nversion="0.1.0"\n')
        (root / "src/child.rs").write_text("pub fn child_report() { println!(\"child\"); }\n")
        for name, config, options, prefix, sites in CASES:
            (root / "Cargo.toml").write_text(PACKAGE + config)
            (root / ROOT).write_text(prefix + "pub mod child;\npub fn report() { println!(\"root\"); }\n")
            reference = subprocess.run([nagz, "--threads", "1", *options], cwd=root, env=env,
                                       capture_output=True, text=True, timeout=90)
            expected = Counter({Finding(LINT, ROOT, 1, col, level): 1 for col, level in sites})
            actual = parse_nagz(reference.returncode, reference.stdout, reference.stderr, files=2)
            require((name, "pinned notice"), expected,
                    Counter({site: count for site, count in actual.items() if site.lint == LINT}))
            run = subprocess.run(
                [scanner, ".", "--compat=nagz", "--message-format=json", *options],
                cwd=root, env=env, capture_output=True, timeout=90,
            )
            results = parse_whippy(run.returncode, run.stdout, profile=True)
            require((name, "Whippy notice"), expected,
                    Counter({site: count for site, count in results.items() if site.lint == LINT}))
        if (root / "target").exists():
            raise ValueError("inspected project produced build output")
    print("Pinned Nagz blanket restriction notices match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    observe(args.nagz.resolve(), args.whippy.resolve())
