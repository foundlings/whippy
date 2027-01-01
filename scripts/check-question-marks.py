"""Compare written try expressions, including nested ranges."""
from ordered_controls import reversal

LINT = "clippy::question_mark_used"
SOURCE = """#![warn(clippy::question_mark_used)]
fn maybe(x: Option<Option<u8>>) -> Option<u8> {
    let n = x??;
    let y = Some(n)?;
    Some(Some(y)?)
}
fn bound<T: ?Sized>() {}
#[allow(clippy::question_mark_used)]
fn quiet(x: Option<u8>) -> Option<u8> { Some(x?) }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Some(n)?", "match Some(n) { Some(v) => v, None => return None }")
    reversal(LINT, SOURCE, (3, 3, 4, 5), changed, (3, 3, 5))
