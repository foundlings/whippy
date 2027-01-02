"""Compare dbg_macro diagnostics before and after editing macro calls."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::dbg_macro"
SOURCE = """#![warn(clippy::dbg_macro)]
macro_rules! forward { ($value:expr) => { $value; }; }
macro_rules! pass { ($value:expr) => { $value; }; }
macro_rules! ignore { ($value:expr) => { () }; }
fn first() {
    forward!(dbg!());
    pass!(forward!(dbg!()));
    ignore!(dbg!());
}
#[deny(clippy::dbg_macro)]
fn second() {
    pass!(std::dbg!());
}
fn shadow() {
    macro_rules! dbg { () => { () }; }
    forward!(dbg!());
    pass!(forward!(dbg!()));
}
fn discarded() { pass!(ignore!(dbg!())); }
#[allow(clippy::dbg_macro)]
fn quiet() { forward!(dbg!()); }
fn main() {}
"""
EDITED = SOURCE.replace("forward!(dbg!());", "forward!(());", 1)
REPAIRED = EDITED.replace("pass!(forward!(dbg!()));", "pass!(forward!(()));", 1)
REPAIRED = REPAIRED.replace("pass!(std::dbg!());", "pass!(());")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (6, 7, 12), companions=0,
                             applicability='MachineApplicable', clippy=profile)
            after = compare(folder, root, LINT, EDITED, (7, 12), companions=0,
                            applicability='MachineApplicable', clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
