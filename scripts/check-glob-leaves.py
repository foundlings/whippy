"""Compare each used glob leaf and its edit with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::wildcard_imports"
SOURCE = """#![deny(clippy::wildcard_imports)]
#![allow(unused_imports)]
mod space {
    mod alpha { pub fn first() {} }
    mod beta { pub fn second() {} }
    mod spare { pub fn third() {} }
    fn both() {
        use self::{alpha::*, beta::*, spare::*};
        first();
        second();
    }
    fn shadow() {
        use self::{alpha::*, beta::*};
        use self::alpha::first;
        first();
    }
}
mod nested { pub fn work() {} }
mod prelude { pub fn prepare() {} }
pub mod exported { pub use crate::nested::*; }
fn main() {
    use crate:: nested::
        // choose the public function
        *;
    use crate::prelude::*;
    work();
    prepare();
}
mod lexical {
    mod alpha { pub fn first() {} }
    fn shadow() {
        let first = || {};
        use self::{alpha::*};
        first();
    }
}
"""

if __name__ == "__main__":
    reversal(LINT, SOURCE, (8, 8, 22), SOURCE.replace("deny(", "allow("),
             applicability="MachineApplicable")
