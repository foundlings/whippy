"""Compare missing_const_for_fn with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![deny(clippy::missing_const_for_fn)]
struct Reader;
impl Reader {
    fn borrow<'a, T, const N: usize>(&self, data: &'a [T; N]) -> &'a [T; N] { data }
    pub fn bytes<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N] { data }
    fn noisy<'a, T, const N: usize>(&self, data: &'a [T; N]) -> &'a [T; N] { println!("read"); data }
}
trait Read { fn get<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N]; }
impl Read for Reader { fn get<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N] { data } }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (4, 5), SOURCE.replace("deny(", "allow("),
             applicability="MachineApplicable")
