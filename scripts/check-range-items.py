"""Compare default range warnings and complete multipart suggestions."""
from ordered_controls import reversal

LINT = "clippy::needless_range_loop"
SOURCE = """static TABLE: [u16; 3] = [12, 9, 5];
const MORE: [u16; 3] = [1; 3];
struct Batch([u16; 3]);
fn read(batch: Batch) {
    for n in 0..3 { println!("{}", TABLE[n]); }
    for n in 0..3 { println!("{}", MORE[n]); }
    for n in 0..3 { let _ = batch.0[n]; }
    for n in 0..3 { let n = 1; let _ = MORE[n]; }
    for n in 0..3 { println!("{} {}", TABLE[n], MORE[n]); }
    let mut output = [0; 3];
    for n in 0..3 { output[n] = TABLE[n]; }
    #[allow(clippy::needless_range_loop)]
    for n in 0..3 { let _ = MORE[n]; }
}
struct Custom;
impl std::ops::Index<usize> for Custom {
    type Output = u16;
    fn index(&self, _: usize) -> &u16 { &9 }
}
fn unrelated(c: Custom) {
    for n in 0..3 { let _ = c[n]; }
}
fn main() {}
"""


def main():
    changed = SOURCE.replace("TABLE[n]);", "TABLE[0]);")
    reversal(LINT, SOURCE, (5, 6, 7), changed, (6, 7),
             applicability=("HasPlaceholders",) * 2)


if __name__ == "__main__":
    main()
