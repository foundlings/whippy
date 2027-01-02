"""Compare bracketed const bounds, suggestion order and edited scans."""
from collections import Counter
import os
from unittest.mock import patch
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, edits, package

LINT = "clippy::trait_duplication_in_bounds"
SOURCE = """#![feature(const_trait_impl)]
#![warn(clippy::trait_duplication_in_bounds)]
const trait Measure {}
const trait Other {}
use Measure as Alias;
const fn first<T: [const] Measure + [const] Measure>() {}
const fn renamed<T: [const] Alias + [const] Measure>() {}
const fn distinct<T: [const] Measure + [const] Other>() {}
const fn mixed<T: Measure + [const] Measure>() {}
#[allow(clippy::trait_duplication_in_bounds)]
const fn quiet<T: [const] Measure + [const] Measure>() {}
fn main() {}
"""
CHANGED = SOURCE.replace("[const] Measure + [const] Measure", "[const] Measure", 1).replace(
    "[const] Alias + [const] Measure", "[const] Alias")
UNKNOWN = f"""#![feature(const_trait_impl)]
#![warn({LINT})]
pub const fn unresolved<T: [const] Missing + [const] Missing>() {{}}
fn main() {{}}
"""


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for profile in (False, True):
            options = dict(companions=0, applicability="MachineApplicable", clippy=profile)
            original = compare(folder, root, LINT, SOURCE, (6, 7), **options)
            changed = compare(folder, root, LINT, CHANGED, (), **options)
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
            missing = check(root, UNKNOWN, {LINT}, Counter(), clippy=profile)
            assert missing["outcome"] == "incomplete"
            assert any(g["kind"] == "unanswered" and g["reason"] == "unresolved"
                       for g in missing["configuration_gaps"])


if __name__ == "__main__":
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        main()
