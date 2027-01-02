"""Compare needless_collect cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::needless_collect)]
struct Bag<T>(Vec<T>);
impl<T> std::ops::Deref for Bag<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> { &self.0 }
}
impl<T> IntoIterator for Bag<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}
impl<T> FromIterator<T> for Bag<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self { Self(items.into_iter().collect()) }
}
fn inspect(values: &[i32]) {
    let _ = values.iter().collect::<Bag<_>>().is_empty();
    let _ = values.iter().collect::<Bag<_>>().contains(&&7);
    let _ = values.iter().collect::<Bag<_>>().capacity();
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::needless_collect", SOURCE, (16, 17), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
