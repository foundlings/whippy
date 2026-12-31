"""Compare written special IP constructors with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::ip_constant"
SOURCE = '''#![allow(dead_code)]
use std::net::{Ipv4Addr, Ipv6Addr};
mod net { pub use std::net::{Ipv4Addr, Ipv6Addr}; }
fn standard() {
    let _ = Ipv4Addr::new(127, 0, 0, 1); // expect localhost
    let _ = Ipv4Addr::new(0, 0, 0, 0); // expect unspecified
    let _ = Ipv4Addr::new(255, 255, 255, 255); // expect broadcast
    let _ = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1); // expect localhost
    let _ = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0); // expect unspecified
    let _ = net::Ipv4Addr::new(127, 0, 0, 1); // expect imported module
    let _ = Ipv4Addr::new(127, 0, 0, 2); // nearby
    let _ = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 2); // nearby
    let _ = Ipv4Addr::new(10, 0, 0, 1); // nonspecial
    let x = 127;
    let _ = Ipv4Addr::new(x, 0, 0, 1); // nonliteral
}
struct Custom;
impl Custom { fn new(_: u8, _: u8, _: u8, _: u8) -> Self { Self } }
fn custom() { let _ = Custom::new(127, 0, 0, 1); }
fn main() {}
'''


def expected_locations(source, findings):
    lines = source.splitlines()
    marked = {(line_number, line.index("Ipv") + 1)
              for line_number, line in enumerate(lines, 1)
              if "// expect" in line and "Ipv" in line}
    observed = {(site.line, site.column) for site, _ in findings}
    if observed != marked or findings.total() != len(marked):
        raise ValueError((marked, findings))
    return locations(findings)


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        expected = driver(reference, SOURCE, {LINT})
        want = expected_locations(SOURCE, expected)
        root = package(reference)
        ordinary = check(root, SOURCE, {LINT}, expected, messages=True)
        compat = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        require("default and Clippy profile parity", locations(expected), locations(compat))

        denied = SOURCE.replace("#![allow(dead_code)]", "#![allow(dead_code)]\n#![deny(clippy::ip_constant)]")
        denied_expected = driver(reference, denied, {LINT})
        denied_rows = check(root, denied, {LINT}, denied_expected, clippy=True)
        if any(site.level != "error" for site in locations(denied_expected)):
            raise ValueError(denied_expected)

        suppressed = SOURCE.replace("fn standard() {", "#[allow(clippy::ip_constant)]\nfn standard() {")
        suppressed_expected = driver(reference, suppressed, {LINT})
        if suppressed_expected:
            raise ValueError(suppressed_expected)
        check(root, suppressed, {LINT}, suppressed_expected)

        changed = SOURCE.replace("Ipv4Addr::new(127, 0, 0, 1); // expect localhost", "Ipv4Addr::new(127, 0, 0, 2); // nearby", 1)
        changed_expected = driver(reference, changed, {LINT})
        check(root, changed, {LINT}, changed_expected, clippy=True)
        edits(root, (SOURCE, ordinary), (changed, changed_expected), clippy=True)
    print("Pinned special IP diagnostics, profiles, suppression and served reversal matched.")


if __name__ == "__main__":
    main()
