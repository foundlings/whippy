"""Compare written special IP constructors with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::ip_constant"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::ip_constant)]
use std::net::{Ipv4Addr, Ipv6Addr};
use std::net::Ipv4Addr as V4;
use std::net as net;
mod shadow {
    pub struct Ipv4Addr;
    impl Ipv4Addr { pub fn new(_: u8, _: u8, _: u8, _: u8) -> Self { Self } }
}
fn standard() {
    let _ = Ipv4Addr::new(127, 0, 0, 1); // expect localhost
    let _ = Ipv4Addr::new(0, 0, 0, 0); // expect unspecified
    let _ = Ipv4Addr::new(255, 255, 255, 255); // expect broadcast
    let _ = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1); // expect localhost
    let _ = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0); // expect unspecified
    let _ = net::Ipv4Addr::new(127, 0, 0, 1); // expect imported module
    let _ = V4::new(127, 0, 0, 1); // expect imported alias
    let _ = shadow::Ipv4Addr::new(127, 0, 0, 1); // local shadow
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
    marked = {(line_number, line.index("let _ = ") + len("let _ = ") + 1)
              for line_number, line in enumerate(lines, 1)
              if "// expect" in line}
    observed = {(site.line, site.column) for site, _ in findings}
    if observed != marked or findings.total() != len(marked):
        raise ValueError((marked, findings))
    return locations(findings)


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        expected = driver(reference, SOURCE, {LINT})
        expected_locations(SOURCE, expected)
        root = package(reference)
        ordinary = check(root, SOURCE, {LINT}, expected, messages=True)
        compat = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        default_allow = SOURCE.replace("#![warn(clippy::ip_constant)]\n", "")
        allow_expected = driver(reference, default_allow, {LINT})
        if allow_expected:
            raise ValueError(("default allow", allow_expected))
        check(root, default_allow, {LINT}, allow_expected)
        check(root, default_allow, {LINT}, allow_expected, clippy=True)
        report_rows = lambda report: Counter(
            (row["path"], row["line"], row["column"], row["severity"], row["message"])
            for row in report["diagnostics"] if row["code"] == LINT
        )
        require("default and Clippy profile parity", report_rows(ordinary), report_rows(compat))

        denied = SOURCE.replace("#![warn(clippy::ip_constant)]", "#![deny(clippy::ip_constant)]")
        denied_expected = driver(reference, denied, {LINT})
        check(root, denied, {LINT}, denied_expected)
        check(root, denied, {LINT}, denied_expected, clippy=True)
        if any(site.level != "error" for site in locations(denied_expected)):
            raise ValueError(denied_expected)

        suppressed = SOURCE.replace("fn standard() {", "#[allow(clippy::ip_constant)]\nfn standard() {")
        suppressed_expected = driver(reference, suppressed, {LINT})
        if suppressed_expected:
            raise ValueError(suppressed_expected)
        check(root, suppressed, {LINT}, suppressed_expected)
        check(root, suppressed, {LINT}, suppressed_expected, clippy=True)

        changed = SOURCE.replace("Ipv4Addr::new(127, 0, 0, 1); // expect localhost", "Ipv4Addr::new(127, 0, 0, 2); // nearby", 1)
        changed_expected = driver(reference, changed, {LINT})
        changed_ordinary = check(root, changed, {LINT}, changed_expected, messages=True)
        changed_compat = check(root, changed, {LINT}, changed_expected, messages=True, clippy=True)
        require("edited profile parity", report_rows(changed_ordinary), report_rows(changed_compat))
        edits(root, (SOURCE, ordinary), (changed, changed_ordinary), clippy=False)
        edits(root, (SOURCE, compat), (changed, changed_compat), clippy=True)
    print("Pinned special IP diagnostics, profiles, suppression and served reversal matched.")


if __name__ == "__main__":
    main()
