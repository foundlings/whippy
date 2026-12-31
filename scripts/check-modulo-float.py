"""Compare floating remainder controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::modulo_arithmetic"
TEXT = '''#![warn(clippy::modulo_arithmetic)] #![allow(clippy::eq_op)]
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
    changed = TEXT.replace("-4.0_f32 % 3.0_f32", "-4.0_f32 % -3.0_f32")
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        controls = []
        for text, lines in [(TEXT, (11, 12, 13, 14, 15, 16, 23, 24, 25, 26, 27)),
                            (changed, (11, 12, 14, 15, 16, 23, 24, 25, 26, 27))]:
            expected = Counter(Finding(LINT, "main.rs", line, 5 if line in (12, 24) else 13,
                                       "warning") for line in lines)
            reference = driver(folder, text, {LINT})
            require("pinned Clippy primary locations and levels", expected, locations(reference))
            controls.append((text, reference))
        for profile in (False, True):
            original, edited = [(text, check(root, text, {LINT}, reference, clippy=profile))
                                for text, reference in controls]
            edits(root, original, edited, clippy=profile)
    print("Floating remainder controls and served sign reversal matched both profiles")


if __name__ == "__main__":
    main()
