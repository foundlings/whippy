"""Check primary starts, borrowed projections, API exclusions and range limits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, locations, package, require

SOURCE = """#![allow(dead_code, unused_parens, unused_must_use)]
#![warn(clippy::manual_ok_err, clippy::verbose_bit_mask, clippy::ip_constant)]
#![warn(clippy::manual_dangling_ptr, clippy::redundant_allocation)]
#![warn(clippy::map_with_unused_argument_over_ranges)]
use std::rc::Rc;
pub fn exported(_: Rc<&mut u32>) {}
fn private(_: Rc<&mut u32>) {}
fn inspect(bits: u32) {
    let _ = ((bits & 63 == 0));
    let _ = (std::net::Ipv4Addr::new(127, 0, 0, 1));
    let _ = ((std::net::Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1)));
    let _ = (1 as *mut u8);
    let _ = (0..=340282366920938463463374607431768211455u128).map(|_| work());
    let _ = (1..=340282366920938463463374607431768211455u128).map(|_| work());
}
fn work() -> u32 { 5 }
#[clippy::msrv = "1.27"]
fn older() {
    let _ = (0..9).map(|_| work());
    let _ = (0..9).map(|_| 5);
}
#[clippy::msrv = "1.28"]
fn newer() { let _ = (0..9).map(|_| work()); }
fn shared(input: &Result<u8, ()>) -> Option<&u8> {
    match input { Ok(x) => Some(x), Err(_) => None }
}
fn unique(input: &mut Result<u8, ()>) -> Option<&mut u8> {
    match input { Ok(x) => Some(x), Err(_) => None }
}
fn coerced(input: &Result<[u8; 2], ()>) -> Option<&[u8]> {
    match input { Ok(x) => Some(x), Err(_) => None }
}
fn main() {}
"""
RANGE = "map_with_unused_argument_over_ranges"
SITES = [
    ("redundant_allocation", 7, 15),
    ("verbose_bit_mask", 9, 13),
    ("ip_constant", 10, 13),
    ("ip_constant", 11, 13),
    ("manual_dangling_ptr", 12, 13),
    (RANGE, 14, 13),
    (RANGE, 20, 13),
    (RANGE, 23, 22),
    ("manual_ok_err", 25, 5),
    ("manual_ok_err", 28, 5),
]


def main():
    expected = Counter(Finding("clippy::" + name, "main.rs", line, column, "warning")
                       for name, line, column in SITES)
    names = {site.lint for site in expected}
    with TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        findings = driver(reference, SOURCE, names)
        require("pinned boundaries", expected, locations(findings))
        for profile in (False, True):
            check(root, SOURCE, names, findings, clippy=profile)
    print("Primary starts, borrowed projections, exported API and range guards matched.")


if __name__ == "__main__":
    main()
