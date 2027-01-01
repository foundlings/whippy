"""Compare panic sites grouped by enclosing standard Result function."""
from ordered_controls import reversal

LINT = "clippy::panic_in_result_fn"
SOURCE = """#![warn(clippy::panic_in_result_fn)]
type Outcome = Result<(), ()>;
fn fail() -> Outcome { panic!("failed") }
fn many(n: u8) -> Outcome { assert!(n > 0); assert_ne!(n, 2); Ok(()) }
fn closure() -> Outcome { let f = || panic!("oops"); f() }
fn equal(n: u8) -> Result<(), ()> { assert_eq!(n, 1); Ok(()) }
fn placeholder() -> Outcome { todo!() }
fn future() -> Outcome { unimplemented!() }
fn invalid() -> Outcome { unreachable!() }
fn debug(n: u8) -> Outcome { debug_assert!(n > 0); Ok(()) }
fn other() { panic!() }
fn constant() -> Outcome { const { if false { panic!() } }; Ok(()) }
mod custom {
    struct Result;
    fn f() -> Result { panic!() }
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('panic!("failed")', "Err(())")
    reversal(LINT, SOURCE, (3, 4, 5, 6), changed, (4, 5, 6))
