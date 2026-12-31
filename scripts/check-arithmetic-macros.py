"""Compare arithmetic macro provenance with pinned Clippy in both profiles."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy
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


def invocation(source, marker):
    matches = [(number, text) for number, text in enumerate(source.splitlines(), 1)
               if marker in text]
    if len(matches) != 1:
        raise ValueError(("macro invocation marker", marker, matches))
    line, text = matches[0]
    return Finding(LINT, "main.rs", line, text.index(marker) + 1, "warning")


def driver(directory, source):
    root = directory / "driver"
    root.mkdir(exist_ok=True)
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
    errors = []
    for line in run.stderr.splitlines():
        item = json.loads(line)
        if (item.get("code") or {}).get("code") != LINT:
            if item.get("level") == "error" and not item.get("message", "").startswith(
                    "aborting due to "):
                errors.append(item.get("message"))
            continue
        primary, = (span for span in item["spans"] if span["is_primary"])
        expanded = primary.get("expansion") is not None
        while primary.get("expansion"):
            primary = primary["expansion"]["span"]
        path = Path(primary["file_name"]).name
        finding = Finding(LINT, path, primary["line_start"], primary["column_start"], item["level"])
        sites[(finding, expanded)] += 1
    if errors or run.returncode not in (0, 1) or run.returncode != int(
            any(site.level == "error" for site, _ in sites)):
        raise ValueError(("driver status or compiler failure", run.returncode, run.stderr))
    return sites


def scan(root, source, profile, expected):
    (root / "main.rs").write_text(source)
    flags = [] if profile == "native" else ["--compat=clippy"]
    run = subprocess.run(
        [BINARY, root, "--message-format=json", *flags], capture_output=True,
        timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
    )
    findings = parse_whippy(run.returncode, run.stdout, profile=profile == "clippy")
    actual = Counter({site: count for site, count in findings.items() if site.lint == LINT})
    require((profile, "diagnostic sites"), expected, actual)
    report = json.loads(run.stdout)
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
        observed = driver(folder, SOURCE)
        expected_driver = Counter({(invocation(SOURCE, "forward_cast!(value)"), True): 1})
        require("pinned expansion call sites, severity and multiplicity", expected_driver, observed)
        expected = Counter({site: count for (site, expanded), count in observed.items()
                            if expanded})
        if sum(count for (_, expanded), count in observed.items() if not expanded):
            raise ValueError(("unexpected non-expansion arithmetic diagnostic", observed))
        root_source = root / "main.rs"
        reports = {}
        for profile in ("native", "clippy"):
            reports[profile] = scan(root, SOURCE, profile, expected)
            baseline_gaps = reports[profile]["configuration_gaps"]
            changed = SOURCE.replace("forward_cast!(value)", "forward_cast!(other)", 1).replace(
                "external_add!(other as u32)", "external_add!(value as u32)", 1)
            changed_driver = driver(folder, changed)
            changed_expected = Counter({(invocation(changed, "forward_cast!(other)"), True): 1})
            require("pinned swapped macro arguments", changed_expected, changed_driver)
            changed_report = scan(root, changed, profile, expected)
            if changed_report["configuration_gaps"] != baseline_gaps:
                raise ValueError((profile, "argument edit changed configuration gaps",
                                  baseline_gaps, changed_report["configuration_gaps"]))
            compare_served(BINARY, root, folder / (profile + "-cache"), root_source,
                           [(SOURCE, reports[profile]), (changed, changed_report),
                            (SOURCE, reports[profile])],
                           clippy=profile == "clippy")
        print("nested local macro and cast controls match pinned Clippy; external macro and macro-expanded const stay quiet; native and Clippy served edit reversals match")


if __name__ == "__main__":
    main()
