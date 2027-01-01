"""Compare extraction sites against the enclosing function return kind."""
from ordered_controls import reversal

LINT = "clippy::unwrap_in_result"
SOURCE = """#![warn(clippy::unwrap_in_result)]
struct Custom;
impl Custom { fn unwrap(self) {} }
fn first(x: Option<u32>, y: Result<u32, u8>) -> Option<u32> {
    let _ = x.unwrap();
    let _ = x.expect("value");
    let _ = Option::unwrap(x);
    let _ = y.unwrap();
    let _ = || x.unwrap();
    const C: u32 = Some(4).unwrap();
    Custom.unwrap();
    #[allow(clippy::unwrap_in_result)]
    let _ = x.unwrap();
    x
}
fn second(y: Result<u32, u8>, x: Option<u32>) -> Result<u32, u8> {
    let _ = y.unwrap();
    let _ = Result::unwrap(y);
    let _ = y.expect("input");
    let _ = x.unwrap();
    y
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x.unwrap()", "x?", 1)
    reversal(LINT, SOURCE, (5, 6, 7, 17, 18, 19), changed, (6, 7, 17, 18, 19))
