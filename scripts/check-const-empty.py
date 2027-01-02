"""Compare empty standard constructor const eligibility with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![warn(clippy::missing_const_for_fn)]
fn string() -> String { String::new() }
struct Batch { values: Vec<String> }
impl Batch {
    fn empty() -> Self { Self { values: Vec::new() } }
    fn from_values(values: Vec<String>) -> Self { Self { values } }
}
struct Other { text: String, values: Vec<String> }
impl Other {
    fn with_text(text: String) -> Self {
        let values = Vec::new();
        Self { text, values }
    }
    fn with_extra(text: String) -> Self {
        let values = Vec::new();
        let _ = std::process::id();
        Self { text, values }
    }
}
struct Custom;
impl Custom { fn new() -> Self { Self } }
struct Allocated { values: Vec<String> }
impl Allocated { fn capacity() -> Self { Self { values: Vec::with_capacity(0) } } }
fn main() {}
"""

if __name__ == "__main__":
    reversal(
        LINT,
        SOURCE,
        (2, 5, 6, 14),
        SOURCE.replace(f"#![warn({LINT})]", f"#![allow({LINT})]"),
        applicability="MachineApplicable",
    )
