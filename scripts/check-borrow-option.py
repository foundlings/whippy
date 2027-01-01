"""Compare adjusted Option receivers and mutable closure parameters."""
from ordered_controls import reversal

LINT = "clippy::option_if_let_else"
SOURCE = """#![warn(clippy::option_if_let_else)]
fn inspect(words: &Option<&str>, mut slot: Option<i32>) {
    let _ = if let Some(word) = *words { word.len() } else { 1 };
    let _ = if let Some(v) = &slot { v } else { &3 };
    let _ = if let Some(v) = &mut slot { *v += 2; v } else { &3 };
    let _ = if let Some(ref v) = slot { v } else { &3 };
    let _ = if let Some(mut v) = slot { v += 2; v } else { 3 };
    let _ = if let Some(ref mut v) = slot { *v += 2; v } else { &3 };
    let _ = if let Some(7) = slot { 4 } else { 1 };
    let _ = if let Some(ref v) = slot { return } else { &3 };
}
mod custom {
    enum Other { Some(i32), Empty }
    use Other::Some;
    fn check(x: Other) { let _ = if let Some(v) = &x { v } else { &3 }; }
}
fn via_pointer(address: *const Option<u32>) -> u32 {
    unsafe { if let Some(n) = *address { n } else { 5 } }
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (3, 4, 5, 6, 7, 8, 18)
    changed = SOURCE.replace("if let Some(word) = *words { word.len() } else { 1 }",
                             "words.map_or(1, |word| word.len())")
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MaybeIncorrect")
