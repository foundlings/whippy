#![warn(clippy::needless_update)]
#![allow(dead_code)]
struct Point { row: u32, col: u32 }
type Alias = Point;
#[non_exhaustive]
struct Open { row: u32, col: u32 }
fn main() {
    let base = Point { row: 0, col: 0 };
    let _ = Point { row: 1, col: 2, ..base };
    let row = 4;
    let col = 5;
    let _ = Point { col, row, ..base };
    #[deny(clippy::needless_update)]
    let _ = Alias { row, col: 5, ..base };
    let _ = Point { row, ..base };
    let _ = Point { ..base };
    #[allow(clippy::needless_update)]
    let _ = Point { row, col, ..base };
    let open = Open { row, col };
    let _ = Open { row, col, ..open };
}
