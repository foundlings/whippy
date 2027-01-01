"""Check fixed-width subtraction and base-two logarithms against the driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::manual_ilog2"
SOURCE = """#![warn(clippy::manual_ilog2)]
fn bits(byte: u8, wide: u128, signed: i64, native: usize) {
    let _ = 7 - byte.leading_zeros();
    let _ = 127 - wide.leading_zeros();
    let _ = signed.ilog(2);
    let _ = native.ilog(2);
    let _ = 8 - byte.leading_zeros();
    let _ = 63 - signed.leading_zeros();
    let _ = 63 - native.leading_zeros();
    let _ = byte.ilog(3);
    const BASE: u8 = 2;
    let _ = byte.ilog(BASE);
    #[allow(clippy::manual_ilog2)]
    let _ = byte.ilog(2);
}
struct Other;
impl Other {
    fn ilog(&self, _: u8) -> u32 { 0 }
    fn leading_zeros(&self) -> u32 { 0 }
}
fn custom(x: Other) {
    let _ = 31 - x.leading_zeros();
    let _ = x.ilog(2);
}
fn referenced(input: &u32) {
    let _ = input.ilog(2);
    let _ = 31 - input.leading_zeros();
}
fn main() {}
"""


def main():
    changed = SOURCE.replace("7 - byte.leading_zeros()", "byte.ilog2()")
    reversal(LINT, SOURCE, (3, 4, 5, 6, 26), changed, (4, 5, 6, 26),
             applicability="MachineApplicable")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
