"""Compare elided shared-input mut_from_ref controls with pinned Clippy."""
from collections import Counter
from tempfile import TemporaryDirectory
from pathlib import Path

from rule_controls import Finding, check, driver, edits, locations, package, require

NAME = "clippy::mut_from_ref"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::mut_from_ref)]
struct Value;
impl Value {
    fn receiver(&self) -> &mut Value { unsafe { unimplemented!() } }
}
trait Convert {
    fn trait_input(value: &Value) -> &mut Value;
}
impl Convert for Value {
    fn trait_input(value: &Value) -> &mut Value { unsafe { unimplemented!() } }
}
fn one_input(value: &u8) -> &mut u8 { unsafe { unimplemented!() } }
unsafe fn unsafe_function(value: &u8) -> &mut u8 { unimplemented!() }
#[allow(clippy::mut_from_ref)]
fn locally_allowed(value: &u8) -> &mut u8 { unsafe { unimplemented!() } }
unsafe fn mutable_input(output: &mut u8) -> &mut u8 { output }
unsafe fn unrelated_lifetime<'a>(shared: &'a u8, output: &'static mut u8) -> &'static mut u8 { output }
fn main() {}
'''
CLEAN = SOURCE.replace("#![warn(clippy::mut_from_ref)]", "#![allow(clippy::mut_from_ref)]", 1)
EDITED = SOURCE.replace(
    "fn one_input(value: &u8) -> &mut u8 { unsafe { unimplemented!() } }",
    "fn one_input(value: &u8) -> &mut u8 { unimplemented!() }",
    1,
)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected = driver(folder, SOURCE, NAMES)
        expected_sites = Counter({
            Finding(NAME, "main.rs", 5, 27, "warning"): 1,
            Finding(NAME, "main.rs", 8, 38, "warning"): 1,
            Finding(NAME, "main.rs", 13, 29, "warning"): 1,
            Finding(NAME, "main.rs", 14, 42, "warning"): 1,
        })
        require("pinned elided positive controls", expected_sites, locations(expected))
        clean_expected = driver(folder, CLEAN, NAMES)
        require("pinned local allow", Counter(), locations(clean_expected))
        edited_expected = driver(folder, EDITED, NAMES)
        require("pinned safe-body edit", expected_sites - Counter({Finding(NAME, "main.rs", 13, 29, "warning"): 1}), locations(edited_expected))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            clean = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
            edited = check(root, EDITED, NAMES, edited_expected, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, edited), clippy=clippy)
        print("Four pinned positives, three negatives, local and crate allow, and safe-body reversal checked")


if __name__ == "__main__":
    main()
