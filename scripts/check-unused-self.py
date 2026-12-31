"""Compare original unused receiver controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from clippy_tree import CACHE
from rule_controls import BINARY, check, driver, locations, package, require

LINT = "clippy::unused_self"
SOURCE = '''#![warn(clippy::unused_self)]
pub struct Widget;
impl Widget {
    fn move_receiver(self) {} // hit
    fn shared_receiver(&self) {} // hit
    fn mutable_receiver(&mut self) {} // hit
    fn typed_receiver(self: Box<Self>) {} // hit
    fn typed_reference(self: std::pin::Pin<&Self>) {} // hit
    fn with_other_arguments(&self, value: u8) -> u8 { value } // hit
    fn associated_call(&self) { Self::helper(); } // hit
    fn helper() {}
    fn used(&self) { let _ = self; }
    pub fn exported(self) {}
    #[allow(clippy::unused_self)]
    fn locally_suppressed(self) {}
}
struct Internal;
impl Internal { pub fn visible_on_private(self) {} } // hit
struct Suppressed;
#[allow(clippy::unused_self)]
impl Suppressed { fn impl_suppressed(self) {} }
pub struct PublicWidget;
impl PublicWidget { pub fn exported(self) {} }
trait Contract { fn trait_receiver(&self) {} }
fn main() {}
'''
EDITED = SOURCE.replace("fn shared_receiver(&self) {} // hit", "fn shared_receiver() {}")


def oracle(folder, text, expected_lines):
    expected = driver(folder, text, {LINT})
    marked = Counter(line for line, value in enumerate(text.splitlines(), 1)
                     if value.endswith("// hit"))
    require("control marked lines", Counter(expected_lines), marked)
    require("pinned primary lines", marked,
            Counter(site.line for site in locations(expected).elements()))
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        original = oracle(folder, SOURCE, [4, 5, 6, 7, 8, 9, 10, 18])
        changed = oracle(folder, EDITED, [4, 6, 7, 8, 9, 10, 18])
        root = package(folder)
        for clippy in (False, True):
            first = check(root, SOURCE, {LINT}, original, clippy=clippy)
            second = check(root, EDITED, {LINT}, changed, clippy=clippy)
            check(root, SOURCE.replace("#![warn(clippy::unused_self)]", ""),
                  {LINT}, Counter(), clippy=clippy)
            denied_text = SOURCE.replace("#![warn(clippy::unused_self)]",
                                         "#![deny(clippy::unused_self)]")
            denied = driver(folder, denied_text, {LINT})
            check(root, denied_text, {LINT}, denied, clippy=clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [(SOURCE, first), (EDITED, second), (SOURCE, first)], clippy=clippy)


def pinned():
    fixture = CACHE.resolve() / "ui/unused_self.rs"
    text = fixture.read_text()
    expected_lines = [11, 14, 17, 20, 23, 26, 29, 32, 37]
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        expected = driver(folder, text, {LINT})
        require("pinned primary lines", Counter(expected_lines),
                Counter(site.line for site in locations(expected).elements()))
        root = package(folder)
        for clippy in (False, True):
            check(root, text, {LINT}, expected, clippy=clippy)


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        pinned()
    else:
        main()
