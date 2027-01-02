"""Compare wildcard_imports with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::wildcard_imports"
SOURCE = """#![warn(clippy::wildcard_imports)]
mod outer {
    fn value() {}
    mod first {
        use super::*;
        fn call() { value(); }
    }
    mod second {
        use crate::outer::*;
        fn call() { value(); }
    }
    mod third { mod inner {
        use super::super::*;
        fn call() { value(); }
    }}
    mod shadow {
        use super::*;
        fn value() {}
        fn call() { value(); }
    }
    mod unused { use super::*; }
    #[cfg(test)]
    mod tests { use super::*; fn call(){ value(); } }
}
fn main() {}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (5, 9, 13), quiet, applicability='MachineApplicable')
