"""Compare floating remainder controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::modulo_arithmetic"
TEXT = '''#![warn(clippy::modulo_arithmetic)]
struct Custom(f32);
impl std::ops::Rem for Custom {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self { Self(self.0.rem_euclid(rhs.0)) }
}
fn main() {
    let a = 1.0_f32;
    let b = 2.0_f32;
    let mut c = 3.0_f32;
    let _ = a % b;
    c %= a;
    let _ = -4.0_f32 % 3.0_f32;
    let _ = 4.0_f32 % -3.0_f32;
    let _ = (1.0_f32 - 4.0_f32) % (1.0_f32 + 2.0_f32);
    let _ = (16777216.0_f32 - 16777217.0_f32) % -2.0_f32;
    let _ = -0.0_f32 % 2.0_f32;
    let _ = 4.0_f32 % 3.0_f32;
    let _ = Custom(1.0) % Custom(-2.0);
    let a = 1.0_f64;
    let b = 2.0_f64;
    let mut c = 3.0_f64;
    let _ = a % b;
    c %= a;
    let _ = -4.0_f64 % 3.0_f64;
    let _ = 4.0_f64 % -3.0_f64;
    let _ = (1.0_f64 - 4.0_f64) % (1.0_f64 + 2.0_f64);
    let _ = (16777216.0_f64 - 16777217.0_f64) % -2.0_f64;
    let _ = -0.0_f64 % 2.0_f64;
    let _ = 4.0_f64 % 3.0_f64;
}
'''


def main():
    Path("scratch").mkdir(exist_ok=True)
    with TemporaryDirectory(dir="scratch") as temporary:
        expected_sites = [(12, 13), (13, 5), (14, 13), (15, 13), (16, 13),
                          (17, 13), (24, 13), (25, 5), (26, 13), (27, 13),
                          (28, 13)]
        expected = Counter(Finding(LINT, "main.rs", line, column, "warning")
                           for line, column in expected_sites)
        for profile in ("default", "clippy"):
            directory = Path(temporary) / profile
            directory.mkdir(parents=True)
            root = package(directory)
            reference = driver(directory, TEXT, {LINT})
            require("pinned Clippy primary locations and levels", expected,
                    locations(reference))
            check(root, TEXT, {LINT}, reference, clippy=profile == "clippy")
            changed = TEXT.replace("-4.0_f32 % 3.0_f32", "-4.0_f32 % -3.0_f32")
            edits(root, TEXT, changed, clippy=profile == "clippy")


if __name__ == "__main__":
    main()
