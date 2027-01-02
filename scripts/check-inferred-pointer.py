"""Compare address macros and inferred pointer chains with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::ptr_cast_constness"
SOURCE = """#![warn(clippy::ptr_cast_constness)]
fn addresses() {
    let mut local = 7u16;
    let _ = std::ptr::addr_of_mut!(local) as *const _;
    let _flip: *mut u16 = std::ptr::addr_of!(local) as *mut _;
    let _keep: *const u16 = std::ptr::addr_of!(local) as *const _;
    let _ = std::ptr::addr_of_mut!(local) as *const i8;
    #[allow(clippy::ptr_cast_constness)]
    let _ = std::ptr::addr_of_mut!(local) as *const _;
}
#[deny(clippy::ptr_cast_constness)]
fn chain() {
    let r = &4_u32;
    let _ptr: *mut u32 = r as *const _ as *mut _;
    let _same: *const u32 = r as *const _ as *const _;
    let _other: *mut u16 = r as *const u32 as *mut u16;
}
#[clippy::msrv = "1.64"]
fn old() {
    let mut local = 7u16;
    let _ = std::ptr::addr_of_mut!(local) as *const _;
}
fn main() {}
"""
EDITED = SOURCE.replace("addr_of_mut!(local) as *const _", "addr_of_mut!(local).cast_const()", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (4, 5, 14), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (5, 14), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = EDITED.replace("r as *const _ as *mut _", "(r as *const u32).cast_mut()")
            repaired = repaired.replace("addr_of!(local) as *mut _", "addr_of!(local).cast_mut()")
            clean = compare(folder, root, LINT, repaired, (), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (repaired, clean), clippy=profile)
