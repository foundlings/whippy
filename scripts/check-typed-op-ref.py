"""Compare typed right-operand op_ref controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::op_ref"
NAMES = {LINT}
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::op_ref)]
use std::ops::{BitAnd, Mul};
fn literals() { let _ = &1 - &2; // site: both
}
#[derive(Copy, Clone)] struct Y(i32);
impl BitAnd for Y { type Output = Y; fn bitand(self, rhs: Y) -> Y { Y(self.0 & rhs.0) } }
impl BitAnd<&Y> for Y { type Output = Y; fn bitand(self, rhs: &Y) -> Y { Y(self.0 & rhs.0) } }
fn copied_and(left: Y, right: Y) { let _ = left & &right; // site: right
}
struct X(i32);
impl BitAnd for X { type Output = X; fn bitand(self, rhs: X) -> X { X(self.0 & rhs.0) } }
impl BitAnd<&X> for X { type Output = X; fn bitand(self, rhs: &X) -> X { X(self.0 & rhs.0) } }
fn non_copy(left: X, right: X) { let _ = left & &right; }
struct OnlyRef;
impl BitAnd<&OnlyRef> for OnlyRef { type Output = OnlyRef; fn bitand(self, _: &OnlyRef) -> OnlyRef { self } }
fn absent_value_impl(left: OnlyRef, right: OnlyRef) { let _ = left & &right; }
#[derive(Copy, Clone)] struct A(i32);
#[derive(Copy, Clone)] struct B(i32);
impl Mul<&A> for B { type Output = i32; fn mul(self, rhs: &A) -> i32 { self.0 * rhs.0 } }
impl Mul<A> for B { type Output = i32; fn mul(self, rhs: A) -> i32 { self * &rhs } }
impl Mul<&A> for A { type Output = i32; fn mul(self, rhs: &A) -> i32 { self.0 * rhs.0 } }
impl Mul<A> for A {
    type Output = i32;
    fn mul(self, rhs: A) -> i32 {
        let one = B(1);
        let _ = one * &self; // site: right
        let two = 2;
        let three = 3;
        let _ = two + &three; // site: right
        self * &rhs;
    }
}
#[allow(clippy::op_ref)]
fn allowed(left: Y, right: Y) { let _ = left & &right; }
#[expect(clippy::op_ref)]
fn expected(left: Y, right: Y) { let _ = left & &right; }
#[deny(clippy::op_ref)]
fn denied(left: Y, right: Y) { let _ = left & &right; } // site: deny-right
fn main() {}
'''
EDITED = SOURCE.replace("let _ = left & &right; // site: right",
                        "let _ = left & right;", 1)


def expected_sites(source):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if "// site:" not in line:
            continue
        expression = line.partition("// site:")[0].split("let _ = ", 1)[-1].strip()
        expression = expression.removesuffix(";")
        level = "error" if "deny-right" in line else "warning"
        expected[Finding(LINT, "main.rs", line_number,
                         line.index(expression) + 1, level)] += 1
    return expected


def main():
    for edition in (2021, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder, edition=edition)
            source_states = []
            for source in (SOURCE, EDITED):
                original = driver(folder, source, NAMES, edition=edition)
                require("independent operator sites", expected_sites(source),
                        locations(original))
                for profile in (False, True):
                    report = check(root, source, NAMES, original, clippy=profile)
                    source_states.append((profile, source, report))
            for profile in (False, True):
                states = [(source, report) for selected, source, report in source_states
                          if selected == profile]
                edits(root, *states, clippy=profile)


if __name__ == "__main__":
    main()
