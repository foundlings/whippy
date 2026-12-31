"""Compare arithmetic macro provenance with pinned Clippy in both profiles."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from rule_controls import BINARY, package, require

LINT = "clippy::arithmetic_side_effects"
SOURCE = '''#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]
macro_rules! add_one { ($value:expr) => { $value + 1_u32 }; }
macro_rules! forward_cast { ($value:expr) => { add_one!($value as u32) }; }
macro_rules! constant_add { () => { 1_u32 + 2_u32 }; }
use arithmetic_macros::external_add;
fn local(value: u32, other: u32) { let _ = forward_cast!(value); }
fn external(value: u32, other: u32) { let _ = external_add!(other as u32); }
const CONSTANT: u32 = constant_add!();
fn main() {}
'''
PROVIDER = '''#[macro_export]
macro_rules! external_add { ($value:expr) => { $value + 1_u32 }; }
'''


def key(path, line, column, severity, origin):
    return path, line, column, severity, origin


def driver(root, source):
    main = root / "main.rs"
    provider = root / "arithmetic_macros.rs"
    library = root / "libarithmetic_macros.rlib"
    main.write_text(source)
    provider.write_text(PROVIDER)
    subprocess.run(["rustc", "--edition=2024", "--crate-name=arithmetic_macros",
                    "--crate-type=rlib", "-o", library, provider],
                   check=True, timeout=180)
    run = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", root, f"--extern=arithmetic_macros={library}", main],
        capture_output=True, text=True, timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(root)),
    )
    sites = Counter()
    for line in run.stderr.splitlines():
        item = json.loads(line)
        if (item.get("code") or {}).get("code") != LINT:
            continue
        primary, = (span for span in item["spans"] if span["is_primary"])
        expanded = primary.get("expansion") is not None
        while primary.get("expansion"):
            primary = primary["expansion"]["span"]
        path = Path(primary["file_name"]).name
        origin = "macro-call" if expanded else "written"
        sites[key(path, primary["line_start"], primary["column_start"], item["level"], origin)] += 1
    if run.returncode not in (0, 1) or bool(run.returncode) != any(
            site[3] == "error" for site in sites):
        raise ValueError(("driver status or compiler failure", run.returncode, run.stderr))
    return sites


def scan(root, source, profile, expected):
    (root / "main.rs").write_text(source)
    flags = [] if profile == "native" else ["--compat=clippy"]
    run = subprocess.run(
        [BINARY, root, "--message-format=json", *flags], capture_output=True,
        timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
    )
    report = json.loads(run.stdout)
    actual = Counter()
    for row in report["diagnostics"]:
        if row["code"] != LINT:
            continue
        primary = row["primary_spans"][0]
        actual[key(Path(row["path"]).name, primary["line"], primary["column"],
                   row["severity"], "macro-call" if row["line"] == 6 else "written")] += 1
    require((profile, "diagnostic sites"), expected, actual)
    return report


def main():
    with tempfile.TemporaryDirectory(dir="scratch", prefix="arithmetic-macros.") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        dependency = root / "arithmetic_macros"
        dependency.mkdir()
        (dependency / "Cargo.toml").write_text(
            '[package]\nname="arithmetic_macros"\nversion="0.1.0"\nedition="2024"\n'
            '[lib]\npath="lib.rs"\ntest=false\n')
        (dependency / "lib.rs").write_text(PROVIDER)
        with (root / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[dependencies]\narithmetic_macros={path="arithmetic_macros"}\n')
        subprocess.run(["cargo", "generate-lockfile", "--offline", "--quiet"],
                       cwd=root, check=True, timeout=180)
        observed = driver(root, SOURCE)
        expected = Counter({
            key("main.rs", line, SOURCE.splitlines()[line - 1].index(marker) + 1,
                "warning", "macro-call"): 1
            for line, marker in ((6, "forward_cast!(value)"),)
        })
        require("pinned macro origins, starts, severities and multiplicity", expected, observed)
        root_source = root / "main.rs"
        reports = {}
        for profile in ("native", "clippy"):
            reports[profile] = scan(root, SOURCE, profile, expected)
            changed = SOURCE.replace("forward_cast!(value)", "forward_cast!(other)", 1).replace(
                "external_add!(other as u32)", "external_add!(value as u32)", 1)
            changed_driver = driver(root, changed)
            require("pinned swapped macro arguments", expected, changed_driver)
            changed_report = scan(root, changed, profile, expected)
            compare_served(BINARY, root, folder / (profile + "-cache"), root_source,
                           [(SOURCE, reports[profile]), (changed, changed_report),
                            (SOURCE, reports[profile])],
                           clippy=profile == "clippy")
        print("nested local macro and cast controls match pinned Clippy; external macro and macro-expanded const stay quiet; native and Clippy served edit reversals match")


if __name__ == "__main__":
    main()
