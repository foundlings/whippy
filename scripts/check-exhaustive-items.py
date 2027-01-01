"""Compare export-sensitive non_exhaustive insertions."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::exhaustive_enums, clippy::exhaustive_structs)]
pub enum Public { First }
pub struct Record { pub a: u8 }
mod hidden {
    pub enum Choice { Value }
    pub struct Pair(pub u8, pub u8);
    pub enum Private { Value }
    pub struct Secret;
}
pub use hidden::{Choice, Pair};
#[non_exhaustive]
pub enum Open { First }
#[non_exhaustive]
pub struct Extensible;
pub struct HiddenField(pub u8, u8);
#[allow(clippy::exhaustive_enums)]
pub enum Quiet { First }
#[allow(clippy::exhaustive_structs)]
pub struct Suppressed;
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("pub use hidden::{Choice, Pair};", "")
    for kind, lines in [("enums", (2, 5)), ("structs", (3, 6))]:
        reversal("clippy::exhaustive_" + kind, SOURCE, lines, changed, lines[:1],
                 applicability="MaybeIncorrect")
