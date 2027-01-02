"""Compare get_unwrap with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::get_unwrap"
SOURCE = """#![deny(clippy::get_unwrap)]
struct Custom;
impl Custom { fn get(&self, _: usize) -> Option<u8> { Some(2) } }
fn use_items(items: &mut [u8], list: Vec<u8>, i: usize) {
    let _ = items.get(i).unwrap();
    let _ = *items.get(i).unwrap();
    let _ = items.get_mut(i).unwrap();
    let _ = list.get(i).unwrap();
    let _ = items.get(i).unwrap().count_ones();
    let _ = Custom.get(i).unwrap();
    let _ = items.get(i).unwrap_or(&0);
}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (5, 6, 7, 8, 9), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
