"""Compare identity-macro NonNull controls with the pinned driver and served reversals."""
from ordered_controls import reversal

LINT = "clippy::nonnull_unchecked_on_box_ptr"
SOURCE = r"""use std::ptr::NonNull;
macro_rules! pass { ($val:expr) => { $val }; }
fn inspect() {
    let owned = Box::new(10);
    let _ = pass!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) });
    let owned = Box::new(11);
    let _ = unsafe { pass!(NonNull::new_unchecked(Box::into_raw(owned))) };
    let owned = Box::new(12);
    let _ = unsafe { NonNull::new_unchecked(pass!(Box::into_raw(owned))) };
    let owned = Box::new(13);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(pass!(owned))) };
    macro_rules! transformed { ($val:expr) => {{ let held = $val; held }}; }
    let owned = Box::new(14);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(transformed!(owned))) };
    let owned = Box::new(15);
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(owned)) };
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE
    for expression in (
        "pass!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) })",
        "unsafe { pass!(NonNull::new_unchecked(Box::into_raw(owned))) }",
        "unsafe { NonNull::new_unchecked(pass!(Box::into_raw(owned))) }",
        "unsafe { NonNull::new_unchecked(Box::into_raw(pass!(owned))) }",
    ):
        changed = changed.replace(expression, "Box::into_non_null(owned)")
    reversal(LINT, SOURCE, (5, 7, 9, 11), changed, (), applicability="MachineApplicable")
