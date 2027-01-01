"""Compare the MSRV guard on subtraction with the independent ilog guard."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import package

LINT = "clippy::manual_ilog2"
SOURCE = """#![warn(clippy::manual_ilog2)]
fn width(n: u16) {
    let _ = 15 - n.leading_zeros();
    let _ = n.ilog(2);
}
#[clippy::msrv = "1.66"]
fn older(n: u16) {
    let _ = 15 - n.leading_zeros();
    let _ = n.ilog(2);
}
#[clippy::msrv = "1.67"]
fn newer(n: u16) {
    let _ = 15 - n.leading_zeros();
}
fn main() {}
"""


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder, edition=2021)
        for version in ("1.66", "1.67", "1.66"):
            for base in (folder, root):
                (base / "clippy.toml").write_text(f'msrv = "{version}"\n')
            lines = (4, 9, 13) if version == "1.66" else (3, 4, 9, 13)
            compare(folder, root, LINT, SOURCE, lines, companions=0,
                    applicability="MachineApplicable")


if __name__ == "__main__":
    main()
