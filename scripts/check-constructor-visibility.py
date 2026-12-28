"""Check constructor reachability through a changed public re-export."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r"""#![allow(dead_code)]
#![warn(clippy::new_without_default)]
mod inner;
pub use inner::{Derived, Manual};
pub struct Root;
impl Root {
    pub fn new() -> Self { Self }
}
pub use inner::First;
fn main() {}
"""
INNER = r"""pub struct First;
impl First {
    pub fn new() -> Self { Self }
}
pub struct Second;
impl Second {
    pub fn new() -> Self { Self }
}
pub struct Hidden;
impl Hidden {
    pub fn new() -> Self { Self }
}
#[derive(Default)]
pub struct Derived;
impl Derived {
    pub fn new() -> Self { Self }
}
pub struct Manual;
impl Manual {
    pub fn new() -> Self { Self }
}
impl Default for Manual {
    fn default() -> Self { Self::new() }
}
"""
CHANGED = SOURCE.replace("inner::First", "inner::Second as Alternative")
NAME = "clippy::new_without_default"


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    for path in (folder, root):
        (path / "inner.rs").write_text(INNER)
    references = []
    for text, line in [(SOURCE, 3), (CHANGED, 7)]:
        expected = Counter([Finding(NAME, "main.rs", 7, 5, "warning"),
                            Finding(NAME, "inner.rs", line, 5, "warning")])
        result = driver(folder, text, [NAME], modules=["inner.rs"])
        require("driver guards", expected, locations(result))
        references.append((text, result))
    scans = [(text, check(root, text, [NAME], result)) for text, result in references]
    edits(root, *scans)
    print("root and re-exported constructors matched including the alias edit and reversal")
