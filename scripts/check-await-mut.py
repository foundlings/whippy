"""Compare needless_pass_by_ref_mut with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::needless_pass_by_ref_mut"
SOURCE = """#![deny(clippy::needless_pass_by_ref_mut)]
async fn left(a: &mut i32, b: &mut u32) {
    async { *b += 1; }.await;
}
async fn right(a: &mut i32, b: &mut u32) {
    async { *a += 1; }.await;
}
async fn both(a: &mut i32, b: &mut u32) {
    async { *a += 1; *b += 1; }.await;
}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (2, 5), SOURCE.replace("deny(", "allow("),
             applicability="Unspecified")
