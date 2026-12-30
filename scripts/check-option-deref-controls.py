"""Compare Option projections, fixes and MSRV changes to pinned Clippy."""
from collections import Counter
import os
from pathlib import Path
import tempfile
from unittest.mock import patch

from edit_observations import compare_served
from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::option_as_ref_deref"
SOURCE = """#![warn(clippy::option_as_ref_deref)]
#![allow(dead_code)]
use std::ops::{Deref, DerefMut};
struct Custom(String);
impl Custom {
    fn as_str(&self) -> &str { self.0.as_str() }
}
fn views(mut text: Option<String>, other: Option<Custom>, borrowed: &Option<String>) {
    let _ = text.as_ref().map(String::as_str); // hit
    let _ = text.as_mut().map(String::as_mut_str); // hit
    let _ = text.as_ref().map(Deref::deref); // hit
    let _ = text.as_mut().map(DerefMut::deref_mut); // hit
    let _ = text.as_ref().map(|word| &**word); // hit
    let _ = text.as_mut().map(|word| &mut **word); // hit
    let _ = text.as_ref().map(|word| word.as_str()); // hit
    let _ = text.as_mut().map(|word| word.as_mut_str()); // hit
    let _ = other.as_ref().map(Custom::as_str);
    let _ = other.as_ref().map(|word| word.as_str());
    let _ = borrowed.as_ref().map(String::as_str);
    let _ = text.as_ref().map(|_| borrowed.as_ref().unwrap().as_str());
    let _ = text.as_ref().map(|word| word.len());
    let _ = text.as_ref().as_ref().map(|word| word.as_str());
}
#[clippy::msrv = "1.39"]
fn older(text: Option<String>) {
    let _ = text.as_ref().map(String::as_str);
}
#[clippy::msrv = "1.40"]
fn newer(text: Option<String>) {
    let _ = text.as_ref().map(String::as_str); // always
}
fn main() {}
"""


def verify(folder, root, version, env):
    fixes = Counter()
    with patch.dict(os.environ, env):
        expected = driver(folder, SOURCE, {LINT}, edition=2018, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(SOURCE.splitlines(), 1)
                     if line.endswith("// always") or version == "1.40" and line.endswith("// hit"))
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("one machine edit per primary", locations(expected),
            Counter(site for site, group in fixes.elements()
                    if len(group) == 1 and group[0][-1] == "MachineApplicable"))
    report = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("replacement, applicability and span", fixes, actual)
    return report


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder, edition=2018)
        manifest = root / "Cargo.toml"
        base = manifest.read_text()
        for path in (root / "clippy.toml", manifest):
            edits = []
            for version in ("1.39", "1.40"):
                if path == manifest:
                    text = base.replace('[package]', f'[package]\nrust-version="{version}"')
                    env = {"CARGO_PKG_RUST_VERSION": version}
                else:
                    text = f'msrv = "{version}"\n'
                    (folder / "clippy.toml").write_text(text)
                    env = {}
                path.write_text(text)
                edits.append((text, verify(folder, root, version, env)))
            compare_served(BINARY, root, folder / "cache", path, [*edits, edits[0]], clippy=True)
            if path != manifest:
                path.unlink()
                (folder / "clippy.toml").unlink()
        if (root / "target").exists():
            raise ValueError("unexpected inspected package build output")


if __name__ == "__main__":
    main()
