"""Compare floating remainder controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, locations, package, require

LINT = "clippy::modulo_arithmetic"
TEXT = '''#![warn(clippy::modulo_arithmetic)]
pub fn f32_cases(a: f32, b: f32, mut c: f32) {
    let _ = a % b;
    c %= a;
    let _ = -4.0_f32 % 3.0_f32;
    let _ = 4.0_f32 % -3.0_f32;
    let _ = (1.0_f32 - 4.0_f32) % (1.0_f32 + 2.0_f32);
    let _ = (1.0_f32 + -1.0_f32) % -2.0_f32;
    let _ = -0.0_f32 % 2.0_f32;
    let _ = 4.0_f32 % 3.0_f32;
    let _ = -4.0_f32 % -3.0_f32;
    let _ = 1.0_f32 % 0.0_f32;
}
pub fn f64_cases(a: f64, b: f64, mut c: f64) {
    let _ = a % b;
    c %= a;
    let _ = -4.0_f64 % 3.0_f64;
    let _ = 4.0_f64 % -3.0_f64;
    let _ = (1.0_f64 - 4.0_f64) % (1.0_f64 + 2.0_f64);
    let _ = (1.0_f64 + -1.0_f64) % -2.0_f64;
    let _ = -0.0_f64 % 2.0_f64;
    let _ = 4.0_f64 % 3.0_f64;
    let _ = -4.0_f64 % -3.0_f64;
    let _ = 1.0_f64 % 0.0_f64;
}
'''


def main():
    with TemporaryDirectory() as temporary:
        controls = []
        expected_sites = [(3, 13), (4, 7), (5, 13), (6, 13), (7, 13),
                          (8, 13), (13, 13), (14, 7), (15, 13), (16, 13),
                          (17, 13), (18, 13)]
        expected = Counter(Finding(LINT, "main.rs", line, column, "warning")
                           for line, column in expected_sites)
        for profile in ("default", "clippy"):
            directory = Path(temporary) / profile
            directory.mkdir()
            root = package(directory)
            reference = driver(directory, TEXT, {LINT})
            require("pinned Clippy primary locations and levels", expected,
                    locations(reference))
            controls.append((root, reference, profile == "clippy"))
        for root, reference, clippy in controls:
            check(root, TEXT, {LINT}, reference, clippy=clippy)


if __name__ == "__main__":
    main()
