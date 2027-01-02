"""Compare final owned moves in push and assignment, including loop-local lifetimes."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::redundant_clone"
SOURCE = """#![warn(clippy::redundant_clone)]
use std::ffi::OsString;
use std::path::PathBuf;
struct Custom;
impl Custom { fn clone(&self) -> Self { Self } }
fn collect(n: usize, out: &mut Vec<String>) {
    for _ in 0..n {
        let item = String::new();
        out.push(item.clone());
    }
    match n {
        0 => { let word = String::new(); out.push(word.clone()); }
        1 => { let word = String::new(); out.push(word.clone()); }
        _ => {}
    }
    let name = String::new();
    out.push(name.clone());
    println!("{name}");
    let shared = String::new();
    for _ in 0..n { out.push(shared.clone()); }
    let live = String::new();
    out.push(live.clone());
    drop(live);
    let mut customs = Vec::new();
    let custom = Custom;
    customs.push(custom.clone());
    let quiet = String::new();
    #[allow(clippy::redundant_clone)]
    out.push(quiet.clone());
}
#[deny(clippy::redundant_clone)]
fn transfer() -> PathBuf {
    let dst;
    {
        let src = PathBuf::new();
        dst = src.clone();
    }
    dst
}
fn names(out: &mut Vec<OsString>) {
    let value = OsString::new();
    out.push(value.clone());
}
fn main() {}
"""
EDITED = SOURCE.replace("out.push(item.clone());", "out.push(item.clone()); drop(item);")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            def scan(text, lines):
                return compare(folder, root, LINT, text, lines, companions=0,
                               applicability="MachineApplicable", clippy=profile)

            before = scan(SOURCE, (9, 12, 13, 36, 42))
            after = scan(EDITED, (12, 13, 36, 42))
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
