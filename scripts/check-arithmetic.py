"""Compare written arithmetic and precedence diagnostics with the pinned driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = tuple("clippy::" + name for name in (
    "modulo_one", "zero_divided_by_zero", "int_plus_one", "precedence",
    "precedence_bits", "decimal_bitwise_operands", "needless_parens_on_range_literals",
))
MODULO, ZERO, PLUS, PRECEDENCE, BITS, DECIMAL, RANGE = NAMES

SETUP = """#![allow(clippy::all, unused)]
#![deny(clippy::modulo_one)]
#![warn(clippy::zero_divided_by_zero, clippy::int_plus_one, clippy::precedence)]
#![warn(clippy::precedence_bits, clippy::decimal_bitwise_operands)]
#![warn(clippy::needless_parens_on_range_literals)]

#[derive(PartialEq, PartialOrd)]
struct Custom(i32);
impl std::ops::Rem<i32> for Custom {
    type Output = i32;
    fn rem(self, rhs: i32) -> i32 { self.0 % rhs }
}
impl std::ops::Add<i32> for Custom {
    type Output = Self;
    fn add(self, rhs: i32) -> Self { Self(self.0 + rhs) }
}
fn examples(signed: i32, mut value: u32, limit: u32, step: i32, other: f32) {
    const ONLY_ONE: u32 = 9 - 8;
    let _ = signed % step;
    let _ = (value % 1);
    let _ = signed % (-1);
    let _ = value % ONLY_ONE;
    let _ = value % 3;
    let _ = Custom(80) % 1;
    let _ = 3.0f32 % 1.0;
    let _ = (0e3_f32) / 0_0.0;
    let _ = 0.0 / 0.0f64;
    let _ = -0.0 / 0.0f32;
    let _ = 0.0 / other;
    let _ = 0.0 / 2.0;
    let _ = Custom(5) >= Custom(2) + 1;
    let _ = value >= 1 + limit;
    let _ = signed - 1 >= step;
    let _ = -1 + signed >= step;
    let _ = value >= (limit + 1);
    let _ = limit + 1 >= value;
    let _ = value > limit + 1;
    let _ = value + 4 << limit;
    let _ = value & limit * 7;
    let _ = (value + 4) << limit;
    let _ = value & (limit * 7);
    let _ = value << 2 | limit;
    let _ = (value << 2) | limit;
    let _ = value & limit | value;
    let _ = 29 & (/* mask */53_u32);
    value ^= -95i32 as u32;
    let _ = value | 0x29;
    let _ = value & 32;
    let _ = value & 63;
    let _ = value ^ 6;
    let _ = ('D')..=('S');
    let _ = 2..(limit);
    let _ = (-2)..(-7);
    let _ = (1.0)..(2.0);
    let _ = ..((72u32));
}
fn main() {}
"""

SUPPRESSED = """#[allow(
    clippy::modulo_one, clippy::zero_divided_by_zero, clippy::int_plus_one,
    clippy::precedence, clippy::precedence_bits, clippy::decimal_bitwise_operands,
    clippy::needless_parens_on_range_literals
)]
fn suppressed(value: u32, limit: u32) {
    let _ = value % 1;
    let _ = 0.0 / 0.0;
    let _ = value >= limit + 1;
    let _ = value + 4 << limit;
    let _ = value << 2 | limit;
    let _ = value | 29;
    let _ = (1)..2;
}
"""

SITES = (
    (MODULO, "let _ = (value % 1);", "(value", "error"),
    (MODULO, "let _ = signed % (-1);", "signed", "error"),
    (MODULO, "let _ = value % ONLY_ONE;", "value", "error"),
    (ZERO, "let _ = (0e3_f32) / 0_0.0;", "(0e3", "warning"),
    (ZERO, "let _ = 0.0 / 0.0f64;", "0.0", "warning"),
    (PLUS, "let _ = value >= 1 + limit;", "value", "warning"),
    (PLUS, "let _ = signed - 1 >= step;", "signed", "warning"),
    (PLUS, "let _ = -1 + signed >= step;", "-1", "warning"),
    (PRECEDENCE, "let _ = value + 4 << limit;", "value", "warning"),
    (PRECEDENCE, "let _ = value & limit * 7;", "value", "warning"),
    (BITS, "let _ = value << 2 | limit;", "value", "warning"),
    (DECIMAL, "let _ = 29 & (/* mask */53_u32);", "29", "warning"),
    (DECIMAL, "let _ = 29 & (/* mask */53_u32);", "53_u32", "warning"),
    (DECIMAL, "value ^= -95i32 as u32;", "95i32", "warning"),
    (RANGE, "let _ = ('D')..=('S');", "('D')", "warning"),
    (RANGE, "let _ = ('D')..=('S');", "('S')", "warning"),
    (RANGE, "let _ = (1.0)..(2.0);", "(2.0)", "warning"),
    (RANGE, "let _ = ..((72u32));", "((72u32))", "warning"),
)


OVERLOADED = (
    (MODULO, "let _ = Custom(80) % 1;", "Custom", "error"),
    (PLUS, "let _ = Custom(5) >= Custom(2) + 1;", "Custom", "warning"),
)


def pinned(text, sites=SITES):
    return Counter(
        Finding(code, "main.rs", line_number, line.index(primary) + 1, severity)
        for line_number, line in enumerate(text.splitlines(), 1)
        for code, statement, primary, severity in sites
        if line.strip() == statement
    )


def verify(directory):
    root = package(directory)
    original = SETUP + SUPPRESSED
    changed_setup = SETUP.replace("(value % 1)", "(value % 9)").replace(
        "let _ = value + 4 << limit;", "let _ = (value + 4) << limit;"
    ).replace("let _ = ('D')..=('S');", "let _ = 'D'..='S';")
    changed = changed_setup + SUPPRESSED
    before = driver(directory, original, NAMES)
    after = driver(directory, changed, NAMES)
    overloaded = pinned(SETUP, OVERLOADED)
    require("pinned original Clippy sites", pinned(SETUP) + overloaded, locations(before))
    require("pinned edited Clippy sites", pinned(changed_setup) + overloaded,
            locations(after))
    require("edited Clippy site count", len(SITES) + len(OVERLOADED) - 4, after.total())
    before = Counter({site: count for site, count in before.items() if site[0] not in overloaded})
    after = Counter({site: count for site, count in after.items() if site[0] not in overloaded})
    print(f"Clippy matched {before.total()} original and {after.total()} edited primitive sites"
          f" plus {overloaded.total()} excluded overloads", flush=True)
    cold = check(root, original, NAMES, before, messages=True, clippy=True)
    edited = check(root, changed, NAMES, after, messages=True, clippy=True)
    edits(root, (original, cold), (changed, edited))
    print("Arithmetic diagnostics and full served edit and reversal reports matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
