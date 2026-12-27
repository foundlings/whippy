#![warn(clippy::needless_update)]
struct Point { row: u32, col: u32 }
fn main() {
    let base = Point { row: 0, col: 0 };
    let _ = Point { row: 1, row: 2, ..base };
    let _ = Point { row: 1, unknown: 2, ..base };
    let _ = Missing { row: 1, col: 2, ..base };
    let _ = Point { row: 1, col: 2, ..base };
}
