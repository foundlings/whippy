"""Compare explicit opt-in, default silence and daemon reversals with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::needless_pass_by_ref_mut"
SOURCE = """#![warn(clippy::needless_pass_by_ref_mut)]
async fn read(x: &mut i32) { println!("{:?}", x); }
async fn unused(x: i32, y: &mut i32) { println!("{:?}", x); }
async fn pair(a: &mut i32, b: &mut i32) { println!("{:?}", b); }
async fn change(x: &mut i32) { println!("{:?}", x); *x += 1; }
async fn forwarded(x: &mut i32) { change(x).await; }
#[allow(clippy::needless_pass_by_ref_mut)]
async fn quiet(x: &mut i32) { println!("{:?}", x); }
mod local {
    macro_rules! println { ($fmt:expr,$arg:expr) => { *$arg += 1 }; }
    async fn custom(x: &mut i32) { println!("{:?}", x); }
}
fn main() {}
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (2, 3, 4, 4), default, applicability="Unspecified")
