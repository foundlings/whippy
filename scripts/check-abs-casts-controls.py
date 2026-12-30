"""Compare Unsigned abs casts, fixes and MSRV changes to pinned Clippy."""
from collections import Counter
import os
from pathlib import Path
import tempfile
from unittest.mock import patch

from edit_observations import compare_served
from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::cast_abs_to_unsigned"
SOURCE = """#![warn(clippy::cast_abs_to_unsigned)]
#![allow(dead_code)]
type Input = i32;
type Output = u64;
struct Custom;
impl Custom {
    fn abs(self) -> f32 { 0.0 }
}
fn casts(x: Input, y: isize, z: f64) {
    let _ = x.abs() as Output; // hit
    let _: usize = x.abs() as _; // hit
    let _ = y.abs() as usize; // hit
    let _ = y.abs() as u64; // hit
    let _ = (x - 1).abs() as u32; // hit
    let _ = x.abs() as i64;
    let _ = z.abs() as u32;
    let _ = Custom.abs() as u32;
}
#[clippy::msrv = "1.50"]
fn older(x: i32) {
    let _ = x.abs() as u32;
}
#[clippy::msrv = "1.51"]
fn newer(x: i32) {
    let _ = x.abs() as u32; // always
}
#[clippy::msrv = "1.50"]
fn old_assert(x: i32) {
    assert_eq!(0u32, x.abs() as u32);
}
#[clippy::msrv = "1.51"]
fn new_assert(x: i32) {
    assert_eq!(0u32, x.abs() as u32); // always
}
fn compare(x: i32, y: i64) {
    assert_eq!(x.abs() as u32, 0u32); // hit
    std::assert_eq!(0u64, (x - 1).abs() as u64); // hit
    assert_eq!(0i64, x.abs() as i64);
    assert_eq!(y.abs() as u8, x.abs() as u8); // pair
    macro_rules! assert_eq { ($a:expr, $b:expr) => { () } }
    assert_eq!(0u32, x.abs() as u32);
}
fn main() {}
"""


def verify(folder, root, version, env, source=SOURCE):
    fixes = Counter()
    with patch.dict(os.environ, env):
        expected = driver(folder, source, {LINT}, edition=2018, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// always") or version == "1.51" and line.endswith("// hit"))
    if version == "1.51":
        for i, line in enumerate(source.splitlines(), 1):
            if line.endswith("// pair"):
                marked[i] += 2
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("one machine edit per primary", locations(expected),
            Counter(site for site, group in fixes.elements()
                    if len(group) == 1 and group[0][-1] == "MachineApplicable"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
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
            for version in ("1.50", "1.51"):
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
        # The served reversal leaves the manifest at 1.50.
        manifest.write_text(edits[-1][0])
        changed = SOURCE.replace("as Output; // hit", "as i64;")
        changed = changed.replace("assert_eq!(x.abs() as u32, 0u32); // hit", "assert_eq!(x.abs() as i64, 0i64);")
        edits = [(text, verify(folder, root, "1.51", env, text)) for text in (SOURCE, changed)]
        compare_served(BINARY, root, folder / "cache", root / "main.rs",
                       [*edits, edits[0]], clippy=True)
        if (root / "target").exists():
            raise ValueError("unexpected inspected package build output")


if __name__ == "__main__":
    main()
