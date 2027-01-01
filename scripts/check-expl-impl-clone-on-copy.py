"""Compare explicit Clone implementations on Copy types with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::expl_impl_clone_on_copy"

# Written independently from the upstream fixture. The positive implementations
# cover a unit struct, a lifetime-bearing struct, an array field, a function
# pointer field, and a generic type whose Clone bound makes the implementation
# eligible. The exclusions exercise the implementation's semantic guards.
CONTROLS = '''#![warn(clippy::expl_impl_clone_on_copy)]










#[derive(Copy)] struct Plain;
impl Clone for Plain {
    fn clone(&self) -> Self { Plain }
}






















#[derive(Copy)] struct Borrowed<'a>(&'a u8);
impl<'a> Clone for Borrowed<'a> {
    fn clone(&self) -> Self { Self(self.0) }
}









#[derive(Copy)] struct Array([u8; 65]);
impl Clone for Array {
    fn clone(&self) -> Self { Self(self.0) }
}









#[derive(Copy)] struct Callback(fn() -> !);
impl Clone for Callback {
    fn clone(&self) -> Self { Self(self.0) }
}


















#[derive(Copy)] struct Generic<T>(T);
impl<T: Clone> Clone for Generic<T> {
    fn clone(&self) -> Self { Self(self.0.clone()) }
}
#[allow(clippy::expl_impl_clone_on_copy)] #[derive(Copy)] struct AllowedType;
impl Clone for AllowedType {
    fn clone(&self) -> Self { *self }
}
#[derive(Copy)] struct ExpectedType;
#[expect(clippy::expl_impl_clone_on_copy)] impl Clone for ExpectedType {
    fn clone(&self) -> Self { *self }
}
#[derive(Copy)] #[expect(clippy::expl_impl_clone_on_copy)] struct ExpectedAdt;
impl Clone for ExpectedAdt {
    fn clone(&self) -> Self { *self }
}
#[derive(Copy)] struct AllowedImpl;
#[allow(clippy::expl_impl_clone_on_copy)] impl Clone for AllowedImpl {
    fn clone(&self) -> Self { *self }
}
union NotDerivable { value: u8 }
impl Clone for NotDerivable {
    fn clone(&self) -> Self { Self { value: 0 } }
}
struct NotCopy(String);
impl Clone for NotCopy {
    fn clone(&self) -> Self { Self(self.0.clone()) }
}
#[derive(Copy)] struct MissingBound<T>(T);
impl<T> Clone for MissingBound<T> {
    fn clone(&self) -> Self { unimplemented!() }
}
#[repr(packed)]
#[derive(Copy)] struct Packed<T>(T);
impl<T: Copy> Clone for Packed<T> {
    fn clone(&self) -> Self { *self }
}
#[derive(Copy, Clone)]
struct Derived;
fn main() {}
'''

DEFAULT = '''struct Quiet(f64);
impl Clone for Quiet {
    fn clone(&self) -> Self { Self(self.0) }
}
'''


def main():
    expected = (13, 39, 52, 65, 87)
    changed = CONTROLS.replace(
        "impl Clone for Plain {",
        "#[allow(clippy::expl_impl_clone_on_copy)] impl Clone for Plain {",
        1,
    )
    reversal(LINT, CONTROLS, expected, changed, expected[1:])

    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("pinned default silence", Counter(), driver(folder, DEFAULT, {LINT}))
        check(root, DEFAULT, {LINT}, Counter())


if __name__ == "__main__":
    main()
