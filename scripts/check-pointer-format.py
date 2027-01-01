"""Compare pointer format placeholders and Debug captures with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, package, require
from ordered_controls import reversal

LINT = "clippy::pointer_format"
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::pointer_format)]
use core::fmt::Debug;
#[derive(Debug)] struct Inner { ptr: *const u8 }
#[derive(Debug)] struct Outer { inner: Inner }
struct Manual { ptr: *const u8 }
impl Debug for Manual { fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("Manual") } }
macro_rules! other { ($($tokens:tt)*) => {} }
fn inspect(m: &fn(), g: &i32, x: *const i32, value: &i32, inner: &Inner, outer: &Outer, manual: &Manual) {
    let _ = format!("{m:p}");
    let _ = format!("{m:?}");
    println!("{g:p}");
    panic!("{x:p}");
    let _ = format!("{x:?}");
    print!("{inner:?}");
    print!("{outer:?}");
    println!("{manual:?}");
    println!("{value:?}");
    println!("{{value:p}}");
    other!("{m:p}");
}
#[allow(clippy::pointer_format)]
fn suppressed(x: &i32) { println!("{x:p}"); }
fn main() {}
'''

if __name__ == "__main__":
    lines = (10, 11, 12, 13, 14, 15, 16)
    changed = SOURCE.replace('"{m:p}"', '"{value}"', 1).replace('"{m:?}"', '"{value}"', 1)
    reversal(LINT, SOURCE, lines, changed, lines[2:])
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        quiet = SOURCE.replace("#![warn(clippy::pointer_format)]", "")
        require("pinned default silence", Counter(), driver(folder, quiet, {LINT}))
        check(root, quiet, {LINT}, Counter())
