"""Compare written wildcard lets with nameable and opaque types."""
from ordered_controls import reversal

LINT = "clippy::let_underscore_untyped"
SOURCE = """#![warn(clippy::let_underscore_untyped)]
fn hidden() -> impl Copy { 5 }
fn identity<T>(x: T) -> T { x }
fn boxed() -> Box<dyn std::fmt::Debug> { Box::new(3) }
fn main() {
    let _ = 3;
    let _ = identity(42);
    let _ = &7;
    let _ = Ok::<u8, ()>(1);
    let _ = boxed();
    let _ = hidden();
    let _ = || 4;
    let _: i32 = 0;
    _ = 5;
    #[allow(clippy::let_underscore_untyped)]
    let _ = 8;
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("let _ = 3;", "let _: i32 = 3;")
    reversal(LINT, SOURCE, (6, 7, 8, 9, 10), changed, (7, 8, 9, 10))
