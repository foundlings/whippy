"""Compare written shared reference bindings with the pinned Clippy driver."""
from ordered_controls import reversal

LINT = "clippy::ref_binding_to_reference"
SOURCE = '''#![warn(clippy::ref_binding_to_reference)]
fn option(value: Option<&i32>) {
    if let Some(ref item) = value {
        let _: &&i32 = item;
    }
}
fn closure(value: &&i32) {
    let _ = |&ref item: &&i32| {
        let _: &&i32 = item;
    };
}
fn parameter(&ref item: &&i32) {
    let _: &&i32 = item;
    *item;
}
trait Method {
    fn method(&ref item: &&i32) {
        let _: &&i32 = item;
    }
}
struct Impl;
impl Method for Impl {
    fn method(&ref item: &&i32) {
        let _: &&i32 = item;
    }
}
fn excluded(value: Option<&i32>) {
    if let Some(ref item) = value { let _ = *item; }
    macro_rules! generated { ($name:ident) => { let ref $name = 1; }; }
    generated!(item);
}
'''

if __name__ == "__main__":
    before = "ref item"
    changed = SOURCE.replace(before, "item", 1)
    reversal(LINT, SOURCE, (3, 8, 12, 17, 23), changed,
             (8, 12, 17, 23), applicability="MachineApplicable")
