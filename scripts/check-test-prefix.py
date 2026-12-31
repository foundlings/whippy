"""Compare written test names and collision controls with the pinned driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from project_edits import scan_groups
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
fn test_abstract() {}

#[test]
fn test_123() {}

#[test]
fn test_() {}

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


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    manifest = root / "Cargo.toml"
    normal_manifest = manifest.read_text()
    manifest.write_text(normal_manifest.replace("[[bin]]", "[[test]]").replace("test=false", "test=true"))
    fixes = Counter()
    expected = driver(folder, SOURCE, [LINT], test_target="main.rs", suggestions=fixes)
    positive = ("test_smoke", "test_existing", "test_while", "test_invoke",
                "test_test_repeat", "test_recursive", "test_referenced",
                "test_abstract", "test_123", "test_")
    lines = {number for number, line in enumerate(SOURCE.splitlines(), 1)
             if any(line.strip().startswith(f"fn {name}(") for name in positive)}
    require("original driver positives and quiet cases", sorted(lines),
            sorted(site.line for site in locations(expected).elements()))
    require("tentative driver edits",
            Counter(["existing_works", "invoke_works", "recursive", "referenced_works", "repeat", "smoke"]),
            Counter(group[0][3] for _, group in fixes.elements()
                    if len(group) == 1 and group[0][-1] == "MaybeIncorrect"))
    report = check(root, SOURCE, [LINT], expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("test rename suggestions including ranges and applicability", fixes, actual)
    manifest.write_text(normal_manifest)
    normal = driver(folder, SOURCE, [LINT])
    require("normal target must be quiet", [], list(locations(normal)))
    check(root, SOURCE, [LINT], normal, clippy=True)
    print("test-prefix locations, levels and normal-target exclusion matched")
