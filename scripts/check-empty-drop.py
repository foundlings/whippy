"""Compare empty standard destructors with custom traits and nonempty bodies."""
from ordered_controls import reversal

LINT = "clippy::empty_drop"
SOURCE = """#![warn(clippy::empty_drop)]
struct A;
impl Drop for A { fn drop(&mut self) {} }
struct B;
impl std::ops::Drop for B { fn drop(&mut self) { { {} } } }
struct C;
impl Drop for C { fn drop(&mut self) { println!("drop"); } }
struct D;
#[allow(clippy::empty_drop)]
impl Drop for D { fn drop(&mut self) {} }
mod custom {
    trait Drop { fn drop(&mut self); }
    struct E;
    impl Drop for E { fn drop(&mut self) {} }
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("self) {}", "self) { println!(\"active\"); }", 1)
    reversal(LINT, SOURCE, (3, 5), changed, (5,), applicability="MaybeIncorrect")
