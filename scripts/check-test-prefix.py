"""Compare written test names and collision controls with the pinned driver."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::redundant_test_prefix"
SOURCE = r"""#![warn(clippy::redundant_test_prefix)]
#![allow(dead_code)]
fn existing() {}
fn test_plain_helper() {}

#[test]
fn test_smoke() {}

#[test]
fn test_existing() { existing(); }

#[test]
fn test_while() {}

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
    manifest.write_text(manifest.read_text().replace("[[bin]]", "[[test]]").replace("test=false", "test=true"))
    expected = driver(folder, SOURCE, [LINT], test_target="main.rs")
    positive = ("test_smoke", "test_existing", "test_while", "test_invoke")
    lines = {number for number, line in enumerate(SOURCE.splitlines(), 1)
             if any(line.strip().startswith(f"fn {name}(") for name in positive)}
    require("original driver positives and quiet cases", sorted(lines),
            sorted(site.line for site in locations(expected).elements()))
    check(root, SOURCE, [LINT], expected, clippy=True)
