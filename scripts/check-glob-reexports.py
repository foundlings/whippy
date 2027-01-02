"""Compare local wildcard imports through a public reexport."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::wildcard_imports"
SOURCE = """#![warn(clippy::wildcard_imports)]
mod api {
    pub use self::nested::*;
    mod nested { pub fn run() {} pub struct Tag; pub enum Kind { A } }
}
fn one() { use crate:: api::  * ; run(); }
fn many() { use crate::api::*; run(); let _ = Tag; let _ = Kind::A; }
fn unused() { use crate::api::*; }
#[allow(clippy::wildcard_imports)]
fn quiet() { use crate::api::*; run(); }
fn main() {}
"""
FIXED = SOURCE.replace("crate:: api::  *", "crate::api::run").replace(
    "crate::api::*", "crate::api::{run, Tag, Kind}", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            original = compare(folder, root, LINT, SOURCE, (6, 7), companions=0,
                               applicability="MachineApplicable", clippy=profile)
            fixed = compare(folder, root, LINT, FIXED, (), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, original), (FIXED, fixed), clippy=profile)
