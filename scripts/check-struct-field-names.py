"""Compare original field-name controls against the pinned public drivers."""
import argparse
from collections import Counter
import os
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::struct_field_names"
SOURCE = """#![allow(dead_code)]

struct CommonPrefix { local_alpha: u32, local_beta: u32, local_gamma: u32 }
struct CommonSuffix { alpha_hint: u32, beta_hint: u32, gamma_hint: u32 }
struct OnlyBoolean { local_alpha: bool, local_beta: bool, local_gamma: bool }
struct MixedTypes { local_alpha: bool, local_beta: u32, local_gamma: u32 }
pub struct PublicFields { pub local_alpha: u32, pub local_beta: u32, pub local_gamma: u32 }
struct NoAffix { alpha: u32, beta: u32, gamma: u32 }
struct Short { local_alpha: u32, local_beta: u32 }
struct Named { named_alpha: u32, omega: u32, plain: u32 }
struct Suffix { alpha_suffix: u32, omega: u32, plain: u32 }
struct TripleWords { sample_tag_alpha: u32, sample_tag_beta: u32, sample_tag_gamma: u32 }
fn main() {}
"""
POSITIVES = ((3, 1), (4, 1), (6, 1), (10, 16), (11, 17), (12, 1))


def run(nagz):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text() + '\n[lints.clippy]\nstruct_field_names="warn"\n')
        source = "#![warn(clippy::struct_field_names)]\n" + SOURCE
        expected = Counter(Finding(LINT, "main.rs", line + 1, column, "warning")
                           for line, column in POSITIVES)
        clippy = driver(directory, source, {LINT})
        require("pinned Clippy anchors", expected, locations(clippy))
        if nagz is not None:
            check_binary(nagz)
            (root / "main.rs").write_text(source)
            env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
            nagz_result = subprocess.run(
                [nagz, "--threads", "1"], cwd=root, env=env,
                capture_output=True, text=True, timeout=60)
            recorded = parse_nagz(nagz_result.returncode, nagz_result.stdout, nagz_result.stderr)
            require("pinned nagz anchors", expected, recorded)
            result = subprocess.run(
                [BINARY, root, "--compat=nagz", "--message-format=json"], env=env,
                capture_output=True, timeout=180)
            actual = parse_whippy(result.returncode, result.stdout, profile=True)
            require("Whippy nagz profile", recorded,
                    Counter({site: count for site, count in actual.items() if site.lint == LINT}))
        check(root, source, {LINT}, clippy, messages=True, clippy=True)
        field_policy = """#![allow(dead_code)]
#![warn(clippy::struct_field_names)]
struct Scoped {
    #[allow(clippy::struct_field_names)]
    scoped_quiet: u32,
    #[deny(clippy::struct_field_names)]
    loud_scoped: u32,
    ordinary: u32,
}
fn main() {}
"""
        policy = driver(directory, field_policy, {LINT})
        require("per-field policy and field anchor",
                Counter({Finding(LINT, "main.rs", 7, 5, "error"): 1}), locations(policy))
        check(root, field_policy, {LINT}, policy, messages=True, clippy=True)
    print("Struct field names match the pinned primary locations and quiet controls.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nagz", type=Path, default=os.environ.get("WHIPPY_NAGZ") or None)
    args = parser.parse_args()
    run(args.nagz.resolve() if args.nagz else None)
