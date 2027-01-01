"""Compare clippy::nonnull_unchecked_on_box_ptr with the pinned driver and served reversals."""
from ordered_controls import reversal

LINT = "clippy::nonnull_unchecked_on_box_ptr"
SOURCE = """use std::ptr::NonNull;
macro_rules! pass { ($val:expr) => { $val }; }
fn inspect() {
    let owned = Box::new(10);
    let _ = pass!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) });
    let owned = Box::new(11);
    let _ = unsafe { pass!(NonNull::new_unchecked(Box::into_raw(owned))) };
    let owned = Box::new(12);
    let _ = unsafe { NonNull::new_unchecked(pass!(Box::into_raw(owned))) };
    let owned = Box::new(13);
    let _ = unsafe { NonNull::new_unchecked(pass!(Box::into_raw(pass!(owned)))) };
}
macro_rules! discard { ($v:expr) => { std::ptr::dangling_mut::<i32>() }; }
macro_rules! shift { ($v:expr) => { $v.wrapping_add(0) }; }
struct Fake;
impl Fake { unsafe fn new_unchecked(_: *mut i32) -> Self { Self } }
fn excluded() {
    let _ = unsafe { Fake::new_unchecked(pass!(Box::into_raw(Box::new(5)))) };
    let _ = unsafe { NonNull::new_unchecked(discard!(Box::into_raw(Box::new(7)))) };
    let _ = unsafe { NonNull::new_unchecked(shift!(Box::into_raw(Box::new(2)))) };
    #[allow(clippy::nonnull_unchecked_on_box_ptr)]
    let _ = pass!(unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(3))) });
}
fn main() {}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("pass!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) })",
                             "Box::into_non_null(owned)")
    reversal(LINT, SOURCE, (5, 7, 9, 11), changed, (7, 9, 11),
             applicability="MachineApplicable")
