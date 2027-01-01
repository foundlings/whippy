"""Compare trim/split positives, exclusions, and one edit reversal to pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::str_split_at_newline"
SOURCE = """#![warn(clippy::str_split_at_newline)]
use std::ops::Deref;
struct DerefsIntoStr<'a>(&'a str);
impl Deref for DerefsIntoStr<'_> {
    type Target = str;
    fn deref(&self) -> &str { self.0 }
}
struct NotStr;
impl NotStr { fn trim(&self) -> &str { "x\\ny" } }
macro_rules! split { ($x:expr) => { $x.trim().split('\\n') }; }
fn main() {
    let text = "x\\ny";
    let owned = text.to_owned();
    let deref = DerefsIntoStr(text);
    let _ = text.trim().split('\\n');
    let _ = text.trim().split("\\n");
    let _ = text.trim().split("\\r\\n");
    let _ = owned.trim().split('\\n');
    let _ = owned.trim().split("\\n");
    let _ = owned.trim().split("\\r\\n");
    let _ = deref.trim().split('\\n');
    let _ = deref.trim().split("\\n");
    let _ = deref.trim().split("\\r\\n");
    let _ = text.split('\\n');
    let _ = text.trim().split('\\r');
    let _ = "x\\ny".trim().split('\\n');
    let _ = NotStr.trim().split('\\n');
    let delimiter = '\\n';
    let _ = text.trim().split(delimiter);
    split!(text);
}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("text.trim().split", "text.split", 1)
    lines = tuple(range(15, 24))
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MaybeIncorrect")
