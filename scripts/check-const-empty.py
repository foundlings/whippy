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
mod shadows {
    struct String;
    impl String { fn new() -> Self { let _ = std::process::id(); Self } }
    fn string() -> String { String::new() }
    struct Vec;
    impl Vec { fn new() -> Self { let _ = std::process::id(); Self } }
    struct Batch { values: Vec }
    impl Batch { fn empty() -> Self { Self { values: Vec::new() } } }
}
#[clippy::msrv = "1.45"]
fn old() -> String { String::new() }
#[clippy::msrv = "1.46"]
fn boundary() -> String { String::new() }
impl Batch {
    #[clippy::msrv = "1.45"]
    fn old() -> Self { Self { values: Vec::new() } }
    #[clippy::msrv = "1.46"]
    fn boundary() -> Self { Self { values: Vec::new() } }
}
struct Allocated { values: Vec<String> }
impl Allocated { fn capacity() -> Self { Self { values: Vec::with_capacity(2) } } }
fn main() {}
"""

if __name__ == "__main__":
    reversal(
        LINT,
        SOURCE,
        (2, 5, 6, 10, 32, 37),
        SOURCE.replace(f"#![warn({LINT})]", f"#![allow({LINT})]"),
        applicability="MachineApplicable",
    )
