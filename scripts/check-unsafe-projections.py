"""Compare unsafe operations in projections against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::multiple_unsafe_ops_per_block)]
#[derive(Clone, Copy)]
union Value { bits: u32, number: f32 }
union Nested { value: Value }
struct Point { x: u32 }
union View<'a> { point: &'a Point }
fn main() {
    let v = Value { bits: 1 };
    let nested = Nested { value: v };
    let p = Point { x: 1 };
    let view = View { point: &p };
    unsafe { _ = &raw const (*&raw const v).bits; _ = &raw const (*&raw const v).bits; }
    unsafe { _ = &raw const view.point.x; _ = &raw const view.point.x; }
    unsafe { _ = &raw const v.bits; _ = &raw const v.bits; }
    unsafe { _ = &raw const nested.value.bits; _ = &raw const nested.value.bits; }
    unsafe { _ = &raw const view.point.x; _ = &raw const v.bits; }
    unsafe { _ = &raw const view.point; _ = &raw const view.point; }
}
"""

if __name__ == "__main__":
    reversal("clippy::multiple_unsafe_ops_per_block", SOURCE, (12, 13), SOURCE.replace("deny(", "allow("))
