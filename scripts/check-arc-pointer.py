"""Compare arc_with_non_send_sync with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::arc_with_non_send_sync"
SOURCE = """use std::sync::Arc;
fn main() {
    let _ = Arc::new(&7 as *const i32);
    let _ = Arc::new(&mut 8 as *mut i32);
    let _ = Arc::new(&9);
    let _ = local::Arc::new(&7 as *const i32);
    #[allow(clippy::arc_with_non_send_sync)]
    let _ = Arc::new(&7 as *const i32);
}
mod local { pub struct Arc; impl Arc { pub fn new(_: *const i32) -> Self { Self } } }
"""

if __name__ == "__main__":
    changed = SOURCE.replace("&7 as *const i32", "7", 1).replace("&mut 8 as *mut i32", "8")
    reversal(LINT, SOURCE, (3, 4), changed, applicability=None)
