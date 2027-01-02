"""Compare abi const eligibility with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![warn(clippy::missing_const_for_fn)]
#[clippy::msrv = "1.62"]
unsafe extern "C" fn safe_boundary() {}
#[allow(missing_abi)]
extern fn implicit() {}
extern "C-unwind" fn unwind() {}
pub extern "system" fn platform() {}
extern "system-unwind" fn both() {}
#[clippy::msrv = "1.61"]
extern "C" fn old() {}
#[clippy::msrv = "1.82"]
extern "system" fn older() {}
unsafe extern "C" { fn imported(); }
extern "C" fn runtime() { println!("work"); }
#[allow(clippy::missing_const_for_fn)]
extern "C" fn quiet() {}
fn main() {}
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (3, 5, 6, 7, 8), default, applicability="MachineApplicable")
