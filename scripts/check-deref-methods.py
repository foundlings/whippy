"""Compare written dereference calls, reborrows and qualified calls."""
from ordered_controls import reversal

LINT = "clippy::explicit_deref_methods"
SOURCE = """#![warn(clippy::explicit_deref_methods)]
use std::ops::{Deref, DerefMut};
struct Wrapper(String);
impl Deref for Wrapper {
    type Target = str;
    fn deref(&self) -> &str { self.0.deref() }
}
struct Custom;
impl Custom { fn deref(&self) -> u8 { 1 } }
fn identity(x: &str) -> &str { x }
fn check(a: &mut String) {
    let _: &str = a.deref();
    let _: &mut str = a.deref_mut();
    let _ = identity(a).deref();
    let _ = format!("{} {}", a.deref(), a.deref());
    println!("{}", a.deref());
    let _ = a.deref().len();
    let _ = Custom.deref();
    let list = vec![2u32];
    let _ = list.deref()[0];
    let _ = &Deref::deref(&"text");
    let mut owned = String::new();
    let _ = DerefMut::deref_mut(&mut owned);
    let w = Wrapper(String::new());
    let _ = Wrapper::deref(&w);
    let _ = <Wrapper as Deref>::deref(&w);
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (12, 13, 14, 15, 15, 16, 21, 23)
    changed = SOURCE.replace("a.deref()", "&*a", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
