"""Compare reference-valued pointer casts and served reversals with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::ref_as_ptr"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::ref_as_ptr)]
fn inspect<T>(_: T) {}
macro_rules! hidden_cast { ($value:expr) => { $value as *const i32 } }
fn shared(parameter: &i32, text: &str, bytes: &[u8], pair: (&i32, &mut i32)) {
    let named: &i32 = parameter;
    let _ = named as *const i32;
    let _ = parameter as *const _;
    let _ = text as *const str;
    let _ = bytes as *const [u8];
    let _ = pair.0 as *const i32;
    let inferred: *const i32 = named as *const _;
    inspect(named as *const i32);
}
fn mutable(parameter: &mut i32, pair: (&i32, &mut [u8])) {
    let named: &mut i32 = parameter;
    let _ = named as *mut i32;
    let _ = pair.1 as *mut [u8];
    let inferred: *mut i32 = named as *mut _;
    inspect(named as *mut i32);
}
fn excluded(raw: *const i32, integer: usize, value: i32) {
    let _ = raw as *const i32;
    let _ = integer as *const i32;
    let _ = hidden_cast!(value);
}
#[clippy::msrv = "1.75"]
fn too_old(value: &i32) { let _ = value as *const i32; }
#[clippy::msrv = "1.76"]
fn at_boundary(value: &i32) { let _ = value as *const i32;
}
fn main() {}
"""


if __name__ == "__main__":
    lines = (7, 8, 9, 10, 11, 12, 13, 17, 18, 19, 20, 30)
    changed = SOURCE.replace("named as *const i32", "std::ptr::from_ref::<i32>(named)", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
