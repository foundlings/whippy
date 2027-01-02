"""Compare associated constant equalities, suggestion order and edited scans."""
from collections import Counter
import os
from unittest.mock import patch
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, edits, package

LINT = "clippy::trait_duplication_in_bounds"
SOURCE = """#![feature(gca_min_const_items, rustc_attrs)]
#![allow(incomplete_features, internal_features)]
#![warn(clippy::trait_duplication_in_bounds)]
trait Capacity {
    #[rustc_always_gca]
    const LIMIT: usize;
}
trait Size {
    #[rustc_always_gca]
    const LIMIT: usize;
}
use Capacity as Cap;
fn duplicate<T>() where T: Capacity<LIMIT = 4> + Capacity<LIMIT = 4> {}
fn alias<T>() where T: Cap<LIMIT = 8> + Capacity<LIMIT = 8> {}
fn other<T>() where T: Capacity<LIMIT = 4> + Size<LIMIT = 4> {}
fn different<T>() where T: Capacity<LIMIT = 4> + Capacity<LIMIT = 5> {}
#[allow(clippy::trait_duplication_in_bounds)]
fn quiet<T>() where T: Capacity<LIMIT = 4> + Capacity<LIMIT = 4> {}
fn main() {}
"""
CHANGED = SOURCE.replace("Capacity<LIMIT = 4> + Capacity<LIMIT = 4>", "Capacity<LIMIT = 4>", 1).replace(
    "Cap<LIMIT = 8> + Capacity<LIMIT = 8>", "Cap<LIMIT = 8>")
UNKNOWN = f"""#![feature(gca_min_const_items)]
#![allow(incomplete_features)]
#![warn({LINT})]
pub trait Capacity {{}}
pub fn bad<T>() where T: Capacity<MISSING = 4> + Capacity<MISSING = 4> {{}}
fn main() {{}}
"""


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for profile in (False, True):
            options = dict(companions=0, applicability="MachineApplicable", clippy=profile)
            original = compare(folder, root, LINT, SOURCE, (13, 14), **options)
            changed = compare(folder, root, LINT, CHANGED, (), **options)
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
            missing = check(root, UNKNOWN, {LINT}, Counter(), clippy=profile)
            assert missing["outcome"] == "incomplete"
            assert any(g["kind"] == "unanswered" and g["reason"] == "unresolved"
                       for g in missing["configuration_gaps"])


if __name__ == "__main__":
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        main()
