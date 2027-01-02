"""Compare standard library stability diagnostics with pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::incompatible_msrv)]
#[clippy::msrv = "1.3.0"]
fn inspect(entry: std::collections::hash_map::Entry<'_, u8, u8>) {
    assert_eq!(entry.key(), &1);
    assert!(core::iter::once_with(|| 8).next().is_some());
    macro_rules! emit {
        ($v:expr) => { let _ = core::iter::once_with(|| $v); };
    }
    emit!(1);
    macro_rules! unused {
        () => { let _ = std::iter::repeat_n(2, 3); };
    }
    assert!(Some(4).is_some());
}
#[clippy::msrv = "1.90.0"]
fn ok() { assert!(std::iter::repeat_n(9, 3).next().is_some()); }
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::incompatible_msrv", SOURCE, (4, 5, 7), SOURCE.replace("deny(", "allow("))
