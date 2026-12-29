"""Check opposite assignments to one written dereference on pinned drivers."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, check_binary, parse_nagz, require
from rule_controls import driver, locations

LINT = "clippy::needless_bool_assign"
SOURCE = """#![allow(dead_code)]
pub fn same(on: bool, value: &mut bool) {
    if on { *value = true; } else { *value = false; } // warn
}

#[deny(clippy::needless_bool_assign)]
pub fn reversed(on: bool, value: &mut bool) {
    if on { *value = false; } else { *value = true; } // deny
}

pub fn local_baseline(on: bool, mut value: bool) -> bool {
    if on { value = true; } else { value = false; } // warn
    value
}

pub fn different(on: bool, left: &mut bool, right: &mut bool) {
    if on { *left = true; } else { *right = false; }
}

pub fn extra(on: bool, value: &mut bool) {
    if on { std::hint::black_box(on); *value = true; } else { *value = false; }
}

#[allow(clippy::needless_bool_assign)]
pub fn allowed(on: bool, value: &mut bool) {
    if on { *value = true; } else { *value = false; }
}

fn main() {}
"""


def sites(expected):
    return Counter(finding._replace(path="src/lib.rs")
                   for finding, count in locations(expected).items() for _ in range(count))


def baseline(binary, root, source, env):
    (root / "src/lib.rs").write_text(source)
    result = subprocess.run([binary, "--threads", "1"], cwd=root, env=env,
                            timeout=45, capture_output=True, text=True)
    return Counter({finding: count
                    for finding, count in parse_nagz(result.returncode, result.stdout,
                                                     result.stderr).items()
                    if finding.lint == LINT})


def clean(binary, root, profile, source, expected, env):
    (root / "src/lib.rs").write_text(source)
    result = subprocess.run([binary, root, f"--compat={profile}", "--message-format=json"],
                            env=env, timeout=120, capture_output=True)
    report = json.loads(result.stdout)
    observed = Counter(Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
                       for d in report["diagnostics"] if d["code"] == LINT)
    require(f"{profile} source locations", expected, observed)
    if result.returncode != int(any(d["severity"] == "error" for d in report["diagnostics"])):
        raise ValueError((profile, result.returncode))
    return report


def run(binary, whippy, reference_only):
    check_binary(binary)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = directory / "package"
        (root / "src").mkdir(parents=True)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
            '[lints.clippy]\nneedless_bool_assign="warn"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
        required = Counter(Finding(LINT, "src/lib.rs", n, 5, "error" if line.endswith("// deny") else "warning")
                           for n, line in enumerate(SOURCE.splitlines(), 1)
                           if line.endswith(("// warn", "// deny")))
        expected = sites(driver(directory, SOURCE, {LINT}))
        require("pinned driver anchors", required, expected)
        require("pinned Nagz anchors", required, baseline(binary, root, SOURCE, env))
        changed = SOURCE.replace("*value = ", "*(value) = ")
        # Preserve two different names in the dereferenced target after edits.
        changed = changed.replace("fn same(on: bool, value: &mut bool)", "fn same(on: bool, value: &mut bool, other: &mut bool)")
        changed = changed.replace("*(value) = true; } else { *(value) = false; } // warn",
                                  "*(value) = true; } else { *other = false; } // warn", 1)
        after_expected = sites(driver(directory, changed, {LINT}))
        require("pinned opted-out edit", required - Counter({Finding(LINT, "src/lib.rs", 3, 5, "warning"): 1}), after_expected)
        require("pinned Nagz edited anchors", after_expected, baseline(binary, root, changed, env))
        if reference_only:
            return
        for profile in ("clippy", "nagz"):
            before = clean(whippy, root, profile, SOURCE, expected, env)
            after = clean(whippy, root, profile, changed, after_expected, env)
            compare_served(whippy, root, directory / f"cache-{profile}", root / "src/lib.rs",
                           [(SOURCE, before), (changed, after), (SOURCE, before)],
                           clippy=profile == "clippy", nagz=profile == "nagz")
    print("Pinned dereferenced assignment controls match in both profiles.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--reference-only", action="store_true")
    args = parser.parse_args()
    run(args.nagz.resolve(), args.whippy.resolve(), args.reference_only)
