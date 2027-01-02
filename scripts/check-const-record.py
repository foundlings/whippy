"""Compare record const eligibility with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![warn(clippy::missing_const_for_fn)]
struct Point { x: i32 }
impl Point {
    pub fn origin() -> Self { Self { x: 0 } }
    fn runtime() -> Self { Self { x: std::process::id() as i32 } }
    #[allow(clippy::missing_const_for_fn)]
    fn quiet() -> Self { Self { x: 4 } }
}
struct Slot<T> { item: Option<T> }
trait Limit {}
impl<T: Limit> Slot<T> {
    #[clippy::msrv = "1.60"]
    pub fn old() -> Self { Self { item: None } }
    #[clippy::msrv = "1.61"]
    pub fn current() -> Self { Self { item: None } }
}
impl<T> Slot<T> {
    #[clippy::msrv = "1.60"]
    fn empty() -> Self { Self { item: None } }
}
struct View<T: ?Sized + 'static> { item: Option<&'static T> }
impl<T: ?Sized + 'static> View<T> {
    #[clippy::msrv = "1.60"]
    fn blank() -> Self { Self { item: None } }
}
trait Factory { fn build() -> Self; }
impl Factory for Point { fn build() -> Self { Self { x: 1 } } }
fn main() {}
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (4, 15, 19, 24), default, applicability="MachineApplicable")
