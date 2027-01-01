"""Compare one diagnostic per unsafe alias, including coincident ranges."""
from ordered_controls import reversal

LINT = "clippy::unsafe_removed_from_name"
SOURCE = """#![allow(unused_imports)]
mod api { pub struct UnsafeItem; pub mod inner { pub struct UnsafeValue; } }
use api::{UnsafeItem as First, UnsafeItem as Second};
use api::{inner::{UnsafeValue as Nested, UnsafeValue as StillUnsafe}};
use api::{UnsafeItem as _, UnsafeItem as unsafe_name};
#[allow(clippy::unsafe_removed_from_name)]
use api::{UnsafeItem as Quiet};
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("as Second", "as UnsafeSecond")
    reversal(LINT, SOURCE, (3, 3, 4), changed, (3, 4))
