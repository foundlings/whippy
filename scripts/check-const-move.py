"""Compare missing_const_for_fn cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::missing_const_for_fn)]
struct Batch { values: Vec<String> }
impl Batch {
    pub fn wrap(values: Vec<String>) -> Self { Self { values } }
    fn named(items: Vec<String>) -> Self { Self { values: items } }
    fn clone_from_ref(items: &Vec<String>) -> Self { Self { values: items.clone() } }
    fn discarded(values: Vec<String>) -> Self { Self { values: Vec::new() } }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::missing_const_for_fn", SOURCE, (4, 5), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
