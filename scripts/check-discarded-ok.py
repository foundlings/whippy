"""Compare discarded Result conversions with used values."""
from ordered_controls import reversal

LINT = "clippy::unused_result_ok"
SOURCE = """#![warn(clippy::unused_result_ok)]
struct Other;
impl Other { fn ok(self) {} }
fn check(s: &str, value: Result<u8, ()>, r: &Result<u8, ()>) -> Option<u8> {
    s.parse::<u8>().ok();
    value.ok();
    s  . parse::<i32>()  . ok  ();
    let _ = value.ok();
    r.ok();
    Other.ok();
    #[allow(clippy::unused_result_ok)]
    value.ok();
    value.ok()
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("s.parse::<u8>().ok();", "let _ = s.parse::<u8>();")
    reversal(LINT, SOURCE, (5, 6, 7), changed, (6, 7), applicability="MaybeIncorrect")
