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
struct Point { x: i32 }
impl Point { fn with(x: i32) -> Self { Self { x } } fn computed() -> Self { Self { x: std::process::id() as i32 } } }
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::missing_const_for_fn", SOURCE, (4, 5, 10), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
