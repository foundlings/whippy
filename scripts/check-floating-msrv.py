"""Check scope and stability boundaries for approximate numeric constants."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = """fn main() {
    let _ = 3.321_928_f64;
}
#[clippy::msrv = "1.42.0"]
mod older {
    fn quiet() {
        let _ = 3.321_928_f64;
        let _ = 3.141_592_f32;
        let _ = 0.301_029_99_f64;
    }
    #[clippy::msrv = "1.43"]
    fn override_at_threshold() {
        let _ = 3.321_928_f64;
        let _ = 0.301_029_99_f64;
    }
    fn still_quiet() {
        let _ = 3.321_928_f64;
    }
}
#[clippy::msrv = "1.44.0"]
fn newer() {
    let _ = 3.321_928_f64;
}
#[clippy::msrv = "1.46"]
fn pre_tau() {
    let _ = 6.283_185_f64;
}
#[clippy::msrv = "1.47.0"]
fn at_tau() {
    let _ = 6.283_185_f64;
}
#[clippy::msrv = "1.93.0"]
fn pre_new_constants() {
    let _ = 1.618_034_f64;
    let _ = 0.577_216_f64;
}
#[clippy::msrv = "1.94"]
fn at_new_constants() {
    let _ = 1.618_034_f64;
    let _ = 0.577_216_f64;
}
"""
APPROX = "clippy::approx_constant"
NAMES = {APPROX}
CHANGED = SOURCE.replace('"1.42.0"', '"1.43.0"', 1)


def pinned(line, column=13):
    return Finding(APPROX, "main.rs", line, column, "error")


EXPECTED = Counter([
    pinned(2), pinned(8, 17), pinned(13, 17), pinned(14, 17),
    pinned(22), pinned(30), pinned(39), pinned(40),
])
ADDED = Counter([pinned(7, 17), pinned(9, 17), pinned(17, 17)])


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        first = driver(root, SOURCE, NAMES)
        second = driver(root, CHANGED, NAMES)
        require("pinned original MSRV controls", EXPECTED, locations(first))
        require("pinned edited MSRV controls", EXPECTED + ADDED, locations(second))
        original = check(root, SOURCE, NAMES, first)
        changed = check(root, CHANGED, NAMES, second)
        check(root, SOURCE, NAMES, first, clippy=True)
        check(root, CHANGED, NAMES, second, clippy=True)
        edits(root, (SOURCE, original), (CHANGED, changed))
        print(f"Floating MSRV controls matched at {EXPECTED.total()} original and "
              f"{(EXPECTED + ADDED).total()} edited sites")
