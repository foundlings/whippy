"""Compare tests_outside_test_module cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::tests_outside_test_module)]
fn main() {}
#[test]
fn smoke() {}
mod plain {
    #[test]
    fn nested() {}
}
#[cfg(test)]
mod guarded {
    mod inner {
        #[test]
        fn nested() {}
    }
}
#[cfg(test)]
#[test]
fn guarded_directly() {}
fn helper() {}
"""

if __name__ == "__main__":
    reversal("clippy::tests_outside_test_module", SOURCE, (4, 7), SOURCE.replace("deny(", "allow("),
             test=True)
