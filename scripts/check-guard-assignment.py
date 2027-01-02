"""Compare significant_drop_in_scrutinee with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::significant_drop_in_scrutinee"
SOURCE = """#![deny(clippy::significant_drop_in_scrutinee)]
use std::sync::Mutex;
struct Data { id: u32 }
fn main() {
    let lock = Mutex::new(Data { id: 1 });
    let mut n = 0;
    match lock.lock().unwrap().id = n { _ => {} }
    match n = lock.lock().unwrap().id { _ => {} }
    match lock.lock().unwrap().id += 1 { _ => {} }
    match n += lock.lock().unwrap().id { _ => {} }
    let mut owned = Data { id: 1 };
    match owned.id = n { _ => {} }
    let mut named = lock.lock().unwrap();
    match named.id += n { _ => {} }
}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (7, 8, 9, 10), SOURCE.replace("deny(", "allow("),
             applicability=("MaybeIncorrect", "MaybeIncorrect"))
