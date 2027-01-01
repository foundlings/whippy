"""Check accessible fields in declaration order and retained rest tokens."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::rest_pattern_accessible_field)]
struct Data { z: i32, a: i32, b: i32 }
enum Mode { Active { z: i32, a: i32 }, Empty {} }
mod inner { pub struct Mixed { pub z: u8, hidden: u8, pub a: u8 } }
fn inspect(d: Data, m: Mode, h: inner::Mixed) {
    let Data { b, .. } = d;
    let Data { z: _, b: _, .. } = d;
    if let Mode::Active { .. } = m {}
    let inner::Mixed { .. } = h;
    Data { z: _, b: _, .. } = d;
    let inner::Mixed { z: _, a: _, .. } = h;
    let Data { a, b, z, .. } = d;
    if let Mode::Empty { .. } = m {}
    #[allow(clippy::rest_pattern_accessible_field)]
    let Data { .. } = d;
}
fn main() {}
"""

if __name__ == "__main__":
    changed = (SOURCE.replace("Data { b, ..", "Data { b, z: _, a: _")
               .replace("z: _, b: _, ..", "z: _, b: _, a: _")
               .replace("Active { ..", "Active { z: _, a: _")
               .replace("Mixed { ..", "Mixed { z: _, a: _, .."))
    reversal("clippy::rest_pattern_accessible_field", SOURCE, (6, 7, 8, 9, 10),
             changed, applicability="MachineApplicable")
