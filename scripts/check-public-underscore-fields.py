"""Compare directly visible underscore fields with pinned Clippy and Nagz."""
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

LINT = "clippy::pub_underscore_fields"
FILE = "src/lib.rs"
SOURCE = """#![warn(clippy::pub_underscore_fields)]
use core::marker::PhantomData as Marker;

pub struct Visible {
    pub _ready: u8, // warn
    pub(crate) _restricted: u8,
    _private: u8,
    #[doc(hidden)]
    pub _hidden: u8,
    pub _marker: Marker<u8>,
    pub _pin: core::marker::PhantomPinned,
    #[deny(clippy::pub_underscore_fields)]
    pub _denied: u8, // deny
    #[allow(clippy::pub_underscore_fields)]
    pub _allowed: u8,
}

pub mod outward {
    pub struct Nested {
        pub _nested: u8, // warn
    }
}

mod inward {
    pub struct Nested {
        pub _nested: u8,
    }
}

struct Private {
    pub _inner: u8,
}

fn main() {}
"""


def want(code):
    return Counter(Finding(LINT, FILE, n, line.index("pub") + 1,
                           "error" if line.endswith("// deny") else "warning")
                   for n, line in enumerate(code.splitlines(), 1)
                   if line.endswith(("// warn", "// deny")))


def nagz_want(code):
    alias = Counter(Finding(LINT, FILE, n, line.index("pub") + 1, "warning")
                    for n, line in enumerate(code.splitlines(), 1)
                    if "pub _marker: Marker" in line)
    return want(code) + alias


def pinned(nagz, directory, root, code, env):
    expected = want(code)
    require("Clippy", expected, Counter({
        finding._replace(path=FILE): count
        for finding, count in locations(driver(directory, code, {LINT})).items()
    }))
    if nagz is None:
        return
    (root / FILE).write_text(code)
    run = subprocess.run([nagz, "--threads", "1"], cwd=root, env=env, timeout=45,
                         text=True, capture_output=True)
    require("Nagz", nagz_want(code), Counter({
        finding: count for finding, count in parse_nagz(run.returncode, run.stdout, run.stderr).items()
        if finding.lint == LINT
    }))


def clean(binary, root, profile, code, env):
    (root / FILE).write_text(code)
    run = subprocess.run([binary, root, f"--compat={profile}", "--message-format=json"],
                         env=env, capture_output=True, timeout=120)
    report = json.loads(run.stdout)
    expected = nagz_want(code) if profile == "nagz" else want(code)
    require((profile, "diagnostics"), expected, Counter(
        Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
        for d in report["diagnostics"] if d["code"] == LINT
    ))
    if run.returncode != int(any(d["severity"] == "error" for d in report["diagnostics"])):
        raise ValueError((profile, run.returncode))
    return report


def run(nagz, whippy, reference_only):
    if nagz is not None:
        check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = directory / "package"
        (root / "src").mkdir(parents=True)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
            '[lints.clippy]\npub_underscore_fields="warn"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
        changed = SOURCE.replace("pub _ready: u8, // warn", "pub ready: u8,")
        pinned(nagz, directory, root, SOURCE, env)
        pinned(nagz, directory, root, changed, env)
        if reference_only:
            return
        profiles = ("clippy", "nagz") if nagz is not None else ("clippy",)
        for profile in profiles:
            before = clean(whippy, root, profile, SOURCE, env)
            after = clean(whippy, root, profile, changed, env)
            if profile == "clippy":
                compare_served(whippy, root, directory / "cache", root / FILE,
                               [(SOURCE, before), (changed, after), (SOURCE, before)], clippy=True)
    print("Pinned public underscore field locations, levels and Clippy served reversal match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", nargs="?", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--reference-only", action="store_true")
    args = parser.parse_args()
    run(args.nagz.resolve() if args.nagz else None, args.whippy.resolve(), args.reference_only)
