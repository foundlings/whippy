"""Compare ptr_cast_constness diagnostics and edits across a change and reversal."""
from ordered_controls import reversal

LINT = "clippy::ptr_cast_constness"
SOURCE = """#![warn(clippy::ptr_cast_constness)]
use std::ptr;
fn main() {
    let _ = ptr::null::<i16>() as *mut i16;
    let _ = ptr::null_mut::<u64>() as *const u64;
    let _ = ptr::null::<u16>().cast_mut();
    let _ = ptr::null_mut::<i64>().cast_const();
    let _ = ptr::null::<i16>() as *mut u16;
    #[allow(clippy::ptr_cast_constness)]
    let _ = ptr::null::<i16>() as *mut i16;
    let _ = custom::null::<u8>().cast_mut();
}
mod custom { pub fn null<T>() -> *const T { std::ptr::null() } }
"""

if __name__ == "__main__":
    changed = (
        SOURCE.replace("ptr::null::<i16>() as *mut i16", "ptr::null_mut::<i16>()")
        .replace("ptr::null_mut::<u64>() as *const u64", "ptr::null::<u64>()")
        .replace("ptr::null::<u16>().cast_mut()", "ptr::null_mut::<u16>()")
        .replace("ptr::null_mut::<i64>().cast_const()", "ptr::null::<i64>()")
    )
    reversal(LINT, SOURCE, (4, 5, 6, 7), changed, applicability="MachineApplicable")
    changed_types = (
        SOURCE.replace("as *mut i16", "as *mut i8")
        .replace("as *const u64", "as *const u8")
        .replace("().cast_mut()", "()")
        .replace("().cast_const()", "()")
    )
    reversal(LINT, SOURCE, (4, 5, 6, 7), changed_types, applicability="MachineApplicable")
