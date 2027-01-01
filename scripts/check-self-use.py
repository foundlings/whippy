"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::return_self_not_must_use"
SOURCE = """#![warn(clippy::return_self_not_must_use)]
pub struct Style;
pub trait CopyStyle {
    fn copy_style(&self) -> Self;
    fn view(&self) -> &Self;
}
impl Style {
    pub fn lighter(&self) -> Self { Self }
    pub fn into_dark(self) -> Self { self }
    fn private(&self) -> Self { Self }
    pub fn new() -> Self { Self }
    pub fn view(&self) -> &Self { self }
    #[must_use]
    pub fn bold(&self) -> Self { Self }
    #[allow(clippy::return_self_not_must_use)]
    pub fn suppressed(&self) -> Self { Self }
}
impl CopyStyle for Style {
    fn copy_style(&self) -> Self { Self }
    fn view(&self) -> &Self { self }
}
#[must_use]
pub struct Token;
impl Token { pub fn reset(self) -> Self { self } }
fn main() {}
"""



def main():
    changed = SOURCE.replace("pub fn lighter", "fn lighter")
    reversal(LINT, SOURCE, (4, 8, 9), changed, (4, 9))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
