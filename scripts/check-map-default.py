"""Compare written standard map/default chains at the pinned MSRV boundary."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::map_unwrap_or"
SOURCE = """#![warn(clippy::map_unwrap_or)]
#![allow(dead_code)]
struct Custom;
impl Custom {
    fn map(self, f: impl FnOnce(u16) -> u16) -> Self { let _ = f(0); self }
    fn unwrap_or_default(self) -> u16 { 0 }
}

fn plain(option: Option<u16>, result: Result<u16, ()>) {
    let _ = option.map(|value| value + 2).unwrap_or_default();
    let _ = result.map(|value| vec![value]).unwrap_or_default();
    let _ = option.map(|value| value > 2).unwrap_or_default();
    let _ = result.map(|value| value > 2).unwrap_or_default();
    let _ = Custom.map(|value| value + 2).unwrap_or_default();
}
#[clippy::msrv = "1.98.0"]
fn newer(option: Option<u16>) { let _ = option.map(|value| value + 5).unwrap_or_default(); }
#[clippy::msrv = "1.97.0"]
fn older(result: Result<u16, ()>) { let _ = result.map(|value| value + 5).unwrap_or_default(); }
fn main() {}
"""

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    for version, expected_lines in [("1.97.0", [17]), ("1.98.0", [10, 11, 17])]:
        for config in (folder / "clippy.toml", root / "clippy.toml"):
            config.write_text(f'msrv = "{version}"\n')
        expected = driver(folder, SOURCE, [LINT])
        require(f"driver sites at MSRV {version}", expected_lines,
                sorted(site.line for site in locations(expected).elements()))
        check(root, SOURCE, [LINT], expected, clippy=True)
