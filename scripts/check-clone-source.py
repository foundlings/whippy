"""Check ownership of projected fields and shared path operations."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::redundant_clone"
SOURCE = """#![warn(clippy::redundant_clone)]
use std::path::PathBuf;
struct Custom;
impl Custom {
    fn clone(&self) -> Self { Self }
    fn join(&self, _: &str) {}
}
fn projected() {
    let tuple = (String::from("text"),);
    let _text = tuple.0.clone();
    let paths = (1, PathBuf::new());
    let _path = paths.1.clone();
    let names = (std::ffi::OsString::new(),);
    let _name = names.0.clone();
}
#[deny(clippy::redundant_clone)]
fn joined() {
    let base = PathBuf::from("root");
    let _child = base.clone().join("child");
    println!("{base:?}");
}
fn quiet() {
    let borrowed = &(String::from("text"),);
    let _text = borrowed.0.clone();
    let live = (String::from("read"),);
    let _copy = live.0.clone();
    println!("{}", live.0);
    let custom = Custom;
    let _other = custom.clone().join("name");
    let value = String::new();
    value.clone().push_str("suffix");
    drop(value);
    let hidden = (String::new(),);
    #[allow(clippy::redundant_clone)]
    let _quiet = hidden.0.clone();
}
mod extension {
    use super::PathBuf;
    trait Join { fn join(self, name: &str) -> Self; }
    impl Join for PathBuf { fn join(mut self, name: &str) -> Self { self.push(name); self } }
    fn keep(base: PathBuf) {
        let _child = base.clone().join("branch");
        drop(base);
    }
}
fn main() {}
"""
EDITED = SOURCE.replace("tuple.0.clone();", "tuple.0.clone(); drop(tuple.0);")
REPAIRED = SOURCE.replace("tuple.0.clone()", "tuple.0").replace("paths.1.clone()", "paths.1")
REPAIRED = REPAIRED.replace("names.0.clone()", "names.0").replace('base.clone().join("child")', 'base.join("child")')


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (10, 12, 14, 19), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (12, 14, 19), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
