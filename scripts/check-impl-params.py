"""Compare placeholder edits for anonymous public function parameters."""
from ordered_controls import reversal

LINT = "clippy::impl_trait_in_params"
SOURCE = """#![warn(clippy::impl_trait_in_params)]
pub fn take(_: impl Copy) {}
pub fn pair<T: Clone>(_: T, _: impl Clone) {}
struct Holder;
impl Holder {
    pub fn show(_: impl std::fmt::Debug) {}
    pub fn convert<T>(_: T, _: impl Into<u8>) {}
    fn private(_: impl Clone) {}
}
fn hidden(_: impl Copy) {}
pub(crate) fn restricted(_: impl Copy) {}
pub fn make() -> impl Copy { 1 }
pub trait Api { fn consume(_: impl Copy); }
#[cfg(test)]
pub fn test_only(_: impl Copy) {}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("pub fn take", "fn take")
    reversal(LINT, SOURCE, (2, 3, 6, 7), changed, (3, 6, 7), applicability="HasPlaceholders")
