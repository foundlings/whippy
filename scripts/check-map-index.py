"""Check or_fun_call against pinned Clippy and served reversals."""
LINT = "clippy::or_fun_call"
SOURCE = """#![deny(clippy::or_fun_call)]
use std::collections::{HashMap, BTreeMap};
fn lookup(value: Option<u32>, h: HashMap<u8,u32>, b: BTreeMap<u8,u32>, v: Vec<u32>) {
    let _ = value.unwrap_or(h[&1]);
    let _ = value.unwrap_or(b[&2]);
    let _ = value.unwrap_or(v[0]);
    let _ = value.unwrap_or([3,4][0]);
    let _ = value.unwrap_or_else(|| h[&2]);
}
fn main() {}
"""


if __name__ == "__main__":
    from ordered_controls import reversal

    reversal(LINT, SOURCE, (4, 5), SOURCE.replace("deny(", "allow("), applicability="HasPlaceholders")
