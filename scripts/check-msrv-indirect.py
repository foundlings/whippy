"""Compare standard library stability diagnostics with pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::incompatible_msrv)]
#[clippy::msrv = "1.38.0"]
const fn size() -> usize {
    let measure = str::len;
    measure("abc")
}
#[clippy::msrv = "1.38.0"]
fn runtime() -> usize { let measure = str::len; measure("ok") }
#[clippy::msrv = "1.39.0"]
const fn supported() -> usize { let measure = str::len; measure("ok") }
const fn local(_: &str) -> usize { 1 }
#[clippy::msrv = "1.38.0"]
const fn shadow() -> usize { let measure = local; measure("ok") }
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::incompatible_msrv", SOURCE, (5,), SOURCE.replace("deny(", "allow("))
