"""Compare minimum versions and primitive widths for lossless runtime casts."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::cast_lossless"
SOURCE = """#![warn(clippy::cast_lossless)]
#![allow(dead_code)]
type Output = f64;
type Switch = bool;

fn runtime(value: Switch, small: u16, wide: u32, float: f32, index: usize) {
    let _ = value as isize;
    let _ = small as f32;
    let _ = wide as Output;
    let _ = float as f64;
    let _ = small as u64;
    let _ = wide as f32;
    let _ = index as f64;
}
const fn const_cast(value: u16) -> f32 { value as f32 }
#[clippy::msrv = "1.28.0"]
fn newer(value: Switch) { let _ = value as u8; }
#[clippy::msrv = "1.27.0"]
fn older(value: Switch) { let _ = value as u8; }
fn main() {}
"""

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    for version, expected_lines in [("1.27.0", [8, 9, 10, 11, 17]), ("1.28.0", [7, 8, 9, 10, 11, 17])]:
        for config in (folder / "clippy.toml", root / "clippy.toml"):
            config.write_text(f'msrv = "{version}"\n')
        expected = driver(folder, SOURCE, [LINT])
        require(f"driver sites at MSRV {version}", expected_lines,
                sorted(site.line for site in locations(expected).elements()))
        check(root, SOURCE, [LINT], expected, clippy=True)
