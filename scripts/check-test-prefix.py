"""Compare written test names and collision controls with the pinned driver."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::redundant_test_prefix"
SOURCE = r"""#![warn(clippy::redundant_test_prefix)]
#![allow(dead_code)]
fn existing() {}
fn test_plain_helper() {}
fn main() {}

#[test]
fn test_smoke() {}

#[test]
fn test_existing() { existing(); }

#[test]
fn test_while() {}

#[test]
fn test_test_repeat() {}

#[test]
fn test_recursive() { let _ = test_recursive; }

mod external {
    pub fn referenced() {}
}

#[test]
fn test_referenced() { external::referenced(); }

mod imported {
    fn invoke() {}
    #[test]
    fn test_invoke() { invoke(); }
}

#[test]
fn already_named() {}

#[test]
#[allow(clippy::redundant_test_prefix)]
fn test_allowed() {}

macro_rules! make_test {
    () => { #[test] fn test_generated() {} };
}
make_test!();
"""

def driver_suggestions(folder):
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--test", "--emit=metadata",
         "--error-format=json", "--out-dir", ".", "main.rs"],
        cwd=folder, capture_output=True, check=True, timeout=180,
    )
    return sorted(
        (span["file_name"], span["byte_start"], span["byte_end"],
         span["suggested_replacement"], span["suggestion_applicability"])
        for message in map(json.loads, process.stderr.splitlines())
        if (message["code"] or {}).get("code") == LINT
        for child in message["children"]
        for span in child["spans"]
        if span["suggested_replacement"] is not None
    )


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    manifest = root / "Cargo.toml"
    normal_manifest = manifest.read_text()
    manifest.write_text(normal_manifest.replace("[[bin]]", "[[test]]").replace("test=false", "test=true"))
    expected = driver(folder, SOURCE, [LINT], test_target="main.rs")
    positive = ("test_smoke", "test_existing", "test_while", "test_invoke",
                "test_test_repeat", "test_recursive", "test_referenced")
    lines = {number for number, line in enumerate(SOURCE.splitlines(), 1)
             if any(line.strip().startswith(f"fn {name}(") for name in positive)}
    require("original driver positives and quiet cases", sorted(lines),
            sorted(site.line for site in locations(expected).elements()))
    edits = driver_suggestions(folder)
    require("original driver replacements",
            ["existing_works", "invoke_works", "recursive", "referenced_works", "repeat", "smoke"],
            sorted(edit[3] for edit in edits))
    require("driver applicability", {"MaybeIncorrect"}, {edit[4] for edit in edits})
    report = check(root, SOURCE, [LINT], expected, clippy=True)
    observed = sorted(
        (diagnostic["path"], suggestion["byte_start"], suggestion["byte_end"],
         suggestion["replacement"], suggestion["applicability"])
        for diagnostic in report["diagnostics"] if diagnostic["code"] == LINT
        for suggestion in diagnostic.get("suggestions", [])
    )
    require("test rename suggestion spans, replacements and applicability",
            Counter(edits), Counter(observed))
    manifest.write_text(normal_manifest)
    normal = driver(folder, SOURCE, [LINT])
    require("normal target must be quiet", [], list(locations(normal)))
    check(root, SOURCE, [LINT], normal, clippy=True)
    print("test-prefix locations, levels and normal-target exclusion matched")
