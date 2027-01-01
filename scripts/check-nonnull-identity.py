"""Compare identity-macro NonNull controls with the pinned driver and served reversals."""
from ordered_controls import reversal

LINT = "clippy::nonnull_unchecked_on_box_ptr"
SOURCE = r"""#![warn(clippy::nonnull_unchecked_on_box_ptr)]
use std::ptr::NonNull;
macro_rules! identity { ($value:expr) => { $value }; }
macro_rules! transformed { ($value:expr) => { { let held = $value; held } }; }
fn inspect() {
    let owned = Box::new(10);
    let _ = identity!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) });
    let owned = Box::new(11);
    let _ = unsafe { identity!(NonNull::new_unchecked(Box::into_raw(owned))) };
    let owned = Box::new(12);
    let _ = unsafe { NonNull::new_unchecked(identity!(Box::into_raw(owned))) };
    let owned = Box::new(13);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(identity!(owned))) };
    let owned = Box::new(14);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(transformed!(owned))) };
    let owned = Box::new(15);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(owned)) };
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Box::into_raw(owned)", "Box::into_non_null(owned)")
    reversal(LINT, SOURCE, (5, 7, 9, 11, 14), changed, (14,), applicability="MachineApplicable")
