"""Compare implicit_hasher with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::implicit_hasher"
SOURCE = """#![deny(clippy::implicit_hasher)]
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hash};
pub trait Storage<T> {}
impl<K: Hash + Eq, V> Storage<u8> for HashMap<K, V> {}
impl Storage<u16> for (HashMap<u8, u32>,) {}
impl Storage<u32> for HashSet<String> {}
impl<S: BuildHasher> Storage<u64> for HashSet<String, S> {}
struct Custom<K,V>(K,V);
impl Storage<u8> for Custom<u8,u32> {}
trait Private {}
impl Private for HashSet<u8> {}
mod other { pub struct HashMap<K,V>(pub K,pub V); }
impl Storage<u8> for other::HashMap<u8,u8> {}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (5, 6, 7), SOURCE.replace("deny(", "allow("),
             applicability=("MaybeIncorrect", "MaybeIncorrect"))
